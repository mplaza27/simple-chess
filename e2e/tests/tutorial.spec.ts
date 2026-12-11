import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';

// The guided tour (src/tutorial_view.rs): a plain Back / Next click-through. It never starts by
// itself: it is opened with "How it works" -> "Start the guided tour".

/** Step ids in order (STEPS in tutorial_view.rs). */
const STEP_IDS = ['purpose', 'openings', 'request', 'learn', 'progress', 'ready'];

/** Loads the app without waiting for the opening data and without starting the tour. */
async function load(page: Page): Promise<void> {
  await page.goto('/');
  await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor({ state: 'visible' });
}

/** Loads the app and starts the tour through How it works -> Start the guided tour. */
async function open(page: Page): Promise<void> {
  await load(page);
  await page.getByRole('button', { name: /How it works/ }).click();
  await page.getByRole('button', { name: 'Start the guided tour' }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
}

const card = (page: Page) => page.getByRole('dialog');
const ring = (page: Page) => page.locator('.sc-tour-ring');
const nextBtn = (page: Page) => card(page).getByRole('button', { name: 'Next', exact: true });
const doneBtn = (page: Page) => card(page).getByRole('button', { name: 'Done', exact: true });
const backBtn = (page: Page) => card(page).getByRole('button', { name: 'Back', exact: true });
const skipBtn = (page: Page) => card(page).getByRole('button', { name: 'Skip tour' });
const howItWorks = (page: Page) => page.getByRole('button', { name: /How it works/ });

async function expectStep(page: Page, id: string): Promise<void> {
  await expect(card(page)).toHaveAttribute('data-tour-step', id);
}

async function goToStep(page: Page, id: string): Promise<void> {
  for (const stepId of STEP_IDS) {
    await expectStep(page, stepId);
    if (stepId === id) return;
    await nextBtn(page).click();
  }
}

/** The outline must surround the target: its centre lies inside the ring box. */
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

/** 'ok' when both the target and the outline start inside the viewport, else a reason. */
function ringOnScreen(page: Page, spot: string): Promise<string> {
  return page.evaluate((sel) => {
    const ringEl = document.querySelector('.sc-tour-ring');
    const target = document.querySelector(sel);
    if (!ringEl || !target) return 'missing';
    const vh = window.innerHeight;
    const r = ringEl.getBoundingClientRect();
    const t = target.getBoundingClientRect();
    if (t.top < 0 || t.top >= vh) return `target top ${t.top} outside 0..${vh}`;
    if (r.top < 0 || r.top >= vh) return `ring top ${r.top} outside 0..${vh}`;
    return 'ok';
  }, spot);
}

function sentenceCount(text: string): number {
  return text.split(/[.!?]/).map(s => s.trim()).filter(Boolean).length;
}

// ── First visit and re-opening ───────────────────────────────────────────────

test.describe('Start and close', () => {
  test('a fresh visit shows no overlay and the page is interactive', async ({ page }) => {
    await load(page);
    await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
    await expect(card(page)).toHaveCount(0);
    await expect(ring(page)).toHaveCount(0);
    await expect(page.locator('[inert]')).toHaveCount(0);
    // Interactive: a pack can be selected.
    await page.getByRole('button', { name: /Queen's Gambit/ }).first().click();
    await expect(page.getByRole('button', { name: /Queen's Gambit/ }).first()).toHaveAttribute('aria-pressed', 'true');
  });

  test('How it works opens a panel with a summary and the start button; Escape closes it', async ({ page }) => {
    await load(page);
    const panel = page.getByTestId('howto-panel');
    await expect(howItWorks(page)).toHaveAttribute('aria-expanded', 'false');
    await expect(panel).toBeHidden();
    await howItWorks(page).click();
    await expect(howItWorks(page)).toHaveAttribute('aria-expanded', 'true');
    await expect(panel).toBeVisible();
    await expect(panel.getByRole('listitem')).toHaveCount(3);
    const start = panel.getByRole('button', { name: 'Start the guided tour' });
    expect((await start.boundingBox())!.height).toBeGreaterThanOrEqual(44);
    await page.keyboard.press('Escape');
    await expect(panel).toBeHidden();
    await expect(howItWorks(page)).toHaveAttribute('aria-expanded', 'false');
    await expect(howItWorks(page)).toBeFocused();
    // Keyboard: Enter opens it again, and the button starts the tour.
    await page.keyboard.press('Enter');
    await expect(panel).toBeVisible();
    await start.click();
    await expect(panel).toBeHidden();
    await expectStep(page, 'purpose');
    await expect(card(page)).toContainText('Step 1 of 6');
    await expect(card(page).getByRole('button')).toHaveCount(3);
    await expect(backBtn(page)).toBeDisabled();
    await expect(nextBtn(page)).toBeFocused();
  });

  test('a reload does not start it either', async ({ page }) => {
    await open(page);
    await skipBtn(page).click();
    await page.reload();
    await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor();
    await expect(card(page)).toHaveCount(0);
  });

  test('Skip closes it', async ({ page }) => {
    await open(page);
    await skipBtn(page).click();
    await expect(card(page)).toHaveCount(0);
    await expect(ring(page)).toHaveCount(0);
  });

  test('Escape closes it and focus goes back to "How it works"', async ({ page }) => {
    await open(page);
    await expect(card(page)).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(card(page)).toHaveCount(0);
    await expect(howItWorks(page)).toBeFocused();
  });

  test('it can be started again from step 1 after it was closed', async ({ page }) => {
    await open(page);
    await skipBtn(page).click();
    await expect(card(page)).toHaveCount(0);
    await howItWorks(page).click();
    await page.getByRole('button', { name: 'Start the guided tour' }).click();
    await expect(card(page)).toBeVisible();
    await expectStep(page, 'purpose');
  });
});

// ── Click-through ────────────────────────────────────────────────────────────

test.describe('Next and Back', () => {
  test('Next walks through all six steps and Done closes the tour', async ({ page }) => {
    await open(page);
    for (let i = 0; i < STEP_IDS.length; i++) {
      await expectStep(page, STEP_IDS[i]);
      await expect(card(page)).toContainText(`Step ${i + 1} of ${STEP_IDS.length}`);
      if (i < STEP_IDS.length - 1) await nextBtn(page).click();
    }
    // The last step says Done instead of Next.
    await expect(nextBtn(page)).toHaveCount(0);
    await doneBtn(page).click();
    await expect(card(page)).toHaveCount(0);
    await expect(howItWorks(page)).toBeFocused();
  });

  test('Back goes one step back and is disabled on step 1', async ({ page }) => {
    await open(page);
    await goToStep(page, 'learn');
    await backBtn(page).click();
    await expectStep(page, 'request');
    await backBtn(page).click();
    await backBtn(page).click();
    await expectStep(page, 'purpose');
    await expect(backBtn(page)).toBeDisabled();
  });

  test('every step has a heading, at most two short sentences and a visible outline', async ({ page }) => {
    await open(page);
    for (const id of STEP_IDS) {
      await expectStep(page, id);
      await expect(card(page).getByRole('heading', { level: 2 })).toBeVisible();
      const body = (await card(page).locator('#sc-tour-body').innerText()).trim();
      expect(sentenceCount(body), `${id}: ${body}`).toBeLessThanOrEqual(2);
      await expectRingAroundTarget(page);
      if (id !== 'ready') await nextBtn(page).click();
    }
  });

  test('the tour never asks the user to operate the app', async ({ page }) => {
    await open(page);
    const texts: string[] = [];
    for (const id of STEP_IDS) {
      await expectStep(page, id);
      texts.push((await card(page).innerText()).toLowerCase());
      if (id !== 'ready') await nextBtn(page).click();
    }
    for (const t of texts) {
      for (const banned of ['tap here', 'glowing', 'on purpose', 'hint', 'sandbox']) {
        expect(t).not.toContain(banned);
      }
    }
    // No pointer badge and no dimming panels exist at all.
    await expect(page.locator('.sc-tour-pointer, .sc-tour-dim')).toHaveCount(0);
  });

  test('the outline is thin and soft: no animation, no neon glow', async ({ page }) => {
    await open(page);
    await expect(ring(page)).toBeVisible();
    const s = await ring(page).evaluate((el) => {
      const c = getComputedStyle(el);
      return {
        anim: c.animationName,
        width: parseFloat(c.borderTopWidth),
        radius: c.borderTopLeftRadius,
        shadow: c.boxShadow,
      };
    });
    expect(s.anim).toBe('none');
    expect(s.width).toBeLessThanOrEqual(2);
    // Flat outline: square corners, no glow.
    expect(s.radius).toBe('0px');
    expect(s.shadow).toBe('none');
  });
});

// ── The page behind the card ─────────────────────────────────────────────────

test.describe('Page is inert while the tour is open', () => {
  test('inert is absent (not "false") when the tour is not open', async ({ page }) => {
    await load(page);
    await expect(card(page)).toHaveCount(0);
    expect(await page.evaluate(() => document.querySelectorAll('[inert]').length)).toBe(0);
    expect(await page.evaluate(() => document.querySelector('[inert]'))).toBeNull();
    // Opening and closing the tour must leave no inert attribute behind either.
    await howItWorks(page).click();
    await expect(page.locator('[inert]')).toHaveCount(0);
    await page.getByRole('button', { name: 'Start the guided tour' }).click();
    await expect(page.locator('[inert]')).toHaveCount(1);
    await skipBtn(page).click();
    await expect(page.locator('[inert]')).toHaveCount(0);
  });

  test('the page cannot be clicked or focused, and works again after closing', async ({ page }) => {
    await open(page);
    await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
    const inertRoot = page.locator('[inert]');
    await expect(inertRoot).toHaveCount(1);
    await expect(inertRoot.getByRole('button', { name: /How it works/ })).toHaveCount(1);
    // The card itself is outside the inert part.
    await expect(inertRoot.getByRole('dialog')).toHaveCount(0);

    // A forced click on a pack card changes nothing: nothing becomes selected.
    const pack = page.getByRole('button', { name: /Queen's Gambit/ }).first();
    await pack.click({ force: true });
    await expect(page.locator('button[aria-pressed="true"]')).toHaveCount(0);

    // Tab never leaves the card.
    for (let i = 0; i < 6; i++) {
      await page.keyboard.press('Tab');
      const inside = await page.evaluate(() => !!document.activeElement?.closest('.sc-tour-card'));
      expect(inside).toBe(true);
    }

    await skipBtn(page).click();
    await expect(page.locator('[inert]')).toHaveCount(0);
    await pack.click();
    await expect(page.locator('button[aria-pressed="true"]').first()).toBeVisible();
  });

  test('the request button is not reachable during the tour and nothing is sent', async ({ page }) => {
    const sent: string[] = [];
    await page.route('**/f/**', route => { sent.push(route.request().url()); return route.abort(); });
    await open(page);
    await goToStep(page, 'request');
    await expectRingAroundTarget(page);
    await expect(page.getByRole('button', { name: /Request this opening/ })).toHaveCount(0);
    await skipBtn(page).click();
    expect(sent).toEqual([]);
  });
});

// ── Phone and reduced motion ─────────────────────────────────────────────────

test.describe('Phone and accessibility', () => {
  test.use({ viewport: { width: 390, height: 844 } });

  test('phone: card fits the screen, buttons are at least 44px, outline follows each step', async ({ page }) => {
    await open(page);
    for (const id of STEP_IDS) {
      await expectStep(page, id);
      const box = (await card(page).boundingBox())!;
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(390);
      expect(box.y + box.height).toBeLessThanOrEqual(844);
      for (const btn of await card(page).getByRole('button').all()) {
        const b = (await btn.boundingBox())!;
        expect(b.height).toBeGreaterThanOrEqual(43.5);
        expect(b.width).toBeGreaterThanOrEqual(43.5);
      }
      await expectRingAroundTarget(page);
      if (id !== 'ready') await nextBtn(page).click();
    }
  });

  test('phone: the outline is on screen for the Learn and progress steps', async ({ page }) => {
    await open(page);
    await goToStep(page, 'learn');
    for (const id of ['learn', 'progress']) {
      await expectStep(page, id);
      const spot = (await card(page).getAttribute('data-tour-spot'))!;
      // The Learn cards render after data loads, so the outline may need a moment to settle.
      await expect.poll(() => ringOnScreen(page, spot), { message: `${id}: ring in viewport` }).toBe('ok');
      if (id === 'learn') await nextBtn(page).click();
    }
  });

  test('phone: the outline follows a target that layout pushes off-screen after the first scroll', async ({ page }) => {
    await open(page);
    await goToStep(page, 'learn');
    const spot = (await card(page).getAttribute('data-tour-spot'))!;
    await expect.poll(() => ringOnScreen(page, spot)).toBe('ok');
    // Late layout shift: a tall block appears above the target (as late-rendering cards would),
    // which moves the target far below the screen without the user scrolling.
    // Chrome's scroll anchoring would otherwise keep the target in view and hide the shift.
    await page.evaluate(() => {
      document.documentElement.style.overflowAnchor = 'none';
      document.body.style.overflowAnchor = 'none';
      const spacer = document.createElement('div');
      spacer.id = 'e2e-spacer';
      spacer.style.height = '3000px';
      document.body.prepend(spacer);
    });
    await expect.poll(() => ringOnScreen(page, spot), { message: 'ring caught up after the shift' }).toBe('ok');
  });

  test('landscape phone (844x390): part of the outline stays outside the card on every step', async ({ page }) => {
    await page.setViewportSize({ width: 844, height: 390 });
    await open(page);
    for (const id of STEP_IDS) {
      await expectStep(page, id);
      await expectRingAroundTarget(page);
      // The card and the outline must not fully overlap: some of the outline stays visible.
      await expect.poll(() => page.evaluate(() => {
        const c = document.querySelector('.sc-tour-card')!.getBoundingClientRect();
        const r = document.querySelector('.sc-tour-ring')!.getBoundingClientRect();
        const outside = Math.max(0, Math.min(r.bottom, innerHeight) - Math.max(r.top, 0)
          - Math.max(0, Math.min(r.bottom, c.bottom) - Math.max(r.top, c.top)));
        return outside > 0 ? 'ok' : 'ring hidden behind the card';
      }), { message: `${id}: outline visible beside the card` }).toBe('ok');
      if (id !== 'ready') await nextBtn(page).click();
    }
  });

  test('scrolling or a layout shift keeps the same card and keeps focus on Next', async ({ page }) => {
    await open(page);
    await goToStep(page, 'openings');
    await expect(nextBtn(page)).toBeFocused();
    // Mark the live DOM nodes: if the card is rebuilt, the marks are gone.
    await page.evaluate(() => {
      document.querySelector('.sc-tour-card')!.setAttribute('data-e2e-mark', '1');
      document.querySelector('.sc-tour-card button.sc-tour-primary')!.setAttribute('data-e2e-mark', '1');
      document.querySelector('.sc-tour-card [aria-live]')!.setAttribute('data-e2e-mark', '1');
    });
    // Scroll the (inert) page and shift the layout, then give the measure loop time to react.
    await page.evaluate(() => window.scrollBy(0, 40));
    await page.evaluate(() => {
      // Without this, Chrome's scroll anchoring hides the shift and the geometry never changes.
      document.documentElement.style.overflowAnchor = 'none';
      document.body.style.overflowAnchor = 'none';
      const spacer = document.createElement('div');
      spacer.style.height = '200px';
      document.body.prepend(spacer);
    });
    await page.waitForTimeout(400);
    await expect(page.locator('[data-e2e-mark]')).toHaveCount(3);
    await expect(nextBtn(page)).toBeFocused();
  });

  test('dialog semantics and a visible focus ring on Next', async ({ page }) => {
    await open(page);
    await expect(card(page)).toHaveAttribute('aria-modal', 'true');
    await expect(card(page)).toHaveAttribute('aria-labelledby', 'sc-tour-title');
    // One live region announces each step; no describedby, so the body is not read twice.
    await expect(card(page)).not.toHaveAttribute('aria-describedby', /.+/);
    await expect(card(page).locator('[aria-live="polite"]')).toHaveCount(1);
    await expect(card(page).locator('.sc-tour-count')).toHaveCSS('margin-bottom', '9.6px');
    await page.keyboard.press('Tab');
    const outline = await page.evaluate(() => getComputedStyle(document.activeElement!).outlineStyle);
    expect(outline).not.toBe('none');
  });
});

test.describe('Reduced motion', () => {
  test('the outline does not animate', async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await open(page);
    await expect(ring(page)).toBeVisible();
    const t = await ring(page).evaluate((el) => getComputedStyle(el).transition);
    expect(t).toBe('none');
  });
});

// ── Phone layouts: the card is a viewport-pinned sheet, text >= body size, 44px buttons ──
const PHONES = [
  { name: '375x800', width: 375, height: 800 },
  { name: '390x844', width: 390, height: 844 },
  { name: '360x740', width: 360, height: 740 },
  { name: 'landscape 844x390', width: 844, height: 390 },
];

for (const vp of PHONES) {
  test.describe(`Tour on a phone (${vp.name})`, () => {
    test.use({ viewport: { width: vp.width, height: vp.height }, hasTouch: true, isMobile: true });

    test('every step: card inside the viewport, buttons >= 44px, no sideways scroll, target top visible', async ({ page }) => {
      await load(page);
      await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
      // The panel itself must fit and have 44px targets on a phone.
      await howItWorks(page).click();
      const pb = (await page.getByTestId('howto-panel').boundingBox())!;
      expect(pb.x).toBeGreaterThanOrEqual(0);
      expect(pb.x + pb.width).toBeLessThanOrEqual(vp.width);
      await page.getByRole('button', { name: 'Start the guided tour' }).click();
      for (let i = 0; i < STEP_IDS.length; i++) {
        await expectStep(page, STEP_IDS[i]);
        // Let the measure loop scroll the target into view and the ring settle.
        await page.waitForTimeout(400);
        const m = await page.evaluate(() => {
          const r = (e: Element | null) => {
            if (!e) return null;
            const b = e.getBoundingClientRect();
            return { top: b.top, bottom: b.bottom, left: b.left, right: b.right, height: b.height };
          };
          const card = document.querySelector('.sc-tour-card')!;
          return {
            vw: window.innerWidth,
            vh: window.innerHeight,
            card: r(card),
            ring: r(document.querySelector('.sc-tour-ring')),
            buttons: Array.from(card.querySelectorAll('button')).map(b => r(b)!.height),
            bodyFont: parseFloat(getComputedStyle(card.querySelector('p')!).fontSize),
            cardScrolls: card.scrollHeight > card.clientHeight + 1,
            sw: document.documentElement.scrollWidth,
          };
        });
        const c = m.card!;
        expect(c.left, `step ${i} card left`).toBeGreaterThanOrEqual(0);
        expect(c.right, `step ${i} card right`).toBeLessThanOrEqual(m.vw);
        expect(c.top, `step ${i} card top`).toBeGreaterThanOrEqual(0);
        expect(c.bottom, `step ${i} card bottom`).toBeLessThanOrEqual(m.vh);
        expect(m.cardScrolls, `step ${i} card needs no inner scroll`).toBe(false);
        for (const h of m.buttons) expect(h).toBeGreaterThanOrEqual(44);
        expect(m.bodyFont).toBeGreaterThanOrEqual(14);
        expect(m.sw, 'no horizontal scroll').toBeLessThanOrEqual(m.vw);
        // The highlighted target is on screen and the card does not hide its top edge.
        const ringBox = m.ring!;
        expect(ringBox.bottom).toBeGreaterThan(0);
        expect(ringBox.top).toBeLessThan(m.vh);
        expect(ringBox.top < c.top || ringBox.top >= c.bottom, `step ${i} card hides the target's top`).toBe(true);
        if (i < STEP_IDS.length - 1) await nextBtn(page).click();
      }
      await doneBtn(page).click();
      await expect(card(page)).toHaveCount(0);
    });
  });
}
