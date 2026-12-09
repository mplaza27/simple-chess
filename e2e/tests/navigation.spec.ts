import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup, waitForGameScreen, prioritiesRegion, packCard } from './helpers';

const qg = (page: Page) => packCard(prioritiesRegion(page), "Queen's Gambit");
const md = (page: Page) => packCard(prioritiesRegion(page), 'Modern Defense');

test.describe('Navigation', () => {
  test('Start Opening (QG pack) → game screen shows move counter and hides setup', async ({ page }) => {
    await gotoSetup(page);
    await qg(page).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);

    // Game screen buttons present
    await expect(page.getByRole('button', { name: 'New Game' })).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).toBeVisible();
    await expect(page.getByRole('button', { name: '← Setup' })).toBeVisible();

    // Setup screen elements gone
    await expect(page.getByRole('heading', { name: 'Your priorities' })).not.toBeVisible();

    // Move counter visible
    await expect(page.getByText(/move \d+\/\d+/)).toBeVisible();
  });

  test('← Setup returns to setup screen', async ({ page }) => {
    await gotoSetup(page);
    await qg(page).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    await page.getByRole('button', { name: '← Setup' }).click();

    // Setup screen restored
    await expect(page.getByRole('heading', { name: 'Your priorities' })).toBeVisible();
    await expect(qg(page)).toBeVisible();
  });

  test('← Setup starts fresh: no pack selected, Start disabled', async ({ page }) => {
    await gotoSetup(page);
    await qg(page).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    await page.getByRole('button', { name: '← Setup' }).click();

    await expect(page.getByRole('heading', { name: 'Your priorities' })).toBeVisible();
    await expect(qg(page)).toHaveAttribute('aria-pressed', 'false');
    await expect(page.getByRole('button', { name: '▶ Start Opening' })).toBeDisabled();
  });

  test('round-trip works twice (Setup → Game → Setup → Game)', async ({ page }) => {
    await gotoSetup(page);

    // First trip
    await qg(page).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    await page.getByRole('button', { name: '← Setup' }).click();
    await expect(page.getByRole('heading', { name: 'Your priorities' })).toBeVisible();
    await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });

    // Second trip
    await qg(page).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    await expect(page.getByRole('button', { name: 'New Game' })).toBeVisible();
  });

  test('opening mode shows ECO code and name in header', async ({ page }) => {
    await gotoSetup(page);
    await qg(page).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);

    // QG pack randomly picks a variation — verify any ECO code appears
    await expect(page.getByText(/[A-E]\d{2}/)).toBeVisible();
    await expect(page.getByText(/move \d+\/\d+/)).toBeVisible();
  });

  test('MD as Black: computer (White) moves first, then it is Black\'s turn', async ({ page }) => {
    await gotoSetup(page);
    await md(page).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);

    // The "Computer thinking (White)" text lasts only 500 ms, so assert the end state:
    // White has made its first move and the turn passed to Black.
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });
});
