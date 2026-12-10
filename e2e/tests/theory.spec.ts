import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup, waitForGameScreen, readBookMove, playMove, boardCell, Side } from './helpers';

/**
 * Opening theory in the game screen: "Why this move" card, collapsible "Opening ideas"
 * panel, and the post-book advice in the end-state panel.
 *
 * Packs pick a RANDOM variation, so no test assumes a particular line: book moves are
 * read through the hint button (`readBookMove`).
 */

// ── Helpers ───────────────────────────────────────────────────────────────────

async function startPack(page: Page, label: string | RegExp, exact = false) {
  await gotoSetup(page);
  await page.getByText(label, { exact }).click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}
const startQGAsWhite = (page: Page) => startPack(page, "★ Queen's Gambit");
const startMDAsBlack = (page: Page) => startPack(page, '★ Modern Defense');

const whyCard = (page: Page) => page.getByRole('region', { name: 'Why this move' });
const ideasButton = (page: Page) => page.getByRole('button', { name: 'Opening ideas' });
const ideasBody = (page: Page) => page.getByRole('region', { name: 'Opening ideas' });
const endPanel = (page: Page) => page.getByRole('group', { name: 'Training result' });

/** The card's explanation paragraph: the second <p> (the first is the "After 1. e4" line). */
const explanation = (page: Page) => whyCard(page).locator('p').nth(1);
/** The card's "After 1... e5" / "Opening tip" line. */
const afterLine = (page: Page) => whyCard(page).locator('p').nth(0);

/** Waits for the human's turn (or the end panel) and says which one it is. */
async function waitForHumanOrEnd(page: Page): Promise<'human' | 'end'> {
  await expect(endPanel(page).or(page.getByText(/Your turn \(/)).first()).toBeVisible({ timeout: 8_000 });
  return (await endPanel(page).isVisible()) ? 'end' : 'human';
}

/**
 * Plays book moves for the human until the end-state panel shows. At every human turn
 * the Why card must have a non-empty explanation. Returns how many cards were checked.
 */
async function playBookLineCheckingCard(page: Page, side: Side): Promise<number> {
  let checked = 0;
  for (let i = 0; i < 40; i++) {
    if ((await waitForHumanOrEnd(page)) === 'end') return checked;
    await expect(whyCard(page)).toBeVisible();
    expect((await explanation(page).innerText()).trim().length).toBeGreaterThan(20);
    checked++;
    await playMove(page, side, await readBookMove(page));
  }
  throw new Error('book line did not end within 40 human moves');
}

// ── Why this move ─────────────────────────────────────────────────────────────

test.describe('Why this move card', () => {
  test('White (QG): generic tip before the first move, explanation after it, different after the reply', async ({ page }) => {
    await startQGAsWhite(page);
    await expect(whyCard(page)).toBeVisible();
    // Never empty: before any move it shows the generic opening tip.
    await expect(afterLine(page)).toHaveText('Opening tip');
    expect((await explanation(page).innerText()).trim().length).toBeGreaterThan(20);

    await playMove(page, 'white', await readBookMove(page));
    // The human's first move is ply 1: "After 1. <san>".
    await expect(afterLine(page)).toHaveText(/^After 1\. \S+$/);
    const afterHuman = (await whyCard(page).innerText()).trim();
    expect((await explanation(page).innerText()).trim().length).toBeGreaterThan(20);

    // The computer's reply (ply 2) changes the card.
    await expect(afterLine(page)).toHaveText(/^After 1\.\.\. \S+$/, { timeout: 8_000 });
    const afterReply = (await whyCard(page).innerText()).trim();
    expect(afterReply).not.toBe(afterHuman);
    expect((await explanation(page).innerText()).trim().length).toBeGreaterThan(20);
  });

  test('Black (Modern): card explains the computer\'s first move without any click', async ({ page }) => {
    await startMDAsBlack(page);
    await expect(afterLine(page)).toHaveText(/^After 1\. \S+$/, { timeout: 8_000 });
    expect((await explanation(page).innerText()).trim().length).toBeGreaterThan(20);
    // Human's reply moves the card on to ply 2.
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible();
    await playMove(page, 'black', await readBookMove(page));
    await expect(afterLine(page)).toHaveText(/^After 1\.\.\. \S+$/);
    expect((await explanation(page).innerText()).trim().length).toBeGreaterThan(20);
  });

  test('whole line: every human turn has a non-empty explanation; prefix matches say so', async ({ page }) => {
    await startQGAsWhite(page);
    const checked = await playBookLineCheckingCard(page, 'white');
    expect(checked).toBeGreaterThan(0);

    // Whatever the note says, it names the position it explains.
    const note = whyCard(page).getByText(/Nearest explained position/);
    if (await note.count()) {
      await expect(note.first()).toHaveText(/Nearest explained position — after \d+\.(\.\.)? \S+/);
    }
  });

  test('Italian: after the reply the card shows annotation text, not the generic tip', async ({ page }) => {
    await startPack(page, 'Italian Game', true);
    // Before any move the card shows the generic tip.
    await expect(afterLine(page)).toHaveText('Opening tip');
    const genericTip = (await explanation(page).innerText()).trim();
    expect(genericTip.length).toBeGreaterThan(20);

    // Play the book move read from the hint; the computer then replies (ply 2).
    await playMove(page, 'white', await readBookMove(page));
    await expect(afterLine(page)).toHaveText(/^After 1\.\.\. \S+$/, { timeout: 8_000 });
    const annotated = (await explanation(page).innerText()).trim();
    expect(annotated.length).toBeGreaterThan(20);
    expect(annotated).not.toBe(genericTip);
    // An annotated position also has an "Alternative:" line.
    await expect(whyCard(page).getByText(/^Alternative:/)).toBeVisible();
  });

  test('Undo moves the card back to the previous move', async ({ page }) => {
    await startQGAsWhite(page);
    await playMove(page, 'white', await readBookMove(page));
    await expect(afterLine(page)).toHaveText(/^After 1\.\.\. \S+$/, { timeout: 8_000 });
    await expect(page.getByText(/Your turn \(White\)|Opening complete/).first()).toBeVisible();
    await page.getByRole('button', { name: '↩ Undo' }).click();
    await expect(afterLine(page)).toHaveText('Opening tip');
  });

  test('card is a labelled region, not a live region (too chatty)', async ({ page }) => {
    await startQGAsWhite(page);
    await expect(whyCard(page)).toBeVisible();
    await expect(whyCard(page)).not.toHaveAttribute('aria-live', /.+/);
    await expect(whyCard(page).locator('[aria-live]')).toHaveCount(0);
  });

  test('phone viewport: card fits the screen width', async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 740 });
    await startQGAsWhite(page);
    await playMove(page, 'white', await readBookMove(page));
    await expect(afterLine(page)).toHaveText(/^After 1\.\.\. \S+$/, { timeout: 8_000 });
    const box = await whyCard(page).boundingBox();
    expect(box).not.toBeNull();
    expect(box!.x).toBeGreaterThanOrEqual(0);
    expect(box!.x + box!.width).toBeLessThanOrEqual(360);
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(overflow).toBeLessThanOrEqual(0);
  });
});

// ── Opening ideas ─────────────────────────────────────────────────────────────

test.describe('Opening ideas panel', () => {
  test('toggles open and closed', async ({ page }) => {
    await startQGAsWhite(page);
    const btn = ideasButton(page);
    await expect(btn).toBeVisible();

    // Desktop viewport: open by default.
    await expect(btn).toHaveAttribute('aria-expanded', 'true');
    await expect(ideasBody(page)).toBeVisible();
    for (const h of ['The big idea', 'Pawn structure', 'Your plans', "Your opponent's plans", 'Common mistakes', 'When to choose it']) {
      await expect(ideasBody(page).getByRole('heading', { name: h })).toBeVisible();
    }
    expect((await ideasBody(page).innerText()).length).toBeGreaterThan(200);

    await btn.click();
    await expect(btn).toHaveAttribute('aria-expanded', 'false');
    await expect(ideasBody(page)).toHaveCount(0);

    await btn.click();
    await expect(btn).toHaveAttribute('aria-expanded', 'true');
    await expect(ideasBody(page)).toBeVisible();
  });

  test('phone viewport: collapsed by default, opens on tap', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await startQGAsWhite(page);
    const btn = ideasButton(page);
    await expect(btn).toHaveAttribute('aria-expanded', 'false');
    await expect(ideasBody(page)).toHaveCount(0);
    await btn.click();
    await expect(btn).toHaveAttribute('aria-expanded', 'true');
    await expect(ideasBody(page)).toBeVisible();
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(overflow).toBeLessThanOrEqual(0);
  });

  test('landscape phone (844x390): starts collapsed, game opens scrolled to the top, board is on screen', async ({ page }) => {
    await page.setViewportSize({ width: 844, height: 390 });
    await startQGAsWhite(page);
    await expect(ideasButton(page)).toHaveAttribute('aria-expanded', 'false');
    await expect(ideasBody(page)).toHaveCount(0);
    // No manual scrolling: the game screen must open at the top by itself. The board
    // must begin on the first screen: its top row is fully visible (the board itself is
    // taller than 390 px, so only the start can be asked for).
    await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0);
    // "Opening ideas" sits below the board and its controls, so it is not on the first screen.
    await expect(ideasButton(page)).toBeVisible();
    await expect(boardCell(page, 'a8', 'white')).toBeInViewport({ ratio: 1 });
    const box = await boardCell(page, 'a8', 'white').boundingBox();
    expect(box).not.toBeNull();
    expect(box!.y + box!.height).toBeLessThanOrEqual(390);
  });

  test('game opens at the top even when the setup screen was scrolled down', async ({ page }) => {
    await page.setViewportSize({ width: 844, height: 390 });
    await gotoSetup(page);
    await page.getByText("★ Queen's Gambit", { exact: false }).click();
    await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
    expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0);
  });

  test('short laptop (1280x650): starts collapsed', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 650 });
    await startQGAsWhite(page);
    await expect(ideasButton(page)).toHaveAttribute('aria-expanded', 'false');
  });

  test('follows resize until the user toggles it, then keeps their choice', async ({ page }) => {
    await startQGAsWhite(page); // default desktop viewport: open
    await expect(ideasButton(page)).toHaveAttribute('aria-expanded', 'true');

    // Rotating to landscape-phone size before any toggle collapses it ...
    await page.setViewportSize({ width: 844, height: 390 });
    await expect(ideasButton(page)).toHaveAttribute('aria-expanded', 'false');
    // ... and back to a roomy window opens it again.
    await page.setViewportSize({ width: 1280, height: 800 });
    await expect(ideasButton(page)).toHaveAttribute('aria-expanded', 'true');

    // After a toggle the choice is the user's: resizing no longer changes it.
    await ideasButton(page).click();
    await expect(ideasButton(page)).toHaveAttribute('aria-expanded', 'false');
    await page.setViewportSize({ width: 1400, height: 900 });
    await page.waitForTimeout(300);
    await expect(ideasButton(page)).toHaveAttribute('aria-expanded', 'false');
  });

  test('toggling does not disturb the game', async ({ page }) => {
    await startQGAsWhite(page);
    await ideasButton(page).click();
    await ideasButton(page).click();
    await playMove(page, 'white', await readBookMove(page));
    await expect(afterLine(page)).toHaveText(/^After 1\.\.\. \S+$/, { timeout: 8_000 });
  });

  const packs: [string, string | RegExp, boolean][] = [
    ["Queen's Gambit", "★ Queen's Gambit", false],
    ['Modern Defense', '★ Modern Defense', false],
    ['Pirc Defense', '★ Pirc Defense', false],
    ["King's Indian Defense", "★ King's Indian Defense", false],
    ['Italian Game', 'Italian Game', true],
    ['Caro-Kann Defense', 'Caro-Kann Defense', true],
  ];
  for (const [name, label, exact] of packs) {
    test(`${name}: has Opening ideas and a Why card`, async ({ page }) => {
      await startPack(page, label, exact);
      await expect(ideasButton(page)).toBeVisible();
      await expect(ideasBody(page).getByRole('heading', { name: 'The big idea' })).toBeVisible();
      await expect(whyCard(page)).toBeVisible();
      expect((await explanation(page).innerText()).trim().length).toBeGreaterThan(20);
    });
  }
});

// ── End of book ───────────────────────────────────────────────────────────────

test.describe('End of book advice', () => {
  const KINDS = ['Trade', 'Keep closed', 'Break', 'Watch', 'Endgame'];

  async function expectAdvice(page: Page) {
    const panel = endPanel(page);
    await expect(panel.getByText(/^Position:/)).toBeVisible();
    await expect(panel.getByText(/^Plan:/)).toBeVisible();
    const items = panel.getByRole('list', { name: 'Strategic advice' }).getByRole('listitem');
    const n = await items.count();
    expect(n).toBeGreaterThan(0);
    for (let i = 0; i < n; i++) {
      // Badge is TEXT (not colour only) and is one of the five kinds, followed by the advice text.
      const badge = (await items.nth(i).locator('span').nth(0).innerText()).trim();
      expect(KINDS).toContain(badge);
      expect((await items.nth(i).locator('span').nth(1).innerText()).trim().length).toBeGreaterThan(15);
    }
    // Navigation is kept.
    await expect(panel.getByRole('button', { name: '↩ Undo', exact: true })).toBeVisible();
    await expect(panel.getByRole('button', { name: 'Try another variation', exact: true })).toBeVisible();
    await expect(panel.getByRole('button', { name: '← Setup', exact: true })).toBeVisible();
  }

  test('White (QG): finishing the line shows position, plan and badged advice', async ({ page }) => {
    await startQGAsWhite(page);
    await playBookLineCheckingCard(page, 'white');
    await expect(endPanel(page).getByRole('heading', { name: 'Book line complete', exact: true })).toBeVisible();
    await expectAdvice(page);
  });

  test('Black (Modern): finishing the line shows position, plan and badged advice', async ({ page }) => {
    await startMDAsBlack(page);
    await playBookLineCheckingCard(page, 'black');
    await expect(endPanel(page).getByRole('heading', { name: 'Book line complete', exact: true })).toBeVisible();
    await expectAdvice(page);
  });

  test('leaving the book (Practice) also shows the advice', async ({ page }) => {
    await startQGAsWhite(page);
    await page.getByRole('button', { name: /Drill/ }).click(); // → Practice
    await expect(page.getByRole('button', { name: /Practice/ })).toBeVisible();
    // a2-a3 is never a QG book move.
    await playMove(page, 'white', { from: 'a2', to: 'a3' });
    await expect(endPanel(page).getByRole('heading', { name: /You left the book/ })).toBeVisible();
    await expectAdvice(page);
    // The Why card is still there and still has text.
    expect((await explanation(page).innerText()).trim().length).toBeGreaterThan(20);
  });

  test('Undo from the end panel removes the advice and keeps the game going', async ({ page }) => {
    await startQGAsWhite(page);
    await playBookLineCheckingCard(page, 'white');
    await expectAdvice(page);
    await endPanel(page).getByRole('button', { name: '↩ Undo', exact: true }).click();
    await expect(endPanel(page)).toHaveCount(0);
    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
    await expect(whyCard(page)).toBeVisible();
  });
});

// ── Lifecycle: no uncaught page errors ───────────────────────────────────────

test.describe('Board lifecycle raises no page errors', () => {
  test('Back to Setup, New Game x3 and several resizes/rotations stay error-free', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', e => errors.push(`pageerror: ${e.name}: ${e.message}`));
    page.on('console', m => { if (m.type() === 'error') errors.push(`console.error: ${m.text()}`); });
    const resizeAll = async () => {
      for (const [width, height] of [[800, 500], [844, 390], [390, 844], [1280, 800], [600, 700]]) {
        await page.setViewportSize({ width, height });
        await page.waitForTimeout(50);
      }
    };

    await startQGAsWhite(page);
    await page.getByRole('button', { name: '← Setup' }).click();
    await expect(page.getByRole('button', { name: '▶ Start Opening' })).toBeVisible();
    // The board (and its resize listener) is gone: resizing must not touch it.
    await resizeAll();

    await page.getByText("★ Queen's Gambit", { exact: false }).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    for (let i = 0; i < 3; i++) {
      await page.getByRole('button', { name: 'New Game' }).click();
      await waitForGameScreen(page);
      await expect(whyCard(page)).toBeVisible();
    }
    await resizeAll();
    await expect(ideasButton(page)).toBeVisible();

    // Leave once more and rotate again: every earlier mount must be fully cleaned up.
    await page.getByRole('button', { name: '← Setup' }).click();
    await expect(page.getByRole('button', { name: '▶ Start Opening' })).toBeVisible();
    await resizeAll();

    expect(errors).toEqual([]);
  });
});
