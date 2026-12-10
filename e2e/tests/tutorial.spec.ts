import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { boardCell, TUTORIAL_KEY } from './helpers';

// The guided tutorial (src/tutorial_view.rs). Every other spec seeds the "seen" flag in the
// fixture; these tests need the first-visit behaviour, so they opt out.
test.use({ tutorialSeen: false });

/** Step ids in order (STEPS in tutorial_view.rs). */
const STEP_IDS = ['purpose', 'openings', 'request', 'white', 'move1', 'miss', 'move2', 'bar', 'hint', 'done'];
const PROGRESS_KEY = 'simple-chess.progress.v1';

/** Opens the app without waiting for the opening data (the tour does not need it). */
async function open(page: Page): Promise<void> {
  await page.goto('/');
  await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor({ state: 'visible' });
}

const card = (page: Page) => page.getByRole('dialog');
const ring = (page: Page) => page.locator('.sc-tour-ring');
const nextBtn = (page: Page) => card(page).getByRole('button', { name: 'Next', exact: true });
const backBtn = (page: Page) => card(page).getByRole('button', { name: 'Back', exact: true });
const skipBtn = (page: Page) => card(page).getByRole('button', { name: 'Skip tour' });
const howItWorks = (page: Page) => page.getByRole('button', { name: /How it works/ });

async function currentStep(page: Page): Promise<string | null> {
  return card(page).getAttribute('data-tour-step');
}

async function expectStep(page: Page, id: string): Promise<void> {
  await expect(card(page)).toHaveAttribute('data-tour-step', id);
}

/** Goes to step `id` with the visible Next button (autoplay steps play their move). */
async function nextUntil(page: Page, id: string): Promise<void> {
  for (let guard = 0; guard < STEP_IDS.length; guard++) {
    const now = await currentStep(page);
    if (now === id) return;
    // A move step highlights squares only on the player's turn: wait for the ring first.
    await expect(ring(page)).toBeVisible();
    await nextBtn(page).click();
    const idx = STEP_IDS.indexOf(now!);
    await expectStep(page, STEP_IDS[idx + 1]);
  }
  await expectStep(page, id);
}

/**
 * The ring must surround the spotlit element(s): the centre of every matching element's visible
 * part lies inside the ring box. Retries while the overlay re-measures after a scroll.
 */
async function expectRingAroundTarget(page: Page): Promise<void> {
  await expect(ring(page)).toBeVisible();
  const spot = (await card(page).getAttribute('data-tour-spot'))!;
  await expect.poll(async () => page.evaluate((sel) => {
    const ringEl = document.querySelector('.sc-tour-ring');
    if (!ringEl) return 'no ring';
    const r = ringEl.getBoundingClientRect();
    const els = Array.from(document.querySelectorAll(sel));
    if (els.length === 0) return 'no element matches ' + sel;
    const vw = window.innerWidth, vh = window.innerHeight;
    for (const el of els) {
      const b = el.getBoundingClientRect();
      if (b.width === 0 || b.height === 0) continue;
      const cx = (Math.max(b.left, 0) + Math.min(b.right, vw)) / 2;
      const cy = (Math.max(b.top, 0) + Math.min(b.bottom, vh)) / 2;
      if (cx < r.left - 1 || cx > r.right + 1 || cy < r.top - 1 || cy > r.bottom + 1) {
        return `ring does not contain the centre of ${sel}`;
      }
    }
    return 'ok';
  }, spot), { message: `ring around ${spot}` }).toBe('ok');
}

function sentenceCount(text: string): number {
  return text.split(/[.!?]/).map(s => s.trim()).filter(Boolean).length;
}

/** Every text block in the tour card is at most two sentences (the owner's rule, checked on screen). */
async function expectShortTexts(page: Page): Promise<void> {
  const blocks = await card(page).locator('h2, p:not(.sc-tour-count)').allInnerTexts();
  expect(blocks.length).toBeGreaterThan(1);
  for (const t of blocks) expect(sentenceCount(t), t).toBeLessThanOrEqual(2);
}

/** A request URL that would be a real Formspree/opening-request submission. */
function isRequestSubmission(url: string): boolean {
  return /formspree\.io|127\.0\.0\.1:9\/|\/f\/tour-test/.test(url);
}

test.describe('Guided tutorial: start, skip, re-open', () => {
  test('auto-starts on the first visit, with a titled dialog and step dots', async ({ page }) => {
    await open(page);
    await expect(card(page)).toBeVisible();
    await expectStep(page, 'purpose');
    await expect(card(page).getByRole('heading', { name: 'Welcome to Simple Chess' })).toBeVisible();
    await expect(card(page)).toContainText('Step 1 of 10');
    await expect(card(page).getByRole('group', { name: 'Step 1 of 10' })).toBeVisible();
    await expect(card(page).locator('.sc-tour-dot')).toHaveCount(10);
    await expect(card(page).locator('.sc-tour-dot[data-on="true"]')).toHaveCount(1);
    // Nothing is stored until the tour is finished or skipped.
    expect(await page.evaluate((k) => localStorage.getItem(k), TUTORIAL_KEY)).toBeNull();
  });

  test('focus starts on Next; Back is disabled on step 1', async ({ page }) => {
    await open(page);
    await expect(nextBtn(page)).toBeFocused();
    await expect(backBtn(page)).toBeDisabled();
  });

  test('Skip persists: no tour after a reload, and the seen key is stored', async ({ page }) => {
    await open(page);
    await skipBtn(page).click();
    await expect(card(page)).toHaveCount(0);
    expect(await page.evaluate((k) => localStorage.getItem(k), TUTORIAL_KEY)).toBeTruthy();

    await page.reload();
    await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor({ state: 'visible' });
    await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
    await expect(card(page)).toHaveCount(0);
    await expect(ring(page)).toHaveCount(0);
  });

  test('Escape skips the tour and remembers it', async ({ page }) => {
    await open(page);
    await expect(card(page)).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(card(page)).toHaveCount(0);
    expect(await page.evaluate((k) => localStorage.getItem(k), TUTORIAL_KEY)).toBeTruthy();
  });

  test('a stored seen value (any non-empty) suppresses the auto-start', async ({ page }) => {
    await page.addInitScript((k) => localStorage.setItem(k, '1'), TUTORIAL_KEY);
    await open(page);
    await expect(howItWorks(page)).toBeVisible();
    await expect(card(page)).toHaveCount(0);
  });

  test('"How it works" is a big visible button that re-opens the tour at step 1', async ({ page }) => {
    await open(page);
    await skipBtn(page).click();
    await expect(card(page)).toHaveCount(0);
    // Focus returns to the button that re-opens the tour.
    await expect(howItWorks(page)).toBeFocused();
    const box = (await howItWorks(page).boundingBox())!;
    expect(box.height).toBeGreaterThanOrEqual(44);

    await howItWorks(page).click();
    await expect(card(page)).toBeVisible();
    await expectStep(page, 'purpose');
    await expect(nextBtn(page)).toBeFocused();
  });

  test('Back moves to the previous step', async ({ page }) => {
    await open(page);
    await nextBtn(page).click();
    await expectStep(page, 'openings');
    await backBtn(page).click();
    await expectStep(page, 'purpose');
  });
});

test.describe('Guided tutorial: steps', () => {
  test('every step highlights an element that exists, with short texts', async ({ page }) => {
    await open(page);
    for (let i = 0; i < STEP_IDS.length; i++) {
      await expectStep(page, STEP_IDS[i]);
      await expectRingAroundTarget(page);
      await expectShortTexts(page);
      if (i === STEP_IDS.length - 1) break;
      if (STEP_IDS[i] === 'white') {
        await expect(page.locator('.sc-tour-pointer')).toContainText('Tap here');
      }
      await nextBtn(page).click();
    }
    // The last step offers Done.
    await expect(card(page).getByRole('button', { name: 'Done', exact: true })).toBeVisible();
    await card(page).getByRole('button', { name: 'Done', exact: true }).click();
    await expect(card(page)).toHaveCount(0);
    expect(await page.evaluate((k) => localStorage.getItem(k), TUTORIAL_KEY)).toBeTruthy();
    // Back on the landing page, with the sandbox gone.
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
    await expect(page.locator('.sc-sandbox-note')).toHaveCount(0);
  });

  test('the purpose step says what the app is for', async ({ page }) => {
    await open(page);
    await expect(card(page)).toContainText('Learn one opening for White and one for Black.');
    await expect(card(page)).toContainText('progress bar');
  });

  test('openings step: a big "Tap here" pointer, tapping a pack card moves on', async ({ page }) => {
    await open(page);
    await nextBtn(page).click();
    await expectStep(page, 'openings');
    await expect(page.locator('.sc-tour-pointer')).toContainText('Tap here');
    const priorities = page.getByRole('region', { name: 'Your priorities', exact: true });
    await priorities.getByRole('button', { name: /Pirc Defense/ }).click();
    await expectStep(page, 'request');
    // Tapping during the tour advances to the next step but leaves no selection behind.
    await expect(priorities.getByRole('button', { name: /Pirc Defense/ })).toHaveAttribute('aria-pressed', 'false');
  });

  test('the dimmed backdrop blocks clicks outside the spotlight', async ({ page }) => {
    await open(page);
    await nextBtn(page).click();
    await expectStep(page, 'openings');
    await expect(ring(page)).toBeVisible();
    // The Reset button is outside the spotlight: the dim panel intercepts the click.
    const reset = page.getByRole('button', { name: '↺ Reset progress' });
    await expect(reset.click({ timeout: 1500 })).rejects.toThrow();
    await expect(page.getByText('Reset all progress?')).toHaveCount(0);
  });

  test('request step never submits anything', async ({ page }) => {
    const sent: string[] = [];
    page.on('request', r => { if (isRequestSubmission(r.url())) sent.push(`${r.method()} ${r.url()}`); });
    await open(page);
    await nextUntil(page, 'request');
    await expect(card(page)).toContainText('Nothing is sent during this tour.');

    // Use the form the way a user would: search, pick the missing opening, press Request.
    const search = page.getByRole('textbox', { name: 'Search openings' });
    await search.fill('sicilian');
    await page.getByRole('button', { name: /Sicilian Defense/ }).click();
    await expect(page.getByText('Sicilian Defense is not yet available.')).toBeVisible();
    const submit = page.getByRole('button', { name: '📩 Request this opening' });
    const hasSubmit = await submit.isVisible().catch(() => false);
    if (hasSubmit) {
      await submit.click();
      await expect(page.getByText(/Tour preview: nothing was sent/)).toBeVisible();
    } else {
      await expect(page.getByText(/temporarily closed/)).toBeVisible();
    }
    await expectStep(page, 'request'); // still on the request step
    await page.waitForTimeout(300);
    expect(sent, 'the tour must not send a request').toEqual([]);

    // Sanity check of this test: after the tour a press does try to send (when configured).
    await skipBtn(page).click();
    if (hasSubmit) {
      await page.getByRole('button', { name: '📩 Request this opening' }).click();
      await expect.poll(() => sent.length).toBeGreaterThan(0);
      await expect(page.getByText(/Tour preview/)).toHaveCount(0);
    }
  });

  test('the preview message does not outlive the tour', async ({ page }) => {
    await open(page);
    await nextUntil(page, 'request');
    await page.getByRole('textbox', { name: 'Search openings' }).fill('sicilian');
    await page.getByRole('button', { name: /Sicilian Defense/ }).click();
    const submit = page.getByRole('button', { name: '📩 Request this opening' });
    test.skip(!(await submit.isVisible().catch(() => false)), 'build has no Formspree endpoint');
    await submit.click();
    await expect(page.getByText(/Tour preview/)).toBeVisible();
    await skipBtn(page).click();
    await expect(page.getByText(/Tour preview/)).toHaveCount(0);
  });

  test('request step: picking an available opening from the search results selects no pack', async ({ page }) => {
    await open(page);
    await nextUntil(page, 'request');
    await page.getByRole('textbox', { name: 'Search openings' }).fill('queen');
    await page.locator('.sc-row').filter({ hasText: "Queen's Gambit" }).first().click();
    await expectStep(page, 'request');
    await expect(page.locator('.sc-card[aria-pressed="true"]')).toHaveCount(0);
    await expect(page.getByRole('button', { name: /Start Opening/ })).toBeDisabled();
    // Nothing is left behind after the tour ends either.
    await skipBtn(page).click();
    await expect(page.locator('.sc-card[aria-pressed="true"]')).toHaveCount(0);
    await expect(page.getByRole('button', { name: /Start Opening/ })).toBeDisabled();
  });

  test('White step: tapping Continue Drill opens the practice drill and the tour follows', async ({ page }) => {
    await open(page);
    await nextUntil(page, 'white');
    await expect(page.locator('.sc-tour-pointer')).toContainText('Tap here');
    const white = page.locator('[data-tour="learn-white"]');
    await white.getByRole('button', { name: '▶ Continue Drill' }).click();
    await expectStep(page, 'move1');
    await expect(page.getByRole('heading', { name: "White: Queen's Gambit" })).toBeVisible();
    await expect(page.locator('.sc-sandbox-note')).toContainText('nothing here is saved');
    await expectRingAroundTarget(page);
    // The glowing squares are d2 -> d4.
    await expect(page.locator('[data-tour="next-from"]')).toHaveAttribute('data-sq', 'd2');
    await expect(page.locator('[data-tour="next-to"]')).toHaveAttribute('data-sq', 'd4');
  });

  test('guided example: move, mistake with auto-hint, move, bar, hint — and nothing is saved', async ({ page }) => {
    await open(page);
    await nextUntil(page, 'white');
    await page.locator('[data-tour="learn-white"]').getByRole('button', { name: '▶ Continue Drill' }).click();
    await expectStep(page, 'move1');

    const levelBar = page.getByRole('progressbar', { name: 'Level progress' });
    await expect(levelBar).toHaveAttribute('aria-valuenow', '20'); // Nc3 is already known

    // 1. d4 (the user plays it): the bar rises, the tour moves to the mistake step.
    await boardCell(page, 'd2').click();
    await boardCell(page, 'd4').click();
    await expectStep(page, 'miss');
    await expect(levelBar).toHaveAttribute('aria-valuenow', '40');
    await expect(page.getByRole('status').filter({ hasText: 'Correct!' })).toBeVisible();

    // 2. A wrong move on purpose: the right move is shown at once (auto-hint).
    await expect(page.locator('[data-tour="board"]')).toBeVisible();
    await expect(boardCell(page, 'd5')).toContainText('♟'); // the opponent has replied
    await boardCell(page, 'a2').click();
    await boardCell(page, 'a3').click();
    await expect(page.getByRole('alert').filter({ hasText: 'Not the repertoire move' })).toBeVisible();
    await expectStep(page, 'move2');
    // The hint squares c2 -> c4 are lit.
    await expect(page.locator('[data-tour="next-from"]')).toHaveAttribute('data-sq', 'c2');
    await expectRingAroundTarget(page);

    // 3. c4: correct, but after a miss it earns no credit, so the bar stays.
    await boardCell(page, 'c2').click();
    await boardCell(page, 'c4').click();
    await expectStep(page, 'bar');
    await expect(page.getByRole('status').filter({ hasText: 'No streak credit' })).toBeVisible();
    await expect(levelBar).toHaveAttribute('aria-valuenow', '40');
    await expectRingAroundTarget(page);
    await expect(card(page)).toContainText('At 90% the next level unlocks.');

    // 4. Hint step: the hint resets the move that was already known, the bar drops.
    await nextBtn(page).click();
    await expectStep(page, 'hint');
    await expect(page.locator('[data-tour="hint-btn"]')).toBeEnabled();
    await expectRingAroundTarget(page);
    await page.getByRole('button', { name: '💡 Hint' }).click();
    // Hint shows on screen and drops bar, but stays on the hint step so the user can read it.
    await expect(page.getByRole('alert').filter({ hasText: '💡 Hint: Play Nc3' })).toBeVisible();
    await expect(levelBar).toHaveAttribute('aria-valuenow', '20');
    await expectStep(page, 'hint');
    await nextBtn(page).click();
    await expectStep(page, 'done');
    // Back on the landing page; the real progress was never touched.
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
    expect(await page.evaluate((k) => localStorage.getItem(k), PROGRESS_KEY)).toBeNull();

    // Final step: Continue Drill ends the tour and opens the real drill.
    await page.locator('[data-tour="learn-white"]').getByRole('button', { name: '▶ Continue Drill' }).click();
    await expect(card(page)).toHaveCount(0);
    await expect(page.getByRole('heading', { name: "White: Queen's Gambit" })).toBeVisible();
    await expect(page.locator('.sc-sandbox-note')).toHaveCount(0);
    await expect(page.getByRole('progressbar', { name: 'Level progress' })).toHaveAttribute('aria-valuenow', '0');
    expect(await page.evaluate((k) => localStorage.getItem(k), TUTORIAL_KEY)).toBeTruthy();
  });

  test('Next on a move step plays the highlighted move for the user', async ({ page }) => {
    await open(page);
    await nextUntil(page, 'move2'); // plays d4 for us, skips the mistake step with Next
    await expect(page.locator('[data-tour="level-bar"]')).toBeVisible();
    await expect(boardCell(page, 'd4')).toContainText('♙');
    await expectStep(page, 'move2');
  });

  test('Back from the drill returns to the White card on the landing page', async ({ page }) => {
    await open(page);
    await nextUntil(page, 'miss');
    await backBtn(page).click();
    await expectStep(page, 'white');
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
    await expectRingAroundTarget(page);
  });

  test('Skip inside the drill returns to the landing page and keeps progress untouched', async ({ page }) => {
    await open(page);
    await nextUntil(page, 'move2');
    await skipBtn(page).click();
    await expect(card(page)).toHaveCount(0);
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
    expect(await page.evaluate((k) => localStorage.getItem(k), PROGRESS_KEY)).toBeNull();
  });

  test('keyboard: pressing a Black Continue Drill during the tour does not leave the tour', async ({ page }) => {
    await open(page);
    await nextBtn(page).click();
    await expectStep(page, 'openings');
    // The tour moves focus to Next shortly after each step change; wait for that first.
    await expect(nextBtn(page)).toBeFocused();
    await page.waitForTimeout(150);
    await page.locator('[data-tour="black-drill"]').focus();
    await page.keyboard.press('Enter');
    await expectStep(page, 'openings');
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
  });

  test('keyboard: Tab key traps focus within the tour dialog', async ({ page }) => {
    await open(page);
    await expectStep(page, 'purpose');
    await expect(nextBtn(page)).toBeFocused();

    // Tab moves to Skip tour
    await page.keyboard.press('Tab');
    await expect(skipBtn(page)).toBeFocused();

    // Next Tab wraps around back to Next (or first interactive element)
    await page.keyboard.press('Tab');
    await expect(nextBtn(page)).toBeFocused();

    // Shift+Tab cycles backwards to Skip tour
    await page.keyboard.press('Shift+Tab');
    await expect(skipBtn(page)).toBeFocused();
  });

  test('real drill outside tour does not ship data-sq or next-from/to on squares', async ({ page }) => {
    await open(page);
    await skipBtn(page).click();
    await page.locator('[data-tour="learn-white"]').getByRole('button', { name: '▶ Continue Drill' }).click();
    await expect(page.getByRole('heading', { name: "White: Queen's Gambit" })).toBeVisible();
    expect(await page.locator('[data-sq]').count()).toBe(0);
    expect(await page.locator('[data-tour="next-from"]').count()).toBe(0);
    expect(await page.locator('[data-tour="next-to"]').count()).toBe(0);
  });
});

test.describe('Guided tutorial: motion preference', () => {
  test('default: the ring pulses (CSS animation)', async ({ page }) => {
    await open(page);
    await expect(ring(page)).toBeVisible();
    const name = await ring(page).evaluate(el => getComputedStyle(el).animationName);
    expect(name).toBe('sc-tour-glow');
  });

  test('prefers-reduced-motion: static thick outline instead of the pulsing glow', async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await open(page);
    await expect(ring(page)).toBeVisible();
    const style = await ring(page).evaluate(el => {
      const s = getComputedStyle(el);
      return { animation: s.animationName, outline: s.outlineWidth, outlineStyle: s.outlineStyle, shadow: s.boxShadow };
    });
    expect(style.animation).toBe('none');
    expect(style.outlineStyle).toBe('solid');
    expect(parseFloat(style.outline)).toBeGreaterThanOrEqual(5);
    expect(style.shadow).toBe('none');
    // The pointer does not bob either.
    await nextBtn(page).click();
    await expect(page.locator('.sc-tour-pointer')).toBeVisible();
    expect(await page.locator('.sc-tour-pointer').evaluate(el => getComputedStyle(el).animationName)).toBe('none');
  });
});

test.describe('Guided tutorial: phone', () => {
  test.use({ viewport: { width: 375, height: 800 } });

  test('buttons are >= 44px, the card fits the screen and the page does not scroll sideways', async ({ page }) => {
    await open(page);
    for (const id of ['purpose', 'openings', 'request', 'white']) {
      await expectStep(page, id);
      await expectRingAroundTarget(page);
      const box = (await card(page).boundingBox())!;
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(375 + 0.5);
      expect(box.y).toBeGreaterThanOrEqual(0);
      expect(box.y + box.height).toBeLessThanOrEqual(800 + 0.5);
      for (const b of [nextBtn(page), skipBtn(page)]) {
        expect((await b.boundingBox())!.height).toBeGreaterThanOrEqual(44);
      }
      if (id !== 'purpose') expect((await backBtn(page).boundingBox())!.height).toBeGreaterThanOrEqual(44);
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)).toBe(true);
      await nextBtn(page).click();
    }
  });

  test('the drill steps work at 375px: the card does not hide the glowing squares', async ({ page }) => {
    await open(page);
    await nextUntil(page, 'move1');
    await expectRingAroundTarget(page);
    const cardBox = (await card(page).boundingBox())!;
    const from = (await page.locator('[data-tour="next-from"]').boundingBox())!;
    const to = (await page.locator('[data-tour="next-to"]').boundingBox())!;
    for (const b of [from, to]) {
      const overlap = b.y < cardBox.y + cardBox.height && b.y + b.height > cardBox.y;
      expect(overlap, 'the card covers a glowing square').toBe(false);
      expect(b.width).toBeGreaterThanOrEqual(44);
    }
    // Playing the move by tapping works through the hole.
    await boardCell(page, 'd2').click();
    await boardCell(page, 'd4').click();
    await expectStep(page, 'miss');
  });
});

test.describe('Guided tutorial: landscape phone', () => {
  test.use({ viewport: { width: 844, height: 390 } });

  test('the card stays inside a short screen and Next stays reachable', async ({ page }) => {
    await open(page);
    await nextBtn(page).click();
    await expectStep(page, 'openings');
    const box = (await card(page).boundingBox())!;
    expect(box.y).toBeGreaterThanOrEqual(0);
    expect(box.y + box.height).toBeLessThanOrEqual(390 + 0.5);
    await expect(nextBtn(page)).toBeInViewport();
  });
});
