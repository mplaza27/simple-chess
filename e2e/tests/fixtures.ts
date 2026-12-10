import { test as base, expect } from '@playwright/test';
import { seedTutorialSeen } from './helpers';

/**
 * Shared `test`: every spec imports it from here instead of '@playwright/test'.
 *
 * - An auto fixture collects uncaught page errors (a Rust panic in WASM surfaces as
 *   `RuntimeError: unreachable`) and fails the test if there was any, so a green test
 *   also means "no page errors".
 * - An auto fixture marks the guided tutorial as already seen (localStorage
 *   'simple-chess.tutorial.v1', via addInitScript) so its overlay never blocks other specs.
 *   tutorial.spec.ts opts out with `test.use({ tutorialSeen: false })`.
 */
export const test = base.extend<{ pageErrors: string[]; tutorialSeen: boolean; seedTutorial: void }>({
  tutorialSeen: [true, { option: true }],
  pageErrors: [
    async ({ page }, use) => {
      const errors: string[] = [];
      page.on('pageerror', err => errors.push(`${err.name}: ${err.message}`));
      await use(errors);
      expect(errors, 'uncaught page errors').toEqual([]);
    },
    { auto: true },
  ],
  seedTutorial: [
    async ({ page, tutorialSeen }, use) => {
      if (tutorialSeen) await seedTutorialSeen(page);
      await use();
    },
    { auto: true },
  ],
});

export { expect };
