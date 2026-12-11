import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup, boardCell } from './helpers';

// A correct-move explanation stays 7.5 s, then fades (opacity only, 600 ms) and is removed.
// GOOD_FEEDBACK_HOLD_MS / FEEDBACK_FADE_MS in trainer_view.rs. The clock is paused after the
// move so the checkpoints are exact.

const good = (page: Page) => page.getByTestId('good-feedback');

async function pauseClock(page: Page) {
  const now = await page.evaluate(() => Date.now());
  await page.clock.pauseAt(now + 50);
}

async function geometry(page: Page) {
  return page.evaluate(() => {
    const sq = document.querySelector('[aria-label^="a1"]') as HTMLElement;
    return { top: sq.getBoundingClientRect().top, scrollY: window.scrollY };
  });
}

async function expectStill(page: Page, base: { top: number; scrollY: number }) {
  const g = await geometry(page);
  expect(Math.abs(g.top - base.top)).toBeLessThanOrEqual(1);
  expect(Math.abs(g.scrollY - base.scrollY)).toBeLessThanOrEqual(1);
}

test.describe('Correct-move explanation hold and fade', () => {
  test.beforeEach(async ({ page }) => {
    await page.clock.install();
    await gotoSetup(page);
    await page.getByRole('region', { name: 'Repertoire Trainer' }).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await expect(page.getByRole('progressbar', { name: 'Level progress' })).toBeVisible();
  });

  test('drill: visible at 7 s, fading after 7.5 s, gone after 8.1 s; nothing moves; the opponent is not delayed', async ({ page }) => {
    await boardCell(page, 'd2', 'white').click();
    await boardCell(page, 'd4', 'white').click();
    await expect(good(page)).toContainText('Correct!');
    await pauseClock(page);
    const base = await geometry(page);

    // The opponent still replies after about a second; the explanation stays.
    await page.clock.runFor(1300);
    await expect(page.getByText(/Black plays d5/)).toBeVisible();
    await expect(good(page)).toBeVisible();
    await expectStill(page, base);

    await page.clock.runFor(5700); // ~7.0 s
    await expect(good(page)).toHaveAttribute('data-fading', 'false');
    await expectStill(page, base);

    await page.clock.runFor(700); // ~7.7 s: fading, still in the DOM
    await expect(good(page)).toHaveAttribute('data-fading', 'true');
    await expectStill(page, base);

    await page.clock.runFor(500); // ~8.2 s
    await expect(good(page)).toHaveCount(0);
    await expectStill(page, base);
  });

  test('drill: the next move replaces the explanation at once and the old timer never clears it', async ({ page }) => {
    await boardCell(page, 'd2', 'white').click();
    await boardCell(page, 'd4', 'white').click();
    await expect(good(page)).toContainText('Correct!');
    await pauseClock(page);
    await page.clock.runFor(1300);
    await expect(page.getByText(/Black plays d5/)).toBeVisible();
    await page.clock.runFor(2000); // ~3.3 s

    await boardCell(page, 'c2', 'white').click();
    await boardCell(page, 'c4', 'white').click();
    await expect(good(page)).toHaveCount(1);
    await expect(good(page)).toHaveAttribute('data-fading', 'false');
    const secondText = await good(page).innerText();
    expect(secondText).toContain('Correct!');

    // Past the FIRST move's 7.5 s + fade (~8.3 s after it) the second text is still fully there.
    await page.clock.runFor(5100);
    await expect(good(page)).toHaveText(secondText);
    await expect(good(page)).toHaveAttribute('data-fading', 'false');

    // The second move's own timer fades it 7.5 s after it was shown.
    await page.clock.runFor(2500);
    await expect(good(page)).toHaveAttribute('data-fading', 'true');
    await page.clock.runFor(700);
    await expect(good(page)).toHaveCount(0);
  });

  test('drill: a wrong move replaces the explanation and is never faded away', async ({ page }) => {
    await boardCell(page, 'd2', 'white').click();
    await boardCell(page, 'd4', 'white').click();
    await expect(good(page)).toContainText('Correct!');
    await pauseClock(page);
    await page.clock.runFor(1300);
    await boardCell(page, 'a2', 'white').click();
    await boardCell(page, 'a3', 'white').click();
    await expect(page.getByRole('alert')).toContainText('Not the repertoire move');
    await expect(good(page)).toHaveCount(0);
    await page.clock.runFor(9000);
    await expect(page.getByRole('alert')).toContainText('Not the repertoire move');
  });
});
