import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup } from './helpers';

// Opening request flow (setup.rs). Needs a build with
// FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test (the POST is intercepted, nothing leaves the machine).
const ENDPOINT = '**/127.0.0.1:9/f/tour-test';
const STORAGE_KEY = 'chess_opening_requests';

const SEARCH = (page: Page) => page.getByRole('textbox', { name: 'Search openings' });
const REQUEST_BTN = (page: Page) => page.getByRole('button', { name: '📩 Request this opening' });

async function pick(page: Page, query: string, name: string): Promise<void> {
  await SEARCH(page).fill(query);
  await page.getByText(name, { exact: true }).first().click();
  await expect(page.getByText(`${name} is not yet available.`)).toBeVisible();
}

test.describe('Opening request flow', () => {
  test('submit POSTs the opening name and shows success; the 3rd request this week is blocked', async ({ page }) => {
    const bodies: string[] = [];
    await page.route(ENDPOINT, async route => {
      bodies.push(route.request().postData() ?? '');
      await route.fulfill({ status: 200, contentType: 'application/json', body: '{"ok":true}' });
    });
    await gotoSetup(page);

    await pick(page, 'sic', 'Sicilian Defense');
    await expect(page.getByText('2 request(s) remaining this week')).toBeVisible();
    await REQUEST_BTN(page).click();
    await expect(page.getByText('✓ Request submitted!')).toBeVisible();
    expect(bodies).toHaveLength(1);
    expect(JSON.parse(bodies[0])).toEqual({ opening: 'Sicilian Defense' });

    // Second request (a different opening): the panel must offer the button again.
    await pick(page, 'ruy', 'Ruy Lopez');
    await expect(page.getByText('1 request(s) remaining this week')).toBeVisible();
    await REQUEST_BTN(page).click();
    await expect(page.getByText('✓ Request submitted!')).toBeVisible();
    expect(bodies).toHaveLength(2);
    expect(await page.evaluate(k => JSON.parse(localStorage.getItem(k) ?? '[]').length, STORAGE_KEY)).toBe(2);

    // Third: blocked, no button, no POST.
    await pick(page, 'fren', 'French Defense');
    await expect(page.getByText(/used both weekly requests/)).toBeVisible();
    await expect(REQUEST_BTN(page)).toHaveCount(0);
    expect(bodies).toHaveLength(2);
  });

  test('an old request (> 7 days) no longer counts toward the weekly limit', async ({ page }) => {
    await page.addInitScript(k => {
      const old = Date.now() - 8 * 24 * 3600 * 1000;
      if (!localStorage.getItem(k)) localStorage.setItem(k, JSON.stringify([old, old]));
    }, STORAGE_KEY);
    await gotoSetup(page);
    await pick(page, 'sic', 'Sicilian Defense');
    await expect(page.getByText('2 request(s) remaining this week')).toBeVisible();
  });

  for (const [label, fulfill] of [
    ['HTTP 500', (route: any) => route.fulfill({ status: 500, body: 'nope' })],
    ['network error', (route: any) => route.abort()],
  ] as const) {
    test(`failure (${label}) shows an error, keeps the button and does not use up a request`, async ({ page }) => {
      await page.route(ENDPOINT, fulfill);
      await gotoSetup(page);
      await pick(page, 'sic', 'Sicilian Defense');
      await REQUEST_BTN(page).click();
      await expect(page.getByRole('alert').filter({ hasText: /^Error:/ })).toBeVisible();
      await expect(REQUEST_BTN(page)).toBeVisible();
      expect(await page.evaluate(k => localStorage.getItem(k), STORAGE_KEY)).toBeNull();

      // A retry after the server recovers works and then consumes one slot.
      await page.unroute(ENDPOINT);
      await page.route(ENDPOINT, r => r.fulfill({ status: 200, body: '{}' }));
      await REQUEST_BTN(page).click();
      await expect(page.getByText('✓ Request submitted!')).toBeVisible();
      expect(await page.evaluate(k => JSON.parse(localStorage.getItem(k) ?? '[]').length, STORAGE_KEY)).toBe(1);
    });
  }

  test('free-text request works for any opening name', async ({ page }) => {
    let body = '';
    await page.route(ENDPOINT, async route => {
      body = route.request().postData() ?? '';
      await route.fulfill({ status: 200, body: '{}' });
    });
    await gotoSetup(page);
    await SEARCH(page).fill('x');
    await page.getByText('📩 Request something else').click();
    await page.getByPlaceholder(/Scandinavian Defense/).fill('Scandinavian Defense');
    await REQUEST_BTN(page).click();
    await expect(page.getByText('✓ Request submitted!')).toBeVisible();
    expect(JSON.parse(body)).toEqual({ opening: 'Scandinavian Defense' });
  });
});
