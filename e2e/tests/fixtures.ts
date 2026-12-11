import { test as base, expect } from '@playwright/test';

/**
 * Shared `test`: every spec imports it from here instead of '@playwright/test'.
 *
 * - An auto fixture collects uncaught page errors (a Rust panic in WASM surfaces as
 *   `RuntimeError: unreachable`) and fails the test if there was any, so a green test
 *   also means "no page errors".
 */
export const test = base.extend<{ pageErrors: string[] }>({
  pageErrors: [
    async ({ page }, use) => {
      const errors: string[] = [];
      page.on('pageerror', err => errors.push(`${err.name}: ${err.message}`));
      await use(errors);
      expect(errors, 'uncaught page errors').toEqual([]);
    },
    { auto: true },
  ],
});

export { expect };
