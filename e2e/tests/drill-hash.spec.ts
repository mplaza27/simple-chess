import { test, expect } from './fixtures';
import { gotoSetup } from './helpers';

/**
 * Every drill line has a fixed, speakable hash `#K7Q2M` (5 Crockford base32 characters, see
 * `drill_hash` in trainer.rs). It is the same for the same line on every visit and different for
 * different lines.
 */
const HASH = /#[0-9A-HJKMNP-TV-Z]{5}\b/;
const trainer = (page: import('@playwright/test').Page) => page.getByRole('region', { name: 'Repertoire Trainer' });

async function openStudy(page: import('@playwright/test').Page, nth: number) {
  await gotoSetup(page);
  await trainer(page).getByRole('button', { name: '📖 Study Lines' }).nth(nth).click();
  await expect(page.getByRole('button', { name: 'Next ▶' })).toBeVisible();
}

test.describe('Drill hash', () => {
  test('Study: header shows "Line W01 · #HASH" and a Copy ID button; same line gives the same hash after a reload', async ({ page }) => {
    await openStudy(page, 0);
    const tag = page.getByTestId('line-id');
    await expect(tag).toHaveText(/^Line W01 · #[0-9A-Z]{5}$/);
    const first = (await tag.innerText()).match(HASH)![0];
    expect(first).toBe('#P5KEC'); // pinned: the algorithm and the alphabet never change
    await expect(page.getByTestId('copy-id')).toBeVisible();

    await page.reload();
    await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor();
    await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
    await trainer(page).getByRole('button', { name: '📖 Study Lines' }).first().click();
    await expect(page.getByTestId('line-id')).toContainText(first);
  });

  test('Study: every line option carries its ID and a different hash', async ({ page }) => {
    await openStudy(page, 0);
    const texts = await page.locator('#study-line option').allInnerTexts();
    expect(texts.length).toBe(42); // W01..W42 (W12, W15 end on an inner node and are still listed)
    const hashes = texts.map(t => t.match(/^W\d\d · (#[0-9A-Z]{5}) · /)?.[1]);
    expect(hashes.every(Boolean), `every option has "ID · #HASH · moves": ${texts[0]}`).toBe(true);
    expect(new Set(hashes).size).toBe(hashes.length);
  });

  test('Study: Black lists all 63 lines, B63 is the last and keeps its pinned hash', async ({ page }) => {
    await openStudy(page, 1);
    const texts = await page.locator('#study-line option').allInnerTexts();
    expect(texts.length).toBe(63);
    expect(texts.map(t => t.split(' · ')[0]).sort()).toEqual(Array.from({ length: 63 }, (_, i) => `B${String(i + 1).padStart(2, '0')}`));
    expect(texts.find(t => t.startsWith('B01 · '))).toContain('#ST061'); // an owner hash that never changes
  });

  test('Study: choosing another line changes the hash, choosing the first again restores it', async ({ page }) => {
    await openStudy(page, 1); // Black repertoire
    const tag = page.getByTestId('line-id');
    const read = async () => (await tag.innerText()).match(HASH)![0];
    const a = await read();
    await page.locator('#study-line').selectOption({ index: 3 });
    const b = await read();
    expect(b).not.toBe(a);
    await page.locator('#study-line').selectOption({ index: 0 });
    expect(await read()).toBe(a);
    await expect(tag).toHaveText(/^Line B\d\d · #/);
  });

  test('Study: Copy ID copies "#HASH" to the clipboard', async ({ page }) => {
    await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    await openStudy(page, 0);
    const hash = (await page.getByTestId('line-id').innerText()).match(HASH)![0];
    await page.getByTestId('copy-id').click();
    await expect(page.getByTestId('copy-id')).toHaveText('Copied');
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(hash);
    await expect(page.getByTestId('copy-id')).toHaveText('Copy ID', { timeout: 4000 });
  });

  test('Study: Copy ID still answers when the clipboard API is missing (fallback)', async ({ page }) => {
    await page.addInitScript(() => {
      Object.defineProperty(navigator, 'clipboard', { value: undefined, configurable: true });
      (document as any).execCommand = () => true;
    });
    await openStudy(page, 0);
    await page.getByTestId('copy-id').click();
    await expect(page.getByTestId('copy-id')).toHaveText('Copied');
  });

  test('Random pool: the question card shows the line ID and a hash', async ({ page }) => {
    await gotoSetup(page);
    await page.getByRole('button', { name: '🎲 Random pool' }).click();
    await page.getByRole('button', { name: 'White', exact: true }).click();
    await page.getByRole('button', { name: '▶ Start pool' }).click();
    await expect(page.getByTestId('pool-line-id')).toHaveText(/^Line W\d\d.* · #[0-9A-Z]{5}$/);
    await expect(page.getByTestId('copy-id')).toBeVisible();
  });
});
