import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup, waitForGameScreen } from './helpers';

/**
 * "Copy board" on the game, drill, study and pool screens: the clipboard holds the opening,
 * "I am playing", the FEN and a JSON block that parses; a drill never reveals the book answer.
 */
test.use({ permissions: ['clipboard-read', 'clipboard-write'] });

const trainer = (page: Page) => page.getByRole('region', { name: 'Repertoire Trainer' });
const copyBtn = (page: Page) => page.getByRole('button', { name: /Copy board/ });
const status = (page: Page) => page.getByTestId('copy-board-status');

async function copied(page: Page): Promise<string> {
  await copyBtn(page).click();
  await expect(status(page)).toHaveText('Copied');
  return page.evaluate(() => navigator.clipboard.readText());
}

function jsonOf(text: string): any {
  const m = text.match(/```json\n([\s\S]*?)\n```/);
  expect(m, 'json block').not.toBeNull();
  return JSON.parse(m![1]);
}

function expectCommon(text: string, who: 'White' | 'Black') {
  expect(text).toMatch(/^Opening: .+/m);
  expect(text).toContain(`I am playing: ${who}`);
  expect(text).toMatch(/^Opponent \((White|Black)\) is playing: .+/m);
  expect(text).toMatch(/^Moves so far \(SAN\): .+/m);
  expect(text).toMatch(/^Next to move: (White|Black) {3}Move number: \d+/m);
  const fen = text.match(/^FEN: (.+)$/m)![1];
  expect(fen).toMatch(/^[1-8pnbrqkPNBRQK/]+ [wb] /);
  expect(text).toContain(`typical mistakes in this position for ${who}?`);
  const j = jsonOf(text);
  expect(j.source).toBe('simple-chess');
  expect(j.fen).toBe(fen);
  expect(j.playerColor).toBe(who.toLowerCase());
  expect(Object.keys(j.board).length).toBeGreaterThanOrEqual(2);
  expect(Array.isArray(j.legalMoves)).toBe(true);
  return j;
}

test.describe('Copy board', () => {
  test('free play: copies the opening, side, FEN and JSON; "Copied" does not move the layout', async ({ page }) => {
    await gotoSetup(page);
    await page.getByText("★ Queen's Gambit", { exact: false }).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    // Page coordinates (a click may scroll the button into view; the app itself must not).
    const pageY = async () => (await copyBtn(page).boundingBox())!.y + (await page.evaluate(() => window.scrollY));
    const before = await pageY();
    const text = await copied(page);
    const j = expectCommon(text, 'White');
    expect(text).toMatch(/Opponent \(Black\) is playing: engine ~\d+/);
    expect(j.opening).toBeTruthy();
    expect(j.lineId).toMatch(/^[A-E]\d\d #\d{4}$/);
    expect(Math.abs((await pageY()) - before)).toBeLessThanOrEqual(1);
    // The confirmation clears by itself.
    await expect(status(page)).toHaveText('', { timeout: 5_000 });
  });

  test('drill: copies the line, never the book answer', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    const text = await copied(page);
    const j = expectCommon(text, 'White');
    expect(j.bookMoves).toBeUndefined();
    expect(text).not.toContain('bookMoves');
    expect(j.lineId).toMatch(/W\d\d/);
  });

  test('drill as Black: opponent moves are listed and no spoiler', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).nth(1).click();
    // White's first move is auto-played.
    await expect(page.getByText(/Moves so far/)).toHaveCount(0);
    await expect.poll(async () => {
      await copyBtn(page).click();
      return (await page.evaluate(() => navigator.clipboard.readText())).includes('(none yet)') ? 'start' : 'moved';
    }, { timeout: 8_000 }).toBe('moved');
    const text = await copied(page);
    const j = expectCommon(text, 'Black');
    expect(j.bookMoves).toBeUndefined();
    expect(j.moves.length).toBeGreaterThanOrEqual(1);
  });

  test('study: includes the book move and steps with the line', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '📖 Study Lines' }).first().click();
    await expect(page.getByRole('button', { name: 'Next ▶' })).toBeVisible();
    let j = expectCommon(await copied(page), 'White');
    expect(j.moves.length).toBe(0);
    expect(j.bookMoves).toEqual(['d2d4']);
    await page.getByRole('button', { name: 'Next ▶' }).click();
    await page.getByRole('button', { name: 'Next ▶' }).click();
    await expect(status(page)).toHaveText('', { timeout: 5_000 });
    j = expectCommon(await copied(page), 'White');
    expect(j.moves.length).toBe(2);
    expect(j.bookMoves.length).toBe(1);
  });

  test('pool: copies the run without the book move', async ({ page }) => {
    await gotoSetup(page);
    await page.getByRole('button', { name: '🎲 Random pool' }).click();
    await page.getByRole('button', { name: 'White', exact: true }).click();
    await page.getByLabel('Pool size').fill('2');
    await page.getByRole('button', { name: '▶ Start pool' }).click();
    await expect(page.getByTestId('pool-left')).toBeVisible();
    const text = await copied(page);
    const j = expectCommon(text, 'White');
    expect(j.bookMoves).toBeUndefined();
    expect(j.lineId).toMatch(/^W\d\d$/);
    expect(j.drillHash).toMatch(/^#[0-9A-Z]{5}$/);
  });
});
