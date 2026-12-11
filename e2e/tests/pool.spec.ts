import { test, expect } from './fixtures';
import type { Page } from '@playwright/test';
import { gotoSetup, boardCell } from './helpers';

// Random pool: a quiz over whole random repertoire LINES. The board carries `data-book="e2-e4"`
// (the player's book move right now, empty on the opponent's turn and after the line ends) and
// `data-side="white|black"` (test hooks), so these tests never assume which lines were drawn.
// The opponent's replies are auto-played, so a run takes a few seconds.

const board = (page: Page) => page.getByTestId('pool-board');
const runResult = (page: Page) => page.getByTestId('pool-run-result');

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

/** Waits until it is the player's turn (a book move is on offer) or the run is over. */
async function waitForTurnOrEnd(page: Page) {
  await expect
    .poll(async () => (await runResult(page).count()) > 0 || (await board(page).getAttribute('data-book')) !== '', {
      timeout: 15_000,
    })
    .toBe(true);
}

/** "e2-e4" of the book move on offer, and the side that plays it. */
async function book(page: Page) {
  const raw = (await board(page).getAttribute('data-book'))!;
  const [from, to] = raw.split('-');
  const side = (await board(page).getAttribute('data-side')) as 'white' | 'black';
  return { from, to, side, raw };
}

async function playBook(page: Page) {
  const b = await book(page);
  await boardCell(page, b.from, b.side).click();
  await boardCell(page, b.to, b.side).click();
  return b;
}

/** Plays a legal move that is not the book move (a/h/b/g pawn single steps). */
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
      // The move was not legal here (the pawn already moved): deselect, try the next one.
      await boardCell(page, from, b.side).click();
    }
  }
  throw new Error('no wrong move was accepted');
}

/** Plays the book move whenever it is the player's turn until the line is over. */
async function playRestOfLine(page: Page) {
  for (let i = 0; i < 40; i++) {
    await waitForTurnOrEnd(page);
    if ((await runResult(page).count()) > 0) return;
    await playBook(page);
  }
  throw new Error('the line never ended');
}

/** The id text of the current line, e.g. "Line W05". */
async function lineId(page: Page) {
  const text = (await page.getByTestId('pool-line-id').textContent())!;
  return text.split('·')[0].trim();
}

async function nextLine(page: Page) {
  await page.getByRole('button', { name: /^(Next line|See results)/ }).click();
}

test.describe('Random pool (whole lines)', () => {
  test('Learn home offers the mode and the setup screen has side, size presets and Start', async ({ page }) => {
    await openPool(page);
    for (const side of ['White', 'Black', 'Both']) {
      await expect(page.getByRole('button', { name: side, exact: true })).toBeVisible();
    }
    for (const n of ['5', '10', '20', 'All']) {
      await expect(page.getByRole('button', { name: n, exact: true })).toBeVisible();
    }
    await expect(page.getByLabel('Pool size')).toBeVisible();
    await expect(page.getByRole('button', { name: '▶ Start pool' })).toBeVisible();
    // The size is capped at the number of available lines.
    await page.getByRole('button', { name: 'White', exact: true }).click();
    await page.getByLabel('Pool size').fill('9999');
    const status = page.getByRole('status').filter({ hasText: 'lines available' });
    await expect(status).toContainText(/This pool: \d+/);
    const available = Number((await status.textContent())!.match(/^(\d+) lines available/)![1]);
    expect(available).toBe(42); // White: W01..W42
    await page.getByRole('button', { name: '▶ Start pool' }).click();
    await expect(page.getByTestId('pool-left')).toHaveText(`${available} lines left of ${available}`);
    // "All" fills in every available line.
    await page.getByRole('button', { name: '← Back' }).click();
    await page.getByRole('button', { name: '🎲 Random pool' }).click();
    await page.getByRole('button', { name: 'Both', exact: true }).click();
    await page.getByRole('button', { name: 'All', exact: true }).click();
    const both = Number((await page.getByRole('status').filter({ hasText: 'lines available' }).textContent())!.match(/^(\d+) lines/)![1]);
    expect(both).toBeGreaterThan(available);
    expect(both).toBe(105); // W01..W42 + B01..B63
    await expect(page.getByLabel('Pool size')).toHaveValue(String(both));
  });

  test('a whole line is played: opponent replies come by themselves, a clean run fills a streak dot', async ({ page }) => {
    test.setTimeout(90_000);
    await openPool(page);
    await startPool(page, 'White', 1);
    await expect(page.getByTestId('pool-left')).toHaveText('1 line left of 1');
    await expect(page.getByTestId('pool-counts')).toHaveText('Clean 0 · Not clean 0');
    // Line id and drill hash, with a Copy ID button.
    await expect(page.getByTestId('pool-line-id')).toHaveText(/^Line W\d\d · #[0-9A-Z]{5}$/);
    await expect(page.getByTestId('copy-id')).toBeVisible();
    await expect(page.locator('[data-testid="pool-dot"][data-filled="true"]')).toHaveCount(0);

    // White starts: the first book move is on offer at once.
    await waitForTurnOrEnd(page);
    expect((await book(page)).side).toBe('white');
    const played: string[] = [];
    for (let i = 0; i < 40; i++) {
      await waitForTurnOrEnd(page);
      if ((await runResult(page).count()) > 0) break;
      played.push((await playBook(page)).raw);
      if (played.length === 1) {
        // While the opponent answers, no book move is on offer and the prompt says so.
        await expect(board(page)).toHaveAttribute('data-book', '');
        await expect(page.getByTestId('pool-prompt')).toHaveText('Black replies…');
      }
    }
    expect(played.length).toBeGreaterThanOrEqual(2);
    await expect(runResult(page)).toContainText('Clean run. Streak 1 of 3');
    await expect(page.getByTestId('pool-counts')).toHaveText('Clean 1 · Not clean 0');
    await expect(page.locator('[data-testid="pool-dot"][data-filled="true"]')).toHaveCount(1);
    await expect(page.getByTestId('pool-left')).toHaveText('1 line left of 1');
    // The run is over: no more book move, the board is idle, Next line is on offer.
    await expect(board(page)).toHaveAttribute('data-book', '');
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeDisabled();
  });

  test('a wrong move spoils the run but the line is played to the end; 3 clean runs in a row remove it', async ({ page }) => {
    test.setTimeout(180_000);
    await openPool(page);
    await startPool(page, 'White', 1);
    const dots = page.locator('[data-testid="pool-dot"][data-filled="true"]');

    // Run 1: clean.
    await playRestOfLine(page);
    await expect(runResult(page)).toContainText('Streak 1 of 3');
    await expect(dots).toHaveCount(1);
    await nextLine(page);

    // Run 2: a wrong move shows the book move and why, the streak drops at once, the run goes on.
    await waitForTurnOrEnd(page);
    await playWrong(page);
    await expect(page.getByRole('alert').filter({ hasText: 'Not the book move' })).toContainText('Play ');
    await expect(page.getByRole('alert').filter({ hasText: 'Not the book move' })).toContainText('no longer clean');
    await expect(dots).toHaveCount(0);
    await expect(page.getByTestId('pool-left')).toHaveText('1 line left of 1');
    // The player still has to play the book move and the rest of the line.
    await playRestOfLine(page);
    await expect(runResult(page)).toContainText('not clean');
    await expect(page.getByTestId('pool-counts')).toHaveText('Clean 1 · Not clean 1');
    await expect(dots).toHaveCount(0);
    await expect(page.getByTestId('pool-left')).toHaveText('1 line left of 1');

    // Three clean runs in a row from here clear the line (the single line is asked again).
    for (let k = 1; k <= 3; k++) {
      await nextLine(page);
      await playRestOfLine(page);
      if (k < 3) {
        await expect(runResult(page)).toContainText(`Streak ${k} of 3`);
        await expect(dots).toHaveCount(k);
      }
    }
    await expect(runResult(page)).toContainText('leaves the pool');
    await expect(page.getByTestId('pool-left')).toHaveText('0 lines left of 1');
    await page.getByRole('button', { name: 'See results ▶' }).click();

    // Finish screen: totals, accuracy, the line that needed most runs (id + hash), the buttons.
    await expect(page.getByRole('region', { name: 'Pool finished' })).toBeVisible();
    const summary = page.getByTestId('pool-summary');
    await expect(summary).toContainText('1 line cleared in 5 runs');
    await expect(summary).toContainText('Clean 4 · Not clean 1');
    await expect(summary).toContainText('Accuracy 80%');
    await expect(page.getByTestId('pool-hardest')).toContainText(/Line W\d\d · #[0-9A-Z]{5}: 5 runs, 1 not clean/);
    await page.getByRole('button', { name: 'New pool' }).click();
    await expect(page.getByRole('button', { name: '▶ Start pool' })).toBeVisible();
    await page.getByRole('button', { name: '← Back' }).click();
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
  });

  test('Black: the opponent moves first, a hint makes the run not clean and drops the streak', async ({ page }) => {
    test.setTimeout(90_000);
    await openPool(page);
    await startPool(page, 'Black', 1);
    await expect(page.getByTestId('pool-line-id')).toHaveText(/^Line B\d\d · #[0-9A-Z]{5}$/);
    await expect(board(page)).toHaveAttribute('data-side', 'black');
    const dots = page.locator('[data-testid="pool-dot"][data-filled="true"]');

    // Run 1 clean (White's first move is auto-played), run 2 starts with a filled dot.
    await playRestOfLine(page);
    await expect(runResult(page)).toContainText('Streak 1 of 3');
    await nextLine(page);
    await waitForTurnOrEnd(page);
    await expect(dots).toHaveCount(1);

    // A hint drops it to 0 and the run is no longer clean.
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await expect(dots).toHaveCount(0);
    await expect(page.getByRole('alert')).toContainText('Hint');
    await expect(page.getByTestId('pool-left')).toHaveText('1 line left of 1');
    await playRestOfLine(page);
    await expect(runResult(page)).toContainText('not clean');
    await expect(page.getByTestId('pool-counts')).toHaveText('Clean 1 · Not clean 1');
    await expect(dots).toHaveCount(0);
  });

  test('never the same line twice in a row while another is left (N=2, Both)', async ({ page }) => {
    test.setTimeout(240_000);
    await openPool(page);
    await startPool(page, 'Both', 2);
    await expect(page.getByTestId('pool-left')).toHaveText('2 lines left of 2');
    let prevId = '';
    let prevLeft = '';
    for (let run = 0; run < 12; run++) {
      await waitForTurnOrEnd(page);
      const id = await lineId(page);
      const left = (await page.getByTestId('pool-left').textContent())!;
      if (prevId && id === prevId) {
        // The same line is only asked again when it is the only one left.
        expect(left).toMatch(/^1 line left/);
        expect(prevLeft).toMatch(/^1 line left/);
      }
      prevId = id;
      prevLeft = left;
      await playRestOfLine(page);
      if (await page.getByRole('button', { name: 'See results ▶' }).count()) break;
      await nextLine(page);
    }
    await page.getByRole('button', { name: 'See results ▶' }).click();
    await expect(page.getByRole('region', { name: 'Pool finished' })).toBeVisible();
    await expect(page.getByTestId('pool-summary')).toContainText('2 lines cleared in 6 runs');
  });

  test('the board does not move while playing a line (flat screen)', async ({ page }) => {
    test.setTimeout(90_000);
    await openPool(page);
    await startPool(page, 'Both', 2);
    // Page-relative top (Playwright scrolls a square into view before clicking it).
    const top = async () => (await board(page).boundingBox())!.y + (await page.evaluate(() => window.scrollY));
    await waitForTurnOrEnd(page);
    const y0 = await top();
    await playWrong(page);
    expect(Math.abs((await top()) - y0)).toBeLessThanOrEqual(1);
    await playRestOfLine(page);
    expect(Math.abs((await top()) - y0)).toBeLessThanOrEqual(1);
    await expect(runResult(page)).toBeVisible();
  });
});
