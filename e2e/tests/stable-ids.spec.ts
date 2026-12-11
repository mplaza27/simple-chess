import * as fs from 'fs';
import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup, waitForGameScreen, findHintedSquares, squareOf, nonBookMove, playMove } from './helpers';
import type { BookMove } from './helpers';

/** Where the board sits: top edge in page coordinates, plus the window's scroll position. */
async function layout(page: Page) {
  const grid = page.locator('div[style*="grid-template-columns:repeat(8,"]').first();
  const box = await grid.boundingBox();
  const scrollY = await page.evaluate(() => window.scrollY);
  return { top: box!.y + scrollY, scrollY };
}

async function expectStill(page: Page, base: { top: number; scrollY: number }, what: string) {
  const now = await layout(page);
  expect(Math.abs(now.top - base.top), `board top moved after ${what}`).toBeLessThanOrEqual(1);
  expect(Math.abs(now.scrollY - base.scrollY), `scrollY changed after ${what}`).toBeLessThanOrEqual(1);
}

/**
 * Like helpers.readBookMove, but its button clicks are dispatched instead of performed:
 * a real click would let Playwright scroll the (below-the-fold) hint button into view, and
 * that scrolling would be the test's own doing, not the app's.
 */
async function readBookMoveNoScroll(page: Page): Promise<BookMove> {
  await page.getByRole('button', { name: '💡 Hint' }).dispatchEvent('click');
  await page.getByRole('button', { name: '💡 Piece' }).dispatchEvent('click');
  await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();
  const { from, to } = await findHintedSquares(page);
  const book = { from: await squareOf(from!), to: await squareOf(to!) };
  await page.getByRole('button', { name: '💡 Move' }).dispatchEvent('click');
  await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
  return book;
}

async function startQGAsWhite(page: Page) {
  await gotoSetup(page);
  await page.getByText("★ Queen's Gambit").click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}

const VIEWPORTS = [
  { name: 'desktop', width: 1280, height: 800 },
  { name: 'phone', width: 375, height: 800 },
];

for (const vp of VIEWPORTS) {
  test.describe(`Flat screen, ${vp.name} (${vp.width}x${vp.height})`, () => {
    test.use({ viewport: { width: vp.width, height: vp.height } });

    test('free play: the board and scroll position never move while moves are played', async ({ page }) => {
      await startQGAsWhite(page);
      // The pack draws a random line; some are only 6 plies long. Redraw until it is long enough.
      for (let tries = 0; tries < 15; tries++) {
        const m = (await page.getByText(/^move 0\/\d+$/).textContent())!.match(/\/(\d+)/)!;
        if (Number(m[1]) >= 8) break;
        await page.getByRole('button', { name: 'New Game' }).click();
        await expect(page.getByText(/^move 0\/\d+$/)).toBeVisible();
      }
      await expect(page.getByText('Your turn (White)')).toBeVisible();
      await page.evaluate(() => window.scrollTo(0, 0));
      const base = await layout(page);

      for (let i = 0; i < 3; i++) {
        const book = await readBookMoveNoScroll(page);
        await playMove(page, 'white', book);
        await expectStill(page, base, `own move ${i + 1}`);
        await expect(page.getByText('Your turn (White)')).toBeVisible({ timeout: 8000 });
        await expectStill(page, base, `computer reply ${i + 1}`);
      }

      // A wrong move in Drill mode (status text changes), then leave the book in Practice mode
      // (the end-state panel mounts below the board).
      const book = await readBookMoveNoScroll(page);
      await playMove(page, 'white', nonBookMove('white', book));
      await expectStill(page, base, 'a rejected move');
      await page.getByRole('button', { name: '🎯 Drill' }).dispatchEvent('click');
      await playMove(page, 'white', nonBookMove('white', book));
      await expect(page.getByRole('group', { name: 'Training result' })).toBeVisible();
      await expectStill(page, base, 'leaving the book');
    });

    test('drill: banners come and go without moving the board', async ({ page }) => {
      await gotoSetup(page);
      await page.getByRole('region', { name: 'Repertoire Trainer' })
        .getByRole('button', { name: '▶ Continue Drill' }).first().click();
      await expect(page.getByText("White: Queen's Gambit")).toBeVisible();
      await page.evaluate(() => window.scrollTo(0, 0));
      const base = await layout(page);

      // wrong move: alert banner mounts
      await playMove(page, 'white', { from: 'a2', to: 'a3' });
      await expect(page.getByRole('alert')).toContainText('Not the repertoire move');
      await expectStill(page, base, 'a wrong move');

      // right move: success banner replaces it, then the opponent's note replaces that
      await playMove(page, 'white', { from: 'd2', to: 'd4' });
      await expect(page.getByRole('status').filter({ hasText: 'Correct!' })).toBeVisible();
      await expectStill(page, base, 'a correct move');
      await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
      await expectStill(page, base, 'the opponent reply');

      // next book move (c4 in every level-1 line), reply again
      await playMove(page, 'white', { from: 'c2', to: 'c4' });
      await expectStill(page, base, 'the second move');
      await expect(page.getByText(/Black plays/).first()).toBeVisible({ timeout: 5000 });
      await expectStill(page, base, 'the second reply');
    });
  });
}

test.describe('Line and pack IDs', () => {
  test('pack cards and the selection summary show the fixed pack id', async ({ page }) => {
    await gotoSetup(page);
    const ids = page.locator('[data-testid="pack-id"]');
    const texts = (await ids.allTextContents()).map(t => t.trim());
    expect(texts.length).toBeGreaterThanOrEqual(6);
    for (const t of texts) expect(t).toMatch(/^P\d+$/);
    await page.getByText("★ Queen's Gambit").click();
    await expect(page.getByText(/Selected: Queen's Gambit · you play White · P1/)).toBeVisible();
  });

  test('free-play game header shows the id of the drawn line', async ({ page }) => {
    await startQGAsWhite(page);
    const badge = page.locator('[data-testid="line-id"]');
    await expect(badge).toHaveText(/^Line [A-E]\d\d #\d{4}$/);
  });

  test('drill and study show the repertoire line id', async ({ page }) => {
    await gotoSetup(page);
    const region = page.getByRole('region', { name: 'Repertoire Trainer' });
    await region.getByRole('button', { name: '📖 Study Lines' }).first().click();
    await expect(page.locator('[data-testid="line-id"]')).toHaveText(/^Line W\d\d \u00b7 #[0-9A-Z]{5}$/);
    await expect(page.locator('#study-line option').first()).toHaveText(/^W01 · /);
    await page.getByRole('button', { name: '▶ Start Drill' }).click();
    await expect(page.getByText("White: Queen's Gambit")).toBeVisible();
    await expect(page.locator('[data-testid="line-id"]')).toHaveText(/^Line W\d\d/);
  });

  test('black repertoire lines use B ids', async ({ page }) => {
    await gotoSetup(page);
    const region = page.getByRole('region', { name: 'Repertoire Trainer' });
    await region.getByRole('button', { name: '📖 Study Lines' }).nth(1).click();
    await expect(page.locator('[data-testid="line-id"]')).toHaveText(/^Line B\d\d \u00b7 #[0-9A-Z]{5}$/);
  });
});

test.describe('Saving and moving progress', () => {
  const MASTERED = { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false };
  const seed = JSON.stringify({ nodes: { 'w:d4': MASTERED, 'w:d4_d5_c4': MASTERED } });

  async function overall(page: Page) {
    return page
      .getByRole('region', { name: 'Repertoire Trainer' })
      .getByRole('progressbar', { name: "Queen's Gambit overall progress" });
  }

  test('download, reset, restore brings the percent back; corrupt files change nothing', async ({ page }, testInfo) => {
    await page.addInitScript((val) => {
      if (!localStorage.getItem('simple-chess.progress.v1')) localStorage.setItem('simple-chess.progress.v1', val);
    }, seed);
    await gotoSetup(page);
    const bar = await overall(page);
    const before = await bar.getAttribute('aria-valuenow');
    expect(before).not.toBe('0');
    await expect(page.getByTestId('progress-status')).toContainText('Saved on this device');

    // Download
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      page.getByRole('button', { name: 'Download progress' }).click(),
    ]);
    expect(download.suggestedFilename()).toBe('simple-chess-progress.json');
    const file = testInfo.outputPath('simple-chess-progress.json');
    await download.saveAs(file);
    const parsed = JSON.parse(fs.readFileSync(file, 'utf8'));
    expect(parsed.app).toBe('simple-chess');
    expect(parsed.version).toBe(1);
    expect(Object.keys(parsed.progress.nodes)).toContain('w:d4');

    // Reset
    await page.getByRole('button', { name: '↺ Reset progress' }).click();
    await page.getByRole('button', { name: 'Yes, Reset' }).click();
    await expect(bar).toHaveAttribute('aria-valuenow', '0');

    // Restore (nothing to overwrite, so no confirmation)
    await page.getByLabel('Restore progress').setInputFiles(file);
    await expect(page.getByTestId('restore-done')).toContainText('Progress restored');
    await expect(bar).toHaveAttribute('aria-valuenow', before!);
    await expect(page.getByTestId('progress-status')).toContainText('last saved');

    // Restoring over existing progress asks first; Cancel keeps it.
    await page.getByLabel('Restore progress').setInputFiles(file);
    await expect(page.getByText('Replace your current progress with this file?')).toBeVisible();
    await page.getByRole('button', { name: 'Cancel' }).click();
    await expect(page.getByText('Replace your current progress with this file?')).toBeHidden();
    await page.getByLabel('Restore progress').setInputFiles(file);
    await page.getByRole('button', { name: 'Yes, replace' }).click();
    await expect(page.getByTestId('restore-done')).toContainText('Progress restored');
    await expect(bar).toHaveAttribute('aria-valuenow', before!);

    // Corrupt / foreign / wrong-version files: clear alert, nothing overwritten.
    const bad = [
      { name: 'bad.json', mimeType: 'application/json', buffer: Buffer.from('not json {') },
      { name: 'other.json', mimeType: 'application/json', buffer: Buffer.from('{"app":"other","version":1,"progress":{"nodes":{}}}') },
      { name: 'v9.json', mimeType: 'application/json', buffer: Buffer.from('{"app":"simple-chess","version":9,"progress":{"nodes":{}}}') },
    ];
    for (const f of bad) {
      await page.getByLabel('Restore progress').setInputFiles(f);
      await expect(page.getByTestId('restore-error')).toContainText('Nothing was changed');
      await expect(page.getByRole('alert').filter({ hasText: 'Nothing was changed' })).toBeVisible();
      await expect(bar).toHaveAttribute('aria-valuenow', before!);
    }
  });
});
