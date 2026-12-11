import { test, expect, Page } from '@playwright/test';
import { gotoSetup, waitForGameScreen, readBookMove, playMove, seedTutorialSeen } from '../tests/helpers';
import * as fs from 'fs';

const OUT = process.env.OUT || '../.agents/shots/after';
const SIZES = [{ w: 1440, h: 900 }, { w: 1280, h: 800 }];

async function shot(page: Page, size: { w: number; h: number }, name: string, full = true) {
  fs.mkdirSync(OUT, { recursive: true });
  await page.waitForTimeout(250);
  await page.screenshot({ path: `${OUT}/${size.w}-${name}.png`, fullPage: full });
}

for (const size of SIZES) {
  test.describe(`${size.w}x${size.h}`, () => {
    test.use({ viewport: { width: size.w, height: size.h } });

    test('setup, packs, learn, tour', async ({ page }) => {
      await page.goto('/');
      await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor();
      await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
      await shot(page, size, '01-tour');
      await page.getByRole('button', { name: /Skip tour/ }).click();
      await shot(page, size, '02-setup-full');
      await shot(page, size, '03-setup-viewport', false);
      const learn = page.getByRole('region', { name: 'Repertoire Trainer' });
      await learn.scrollIntoViewIfNeeded();
      await shot(page, size, '04-learn-home', false);
      await page.getByRole('heading', { name: 'Free practice' }).scrollIntoViewIfNeeded();
      await shot(page, size, '05-free-practice', false);
    });

    test('drill, study, pool, progress', async ({ page }) => {
      await seedTutorialSeen(page);
      await gotoSetup(page);
      const learn = page.getByRole('region', { name: 'Repertoire Trainer' });
      await learn.getByRole('button', { name: '▶ Continue Drill' }).first().click();
      await expect(page.getByRole('progressbar', { name: 'Level progress' })).toBeVisible();
      await shot(page, size, '06-drill');
      await page.getByRole('button', { name: '← Back to Setup' }).click();
      await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
      await learn.getByRole('button', { name: '📖 Study Lines' }).first().click();
      await expect(page.getByRole('button', { name: 'Next ▶' })).toBeVisible();
      await page.getByRole('button', { name: 'Next ▶' }).click();
      await shot(page, size, '07-study');
      await page.getByRole('button', { name: '← Back to Setup' }).click();
      await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
      await page.getByRole('button', { name: '🎲 Random pool' }).click();
      await shot(page, size, '08-pool-setup');
      await page.getByRole('button', { name: '▶ Start pool' }).click();
      await page.waitForTimeout(400);
      await shot(page, size, '09-pool-playing');
    });

    test('free play game and end state', async ({ page }) => {
      await seedTutorialSeen(page);
      await gotoSetup(page);
      await page.getByText('★ Queen\'s Gambit').first().click();
      await page.getByRole('button', { name: '▶ Start Opening' }).click();
      await waitForGameScreen(page);
      await shot(page, size, '10-game-start');
      const end = page.getByRole('group', { name: 'Training result' });
      for (let i = 0; i < 40; i++) {
        await expect(end.or(page.getByText(/Your turn \(/)).first()).toBeVisible({ timeout: 8_000 });
        if (await end.isVisible()) break;
        if (i === 2) await shot(page, size, '11-game-midway');
        await playMove(page, 'white', await readBookMove(page));
      }
      await expect(end).toBeVisible();
      await shot(page, size, '12-end-state');
    });
  });
}
