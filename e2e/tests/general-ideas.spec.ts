import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup, waitForGameScreen, readBookMove, playMove, Side } from './helpers';

/**
 * "General ideas": a plain-words checklist (3-6 bullets, each with a text category badge)
 * shown in the Opening ideas panel from move 1 and in the end-of-line panel.
 * Packs pick a RANDOM variation: book moves are read through the hint button.
 */

async function startPack(page: Page, label: string) {
  await gotoSetup(page);
  await page.getByText(label).click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}

const endPanel = (page: Page) => page.getByRole('group', { name: 'Training result' });
const ideasBody = (page: Page) => page.getByRole('region', { name: 'Opening ideas' });
const BADGES = /^(Plan|King safety|Bishops|Knights & trades|Pawn structure|Watch out)$/;

async function playToEnd(page: Page, side: Side) {
  for (let i = 0; i < 40; i++) {
    await expect(endPanel(page).or(page.getByText(/Your turn \(/)).first()).toBeVisible({ timeout: 8_000 });
    if (await endPanel(page).isVisible()) return;
    await playMove(page, side, await readBookMove(page));
  }
  throw new Error('book line did not end within 40 human moves');
}

/** The checklist inside `scope` must have 3-6 items, each with a badge and a real sentence. */
async function expectChecklist(scope: ReturnType<Page['locator']>) {
  const list = scope.getByTestId('general-ideas');
  await expect(list).toBeVisible();
  await expect(list.getByRole('heading', { name: 'General ideas' })).toBeVisible();
  const items = list.getByTestId('general-idea');
  const n = await items.count();
  expect(n).toBeGreaterThanOrEqual(3);
  expect(n).toBeLessThanOrEqual(6);
  for (let i = 0; i < n; i++) {
    const parts = items.nth(i).locator('span');
    await expect(parts.nth(0)).toHaveText(BADGES);
    expect((await parts.nth(1).innerText()).trim().length).toBeGreaterThan(20);
  }
}

for (const [name, label, side] of [
  ['Queen\'s Gambit (White)', "★ Queen's Gambit", 'white'],
  ['Modern Defense (Black)', '★ Modern Defense', 'black'],
] as const) {
  test.describe(name, () => {
    test.use({ viewport: { width: 1280, height: 800 } });

    test('Opening ideas shows the General ideas list from move 1', async ({ page }) => {
      await startPack(page, label);
      await expect(ideasBody(page)).toBeVisible();
      await expectChecklist(ideasBody(page));
    });

    test('the finished line ends with the General ideas list', async ({ page }) => {
      await startPack(page, label);
      await playToEnd(page, side);
      await expectChecklist(endPanel(page));
      // The list sits outside the polite live region (it must not be read out on every line).
      await expect(endPanel(page).locator('[aria-live] [data-testid="general-ideas"]')).toHaveCount(0);
    });
  });
}
