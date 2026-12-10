import { test, expect } from './fixtures';
import type { Page } from '@playwright/test';
import { gotoSetup, boardCell } from './helpers';

// Random pool: a quiz over random repertoire positions. The board carries `data-book="e2-e4"`
// (a test hook, the Hint button shows the same), so these tests never assume which positions
// were drawn.

const board = (page: Page) => page.getByTestId('pool-board');

async function openPool(page: Page) {
  await gotoSetup(page);
  await page.getByRole('button', { name: '🎲 Random pool' }).click();
  await expect(page.getByRole('heading', { name: 'Random pool' })).toBeVisible();
}

async function startPool(page: Page, side: 'White' | 'Black' | 'Both', size: number) {
  await page.getByRole('button', { name: side, exact: true }).click();
  await page.getByLabel('Pool size').fill(String(size));
  await page.getByRole('button', { name: '▶ Start pool' }).click();
  await expect(page.getByTestId('pool-left')).toBeVisible();
}

/** "e2-e4" of the question on the board, and the side that plays it. */
async function book(page: Page) {
  const raw = (await board(page).getAttribute('data-book'))!;
  const [from, to] = raw.split('-');
  const side: 'white' | 'black' = (await page.getByText(/^(White|Black) to move/).textContent())!.startsWith('White')
    ? 'white'
    : 'black';
  return { from, to, side, raw };
}

async function playBook(page: Page) {
  const b = await book(page);
  await boardCell(page, b.from, b.side).click();
  await boardCell(page, b.to, b.side).click();
  return b;
}

/** The "✓ Correct" banner is held for about a second, then the next question replaces it. */
async function nextQuestion(page: Page) {
  await expect(page.getByRole('status').filter({ hasText: '✓ Correct' })).toHaveCount(0, { timeout: 5_000 });
}

/** Plays a legal move that is not the book move (a/h pawn single steps, then the b/g pawn). */
async function playWrong(page: Page) {
  const b = await book(page);
  const white = b.side === 'white';
  const candidates = white
    ? [['a2', 'a3'], ['h2', 'h3'], ['b2', 'b3'], ['g2', 'g3']]
    : [['a7', 'a6'], ['h7', 'h6'], ['b7', 'b6'], ['g7', 'g6']];
  for (const [from, to] of candidates) {
    if (b.raw === `${from}-${to}`) continue;
    await boardCell(page, from, b.side).click();
    await boardCell(page, to, b.side).click();
    try {
      await expect(page.getByRole('alert').filter({ hasText: 'Not the book move' })).toBeVisible({ timeout: 700 });
      return;
    } catch {
      // The move was not legal here (the pawn already moved): clear any selection, try the next.
      await boardCell(page, from, b.side).click({ trial: true });
    }
  }
  throw new Error('no wrong move was accepted');
}

test.describe('Random pool', () => {
  test('Learn home offers the mode and the setup screen has side, size and Start', async ({ page }) => {
    await openPool(page);
    for (const side of ['White', 'Black', 'Both']) {
      await expect(page.getByRole('button', { name: side, exact: true })).toBeVisible();
    }
    for (const n of ['5', '10', '20', '50', 'All']) {
      await expect(page.getByRole('button', { name: n, exact: true })).toBeVisible();
    }
    await expect(page.getByLabel('Pool size')).toBeVisible();
    await expect(page.getByRole('button', { name: '▶ Start pool' })).toBeVisible();
    // The size is capped at the number of available positions.
    await page.getByRole('button', { name: 'White', exact: true }).click();
    await page.getByLabel('Pool size').fill('9999');
    await expect(page.getByRole('status').filter({ hasText: 'positions available' })).toContainText(/This pool: \d+/);
    await page.getByRole('button', { name: '▶ Start pool' }).click();
    const left = await page.getByTestId('pool-left').textContent();
    expect(left).toMatch(/^(\d+) left of \1$/);
    expect(Number(left!.split(' ')[0])).toBeLessThan(9999);
  });

  test('start with N=3, a wrong answer resets the streak, three right in a row clear everything', async ({ page }) => {
    test.setTimeout(90_000);
    await openPool(page);
    await startPool(page, 'White', 3);
    await expect(page.getByTestId('pool-left')).toHaveText('3 left of 3');

    // First question: a wrong move shows the book move, keeps the position, counts a miss.
    await playWrong(page);
    await expect(page.getByRole('alert').filter({ hasText: 'Not the book move' })).toContainText('Play ');
    await expect(page.getByTestId('pool-counts')).toHaveText('Correct 0 · Wrong 1');
    await expect(page.getByTestId('pool-left')).toHaveText('3 left of 3');
    // The correct move afterwards earns no credit.
    await playBook(page);
    await expect(page.getByRole('status').filter({ hasText: 'No streak credit' })).toBeVisible();

    // Answer right until the pool is empty. Every position needs 3 in a row, so the pool can
    // only shrink after three right answers on the same position.
    let sawTwoLeft = false;
    for (let i = 0; i < 40; i++) {
      if (await page.getByRole('region', { name: 'Pool finished' }).isVisible()) break;
      // Wait for a question (the board is rebuilt after the 1 s hold).
      await expect(page.getByText(/^(White|Black) to move/).or(page.getByRole('region', { name: 'Pool finished' }))).toBeVisible();
      if (await page.getByRole('region', { name: 'Pool finished' }).isVisible()) break;
      const left = await page.getByTestId('pool-left').textContent();
      if (left === '2 left of 3') sawTwoLeft = true;
      await playBook(page);
      await expect(page.getByRole('status').filter({ hasText: '✓ Correct' })).toBeVisible();
      // The banner is held, then the next question appears (or the pool ends).
      await nextQuestion(page);
    }
    await expect(page.getByRole('region', { name: 'Pool finished' })).toBeVisible({ timeout: 10_000 });
    expect(sawTwoLeft).toBe(true);

    // Finish screen: totals, accuracy, hardest positions (the missed one) and the two buttons.
    const summary = page.getByTestId('pool-summary');
    await expect(summary).toContainText('3 positions cleared');
    await expect(summary).toContainText(/Accuracy \d+%/);
    await expect(page.getByTestId('pool-hardest')).toContainText(/Line W\d\d/);
    await expect(page.getByRole('button', { name: 'New pool' })).toBeVisible();
    await page.getByRole('button', { name: 'New pool' }).click();
    await expect(page.getByRole('button', { name: '▶ Start pool' })).toBeVisible();
    await page.getByRole('button', { name: '← Back' }).click();
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
  });

  test('streak dots count up on the same position and a hint or miss resets them (N=1)', async ({ page }) => {
    test.setTimeout(60_000);
    await openPool(page);
    await startPool(page, 'Black', 1);
    const filled = () => page.locator('[data-testid="pool-dot"][data-filled="true"]');

    await expect(filled()).toHaveCount(0);
    await playBook(page);
    await nextQuestion(page);
    // Only one position: it is asked again, with one dot filled.
    await expect(filled()).toHaveCount(1);
    await expect(page.getByTestId('pool-left')).toHaveText('1 left of 1');
    await playBook(page);
    await nextQuestion(page);
    await expect(filled()).toHaveCount(2);

    // A hint puts the streak back to 0 and the position stays.
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await expect(filled()).toHaveCount(0);
    await expect(page.getByRole('alert')).toContainText('Hint');
    await expect(page.getByTestId('pool-left')).toHaveText('1 left of 1');
    // The move that follows a hint earns nothing.
    await playBook(page);
    await expect(page.getByRole('status').filter({ hasText: 'No streak credit' })).toBeVisible();
    await nextQuestion(page);
    await expect(filled()).toHaveCount(0);
    await expect(page.getByTestId('pool-counts')).toHaveText(/Wrong 1$/);

    // Three fresh answers in a row clear it.
    for (let i = 0; i < 3; i++) {
      await expect(page.getByText(/^(White|Black) to move/).or(page.getByRole('region', { name: 'Pool finished' }))).toBeVisible();
      if (await page.getByRole('region', { name: 'Pool finished' }).isVisible()) break;
      await nextQuestion(page);
      await playBook(page);
    }
    await expect(page.getByRole('region', { name: 'Pool finished' })).toBeVisible({ timeout: 10_000 });
    await expect(page.getByTestId('pool-hardest')).toContainText(/Line B\d\d/);
  });

  test('the board does not move while answering (flat screen)', async ({ page }) => {
    await openPool(page);
    await startPool(page, 'Both', 2);
    // Page-relative top (Playwright scrolls a square into view before clicking it).
    const top = async () => (await board(page).boundingBox())!.y + (await page.evaluate(() => window.scrollY));
    const y0 = await top();
    await playWrong(page);
    expect(Math.abs((await top()) - y0)).toBeLessThanOrEqual(1);
    await playBook(page);
    expect(Math.abs((await top()) - y0)).toBeLessThanOrEqual(1);
  });
});
