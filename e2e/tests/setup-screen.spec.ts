import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import {
  gotoSetup, waitForGameScreen, boardCell, squareOf,
  SECTIONS, PACKS, FEATURED_PACKS, PackInfo,
  prioritiesRegion, sectionRegion, sectionToggle, packCard, selectPack,
} from './helpers';

const START = (page: Page) => page.getByRole('button', { name: '▶ Start Opening' });
const SEARCH = (page: Page) => page.getByPlaceholder('Search openings…');
const SEARCH_RESULTS = (page: Page) => page.getByRole('group', { name: 'Search results' });

const FEATURED_NAMES = FEATURED_PACKS.map(p => p.name);

// ── Initial state ────────────────────────────────────────────────────────────

test.describe('Initial state', () => {
  test('all key elements are visible on load', async ({ page }) => {
    await gotoSetup(page);

    await expect(page.getByRole('heading', { name: '♟ Simple Chess ♟' })).toBeVisible();
    await expect(page.getByText('Opening Trainer')).toBeVisible();
    await expect(page.getByRole('heading', { level: 2, name: 'Free practice' })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Your priorities' })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Browse by what you face' })).toBeVisible();
    await expect(START(page)).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Request an Opening' })).toBeVisible();
    await expect(SEARCH(page)).toBeVisible();
  });

  test('nothing is selected: Start is disabled and a prompt is shown', async ({ page }) => {
    await gotoSetup(page);
    await expect(START(page)).toBeDisabled();
    await expect(page.getByText('Choose an opening pack above to begin.')).toBeVisible();
    await expect(page.locator('button[aria-pressed="false"]')).toHaveCount(4 + PACKS.length);
    await expect(page.locator('button[aria-pressed="true"]')).toHaveCount(0);
  });
});

// ── Your priorities row ──────────────────────────────────────────────────────

test.describe('Your priorities', () => {
  test('holds exactly the four featured packs, each starred', async ({ page }) => {
    await gotoSetup(page);
    const row = prioritiesRegion(page);
    await expect(row.getByRole('button')).toHaveCount(4);
    for (const name of FEATURED_NAMES) {
      await expect(packCard(row, name)).toBeVisible();
      await expect(row.getByText(`★ ${name}`, { exact: true })).toBeVisible();
    }
    // Italian Game and Caro-Kann were removed as packs: no card anywhere, only requestable.
    for (const gone of ['Italian Game', 'Caro-Kann Defense']) {
      await expect(page.locator('button[aria-pressed]', { hasText: gone })).toHaveCount(0);
    }
  });

  test('featured cards come first on the page, above the hierarchy', async ({ page }) => {
    await gotoSetup(page);
    const row = await prioritiesRegion(page).boundingBox();
    const browse = await page.getByRole('heading', { name: 'Browse by what you face' }).boundingBox();
    expect(row!.y + row!.height).toBeLessThanOrEqual(browse!.y);
  });

  test('featured (priority) cards are visually larger than its own section card', async ({ page }) => {
    await gotoSetup(page);
    const featuredTitle = await prioritiesRegion(page).getByText('★ Pirc Defense', { exact: true }).evaluate(
      el => parseFloat(getComputedStyle(el).fontSize));
    const listedTitle = await sectionRegion(page, SECTIONS.e4).getByText('Pirc Defense', { exact: true }).evaluate(
      el => parseFloat(getComputedStyle(el).fontSize));
    expect(featuredTitle).toBeGreaterThan(listedTitle);
  });
});

// ── Hierarchy sections ───────────────────────────────────────────────────────

test.describe('Hierarchy sections', () => {
  test('four sections with the owner\'s headings are visible, in order', async ({ page }) => {
    await gotoSetup(page);
    const labels = Object.values(SECTIONS);
    let lastY = -1;
    for (const label of labels) {
      const section = sectionRegion(page, label);
      await expect(section).toBeVisible();
      await expect(section.getByRole('heading')).toContainText(label);
      const box = await section.boundingBox();
      expect(box!.y).toBeGreaterThan(lastY);
      lastY = box!.y;
    }
  });

  test('headings show pack counts', async ({ page }) => {
    await gotoSetup(page);
    const expected: Record<string, string> = {
      [SECTIONS.white]: '1 pack',
      [SECTIONS.e4]: '1 pack',
      [SECTIONS.d4]: '1 pack',
      [SECTIONS.versatile]: '1 pack',
    };
    for (const [label, count] of Object.entries(expected)) {
      await expect(sectionRegion(page, label).getByRole('heading')).toContainText(count);
    }
  });

  test('each section lists exactly its own packs', async ({ page }) => {
    await gotoSetup(page);
    for (const label of Object.values(SECTIONS)) {
      const own = PACKS.filter(p => p.section === label);
      const section = sectionRegion(page, label);
      // One toggle button plus one card per pack.
      await expect(section.getByRole('button')).toHaveCount(1 + own.length);
      for (const pack of own) {
        await expect(packCard(section, pack.name)).toBeVisible();
      }
    }
  });

  test('every section contains a featured pack, so all start expanded', async ({ page }) => {
    await gotoSetup(page);
    for (const label of Object.values(SECTIONS)) {
      await expect(sectionToggle(page, label)).toHaveAttribute('aria-expanded', 'true');
    }
  });

  test('section header toggles its cards and exposes aria-expanded', async ({ page }) => {
    await gotoSetup(page);
    const label = SECTIONS.e4;
    const toggle = sectionToggle(page, label);
    const card = packCard(sectionRegion(page, label), 'Pirc Defense');

    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await expect(card).toBeHidden();
    // Other sections are unaffected.
    await expect(packCard(sectionRegion(page, SECTIONS.d4), "King's Indian Defense")).toBeVisible();

    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-expanded', 'true');
    await expect(card).toBeVisible();
  });

  test('section toggle works from the keyboard and controls its body', async ({ page }) => {
    await gotoSetup(page);
    const toggle = sectionToggle(page, SECTIONS.versatile);
    await toggle.focus();
    await page.keyboard.press('Enter');
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await page.keyboard.press('Space');
    await expect(toggle).toHaveAttribute('aria-expanded', 'true');

    const bodyId = await toggle.getAttribute('aria-controls');
    expect(bodyId).toBeTruthy();
    await expect(page.locator(`[id="${bodyId}"]`)).toBeVisible();
  });
});

// ── Card content ─────────────────────────────────────────────────────────────

test.describe('Pack cards', () => {
  for (const pack of PACKS) {
    test(`${pack.name}: name, blurb, colour, answers and covers`, async ({ page }) => {
      await gotoSetup(page);
      const card = packCard(sectionRegion(page, pack.section), pack.name);
      await expect(card).toBeVisible();
      await expect(card).toContainText(pack.side === 'white' ? 'Play as ♔ White' : 'Play as ♚ Black');
      await expect(card).toContainText(`Covers: ${pack.covers}`);
      if (pack.answers) {
        await expect(card).toContainText(`Answers ${pack.answers}`);
      } else {
        await expect(card).not.toContainText('Answers');
      }
      // A one-line blurb sits between the name and the colour line.
      const text = (await card.innerText()).split('\n').map(s => s.trim()).filter(Boolean);
      expect(text.length).toBeGreaterThanOrEqual(4);
    });
  }

  test('colour line counts: one White pack and three Black packs per view', async ({ page }) => {
    await gotoSetup(page);
    const browse = page.getByRole('region', { name: 'Browse by what you face' });
    await expect(browse.getByText('Play as ♔ White')).toHaveCount(1);
    await expect(browse.getByText('Play as ♚ Black')).toHaveCount(3);
    await expect(prioritiesRegion(page).getByText('Play as ♔ White')).toHaveCount(1);
    await expect(prioritiesRegion(page).getByText('Play as ♚ Black')).toHaveCount(3);
  });

  test('listed featured packs are tagged Featured; the others are not', async ({ page }) => {
    await gotoSetup(page);
    for (const pack of PACKS) {
      const card = packCard(sectionRegion(page, pack.section), pack.name);
      if (pack.featured) {
        await expect(card.getByText('Featured', { exact: true })).toBeVisible();
      } else {
        await expect(card.getByText('Featured', { exact: true })).toHaveCount(0);
      }
    }
  });
});

// ── Selection ────────────────────────────────────────────────────────────────

test.describe('Selecting a pack', () => {
  test('exposes aria-pressed and a visible "Selected" marker, mirrored across views', async ({ page }) => {
    await gotoSetup(page);
    const row = prioritiesRegion(page);
    const inRow = packCard(row, 'Pirc Defense');
    const inSection = packCard(sectionRegion(page, SECTIONS.e4), 'Pirc Defense');
    const sibling = packCard(sectionRegion(page, SECTIONS.d4), "King's Indian Defense");

    await inRow.click();

    await expect(inRow).toHaveAttribute('aria-pressed', 'true');
    await expect(inSection).toHaveAttribute('aria-pressed', 'true');
    await expect(sibling).toHaveAttribute('aria-pressed', 'false');
    // Not colour-only: a text marker appears on the selected cards only.
    await expect(inRow.getByText('✓ Selected')).toBeVisible();
    await expect(inSection.getByText('✓ Selected')).toBeVisible();
    await expect(sibling.getByText('✓ Selected')).toBeHidden();
  });

  test('selecting another pack moves the selection', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS.find(p => p.name === 'Pirc Defense')!);
    await selectPack(page, PACKS.find(p => p.name === "King's Indian Defense")!);
    await expect(packCard(prioritiesRegion(page), 'Pirc Defense')).toHaveAttribute('aria-pressed', 'false');
    await expect(packCard(prioritiesRegion(page), "King's Indian Defense")).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('[aria-pressed="true"]')).toHaveCount(2); // row + section copy
  });

  for (const pack of PACKS) {
    test(`${pack.name}: enables Start and summarises the choice`, async ({ page }) => {
      await gotoSetup(page);
      await selectPack(page, pack, 'section');
      await expect(START(page)).toBeEnabled();
      await expect(page.getByText(`Selected: ${pack.name} · you play ${pack.side === 'white' ? 'White' : 'Black'}`))
        .toBeVisible();
      await expect(page.getByText(new RegExp(`${pack.name.replace(/[.'-]/g, '.')} Pack`))).toBeVisible();
    });
  }
});

// ── Starting a game from every section ───────────────────────────────────────

test.describe('Start from a hierarchy section', () => {
  for (const pack of PACKS) {
    test(`${pack.section} › ${pack.name} starts as ${pack.side}`, async ({ page }) => {
      await gotoSetup(page);
      await selectPack(page, pack, 'section');
      await START(page).click();
      await waitForGameScreen(page);
      await expectGameFor(page, pack);
    });
  }
});

test.describe('Start from Your priorities', () => {
  for (const pack of FEATURED_PACKS) {
    test(`${pack.name} starts as ${pack.side}`, async ({ page }) => {
      await gotoSetup(page);
      await selectPack(page, pack, 'priorities');
      await START(page).click();
      await waitForGameScreen(page);
      await expectGameFor(page, pack);
    });
  }
});

/** Right colour and right opening family, whichever variation was drawn. */
async function expectGameFor(page: Page, pack: PackInfo): Promise<void> {
  const side = pack.side === 'white' ? 'White' : 'Black';
  // Black waits for the computer's first move (500 ms + optional Explorer lookup).
  await expect(page.getByText(new RegExp(`Your turn \\(${side}\\)`))).toBeVisible({ timeout: 8_000 });
  await expect(page.getByText(pack.openingName).first()).toBeVisible();
  // Board orientation: the first rendered cell is a8 for White, h1 for Black.
  const first = pack.side === 'white' ? 'a8' : 'h1';
  expect(await squareOf(boardCell(page, first, pack.side))).toBe(first);
}

// ── Rating slider ────────────────────────────────────────────────────────────

test.describe('Rating slider', () => {
  test('default rating displays as 1600', async ({ page }) => {
    await gotoSetup(page);
    // The rating value is shown as a bold span beside the label
    await expect(page.getByText('1600')).toBeVisible();
  });

  test('slider is labelled and has correct min and max attributes', async ({ page }) => {
    await gotoSetup(page);
    const slider = page.getByLabel('Opponent Rating');
    await expect(slider).toHaveAttribute('min', '800');
    await expect(slider).toHaveAttribute('max', '2500');
  });

  test('changing slider updates displayed rating', async ({ page }) => {
    await gotoSetup(page);
    const slider = page.locator('input[type="range"]');
    await slider.fill('2000');
    await expect(page.getByText('2000')).toBeVisible();
  });

  test('slider accepts extreme values 800 and 2500', async ({ page }) => {
    await gotoSetup(page);
    const slider = page.locator('input[type="range"]');
    await slider.fill('800');
    await expect(page.getByText('800').first()).toBeVisible();
    await slider.fill('2500');
    await expect(page.getByText('2500').first()).toBeVisible();
  });
});

// ── Curated search ────────────────────────────────────────────────────────────

test.describe('Curated search', () => {
  test('search list is hidden when input is empty', async ({ page }) => {
    await gotoSetup(page);
    await expect(SEARCH_RESULTS(page)).toHaveCount(0);
    await expect(page.getByText('Not yet available')).not.toBeVisible();
    await expect(page.getByText('📩 Request something else')).not.toBeVisible();
  });

  test('typing shows curated list filtered by query', async ({ page }) => {
    await gotoSetup(page);
    await SEARCH(page).fill('sic');
    const results = SEARCH_RESULTS(page);
    await expect(results.getByRole('button', { name: /Sicilian Defense/ })).toBeVisible();
    await expect(results.getByText('Not yet available')).toBeVisible();
    await expect(results.getByText('📩 Request something else')).toBeVisible();
    await expect(results.getByRole('button', { name: /Queen's Gambit/ })).toHaveCount(0);
  });

  const categoryCases: [string, string, string][] = [
    ['queen', "Queen's Gambit", SECTIONS.white],
    ['pirc', 'Pirc Defense', SECTIONS.e4],
    ["king's", "King's Indian Defense", SECTIONS.d4],
    ['modern', 'Modern Defense', SECTIONS.versatile],
  ];
  for (const [query, name, category] of categoryCases) {
    test(`searching "${query}" shows ${name} with its category and Available`, async ({ page }) => {
      await gotoSetup(page);
      await SEARCH(page).fill(query);
      const row = SEARCH_RESULTS(page).getByRole('button', { name: new RegExp(name) });
      await expect(row).toHaveCount(1);
      await expect(row).toContainText(category);
      await expect(row).toContainText('Available');
    });
  }

  for (const [query, name] of [['italian', 'Italian Game'], ['caro', 'Caro-Kann Defense']]) {
    test(`removed pack "${name}" is only requestable: "Not yet available", no Start`, async ({ page }) => {
      await gotoSetup(page);
      await SEARCH(page).fill(query);
      const row = SEARCH_RESULTS(page).getByRole('button', { name: new RegExp(name) });
      await expect(row).toHaveCount(1);
      await expect(row).toContainText('Not yet available');
      await row.click();
      await expect(page.getByText(`${name} is not yet available.`)).toBeVisible();
    });
  }

  test('selecting an available result selects the pack card and clears the search', async ({ page }) => {
    await gotoSetup(page);
    await SEARCH(page).fill('queen');
    await SEARCH_RESULTS(page).getByRole('button', { name: /Queen's Gambit/ }).click();

    await expect(START(page)).toBeEnabled();
    await expect(packCard(prioritiesRegion(page), "Queen's Gambit")).toHaveAttribute('aria-pressed', 'true');
    await expect(page.getByText(/Queen's Gambit Pack/)).toBeVisible();
    await expect(SEARCH(page)).toHaveValue('');
    await expect(SEARCH_RESULTS(page)).toHaveCount(0);
  });

  test('no match shows an empty-state message and the request-something-else row', async ({ page }) => {
    await gotoSetup(page);
    await SEARCH(page).fill('zzzz');
    await expect(page.getByText('No curated opening matches “zzzz”.')).toBeVisible();
    await expect(page.getByText('📩 Request something else')).toBeVisible();
  });

  test('selecting unavailable opening shows request panel', async ({ page }) => {
    await gotoSetup(page);
    await SEARCH(page).fill('sic');
    await page.getByText('Sicilian Defense').click();
    // Request panel should appear
    await expect(page.getByText('Sicilian Defense is not yet available.')).toBeVisible();
    // Either the submit button (endpoint configured) or "closed" message (no endpoint)
    const hasButton = await page.getByRole('button', { name: '📩 Request this opening' }).isVisible().catch(() => false);
    if (hasButton) {
      await expect(page.getByText(/request\(s\) remaining this week/)).toBeVisible();
    } else {
      await expect(page.getByText(/temporarily closed/)).toBeVisible();
    }
    // Start Opening should still be disabled (Request, not Group)
    await expect(START(page)).toBeDisabled();
  });

  test('searching after selecting a pack clears the selection', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS[0]);
    await expect(START(page)).toBeEnabled();
    // Typing in search clears selection
    await SEARCH(page).fill('ruy');
    await expect(START(page)).toBeDisabled();
    await expect(page.locator('[aria-pressed="true"]')).toHaveCount(0);
  });

  test('📩 Request something else opens free-text panel', async ({ page }) => {
    await gotoSetup(page);
    await SEARCH(page).fill('x');
    await page.getByText('📩 Request something else').click();
    // Free-text panel should appear
    await expect(page.getByText("Describe the opening you'd like added:")).toBeVisible();
    await expect(page.getByPlaceholder(/Scandinavian Defense/)).toBeVisible();
    // Either the remaining count (endpoint configured) or "closed" message (no endpoint)
    const hasRemaining = await page.getByText(/request\(s\) remaining this week/).isVisible().catch(() => false);
    if (!hasRemaining) {
      await expect(page.getByText(/temporarily closed/)).toBeVisible();
    }
  });
});

// ── Error and empty states ───────────────────────────────────────────────────

test.describe('Opening data load failure', () => {
  test('shows an alert, never the loaded marker, and Start explains itself', async ({ page }) => {
    await page.route('**/lines/lines.tsv', route => route.abort());
    await page.goto('/');
    await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor({ state: 'visible' });

    await expect(page.getByRole('alert').filter({ hasText: "Couldn't load the opening data" })).toBeVisible();
    await expect(page.locator('[data-loaded="true"]')).toHaveCount(0);

    // The hierarchy is static data and still works; starting reports the problem.
    await selectPack(page, PACKS[0]);
    await expect(START(page)).toBeEnabled();
    await START(page).click();
    await expect(page.getByRole('alert').filter({ hasText: 'No lines could be loaded for this pack' })).toBeVisible();
    await expect(page.getByRole('button', { name: '← Setup' })).toHaveCount(0);

    // Choosing something else clears the message.
    await selectPack(page, PACKS[2]);
    await expect(page.getByRole('alert').filter({ hasText: 'No lines could be loaded' })).toHaveCount(0);
  });

  test('a successful load shows no data alert', async ({ page }) => {
    await gotoSetup(page);
    await expect(page.getByRole('alert')).toHaveCount(0);
  });
});

// ── Accessibility ────────────────────────────────────────────────────────────

test.describe('Accessibility', () => {
  test('every pack card is a button exposing aria-pressed (4 featured + 6 listed)', async ({ page }) => {
    await gotoSetup(page);
    await expect(page.locator('button[aria-pressed]')).toHaveCount(4 + PACKS.length);
  });

  test('section headings are real headings wrapping a button with aria-expanded', async ({ page }) => {
    await gotoSetup(page);
    await expect(page.locator('h4 > button[aria-expanded]')).toHaveCount(4);
    await expect(page.getByRole('heading', { level: 2 })).toHaveCount(3); // repertoire trainer, free practice, request
  });

  test('keyboard: Tab reaches a card, focus ring is visible, Enter selects it', async ({ page }) => {
    await gotoSetup(page);
    const card = packCard(prioritiesRegion(page), 'Pirc Defense');
    for (let i = 0; i < 20 && !(await card.evaluate(el => el === document.activeElement)); i++) {
      await page.keyboard.press('Tab');
    }
    await expect(card).toBeFocused();
    await expect(card).toHaveCSS('outline-style', 'solid');
    await expect(card).toHaveCSS('outline-width', '3px');

    await page.keyboard.press('Enter');
    await expect(card).toHaveAttribute('aria-pressed', 'true');
    await expect(START(page)).toBeEnabled();
  });

  test('keyboard: Tab reaches a section header with a visible focus ring', async ({ page }) => {
    await gotoSetup(page);
    const toggle = sectionToggle(page, SECTIONS.white);
    for (let i = 0; i < 30 && !(await toggle.evaluate(el => el === document.activeElement)); i++) {
      await page.keyboard.press('Tab');
    }
    await expect(toggle).toBeFocused();
    await expect(toggle).toHaveCSS('outline-width', '3px');
  });

  test('search result rows are buttons', async ({ page }) => {
    await gotoSetup(page);
    await SEARCH(page).fill('pirc');
    await expect(SEARCH_RESULTS(page).getByRole('button')).toHaveCount(2); // Pirc + request something else
  });
});

// ── Responsive layout ────────────────────────────────────────────────────────

async function expectTapTargets(page: Page) {
  const targets = [
    ...await page.locator('button[aria-pressed]').all(),
    ...await page.locator('h4 > button').all(),
    START(page),
    SEARCH(page),
  ];
  for (const target of targets) {
    const box = await target.boundingBox();
    expect(box, 'tap target is rendered').not.toBeNull();
    expect(box!.height).toBeGreaterThanOrEqual(44);
  }
}

test.describe('Phone layout (375px)', () => {
  test.use({ viewport: { width: 375, height: 800 } });

  test('cards stack in one column and nothing overflows horizontally', async ({ page }) => {
    await gotoSetup(page);
    const row = prioritiesRegion(page);
    const boxes = [];
    for (const name of FEATURED_NAMES) boxes.push((await packCard(row, name).boundingBox())!);
    boxes.sort((p, q) => p.y - q.y); // DOM order is families() order, not the test table's
    for (let i = 1; i < boxes.length; i++) {
      expect(boxes[i].x).toBeCloseTo(boxes[0].x, 0);
      expect(boxes[i].y).toBeGreaterThan(boxes[i - 1].y + boxes[i - 1].height - 1);
    }
    for (const b of boxes) expect(b.x + b.width).toBeLessThanOrEqual(375);

    const section = sectionRegion(page, SECTIONS.white);
    const a = (await packCard(section, "Queen's Gambit").boundingBox())!;
    expect(a.x + a.width).toBeLessThanOrEqual(375);

    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(overflow).toBeLessThanOrEqual(0);
  });

  test('tap targets are at least 44px tall', async ({ page }) => {
    await gotoSetup(page);
    await expectTapTargets(page);
  });

  test('a pack can be selected and started on a phone', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS.find(p => p.name === "King's Indian Defense")!);
    await START(page).click();
    await waitForGameScreen(page);
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
  });

  test('Start and the selection summary are on screen right after tapping a card, no scrolling', async ({ page }) => {
    await gotoSetup(page);
    const qg = PACKS.find(p => p.name === "Queen's Gambit")!;
    const card = packCard(prioritiesRegion(page), qg.name);
    // The Learn trainer sits above "Free practice", so bring the card on screen first; tapping it
    // must then not scroll the page.
    await card.scrollIntoViewIfNeeded();
    await expect(card).toBeInViewport({ ratio: 1 });
    const scrollBefore = await page.evaluate(() => window.scrollY);

    await card.click();

    expect(await page.evaluate(() => window.scrollY)).toBe(scrollBefore);
    await expect(START(page)).toBeEnabled();
    await expect(START(page)).toBeInViewport({ ratio: 1 });
    const summary = page.getByText("Selected: Queen's Gambit · you play White");
    await expect(summary).toBeInViewport({ ratio: 1 });

    // Pinned to the bottom edge of the viewport, with room for a home indicator.
    const box = (await START(page).boundingBox())!;
    expect(box.y + box.height).toBeLessThanOrEqual(800);
    expect(box.y + box.height).toBeGreaterThan(800 - 40);
    await expect(page.locator('.sc-action')).toHaveCSS('position', 'sticky');
  });

  test('the sticky bar does not cover the last card or the controls below it', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS[0]);
    await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
    const bar = (await page.locator('.sc-action').boundingBox())!;
    const lastToggle = (await sectionToggle(page, SECTIONS.versatile).boundingBox())!;
    const lastCard = (await packCard(sectionRegion(page, SECTIONS.versatile), 'Modern Defense').boundingBox())!;
    expect(lastCard.y + lastCard.height).toBeLessThanOrEqual(bar.y);
    expect(lastToggle.y + lastToggle.height).toBeLessThanOrEqual(bar.y);
    await expect(SEARCH(page)).toBeInViewport({ ratio: 1 });
    await expect(START(page)).toBeInViewport({ ratio: 1 });
  });

  test('the sticky bar is full-bleed, so cards do not scroll past its sides', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS[0]);
    const bar = (await page.locator('.sc-action').boundingBox())!;
    expect(bar.x).toBeCloseTo(0, 0);
    expect(bar.width).toBeCloseTo(375, 0);
  });

  test('a Tab-focused control is never hidden behind the sticky bar (normal state)', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS[0]);
    await expectTabFocusClearOfBar(page);
  });

  test('a Tab-focused control is never hidden behind the sticky bar (error state)', async ({ page }) => {
    await page.route('**/lines/lines.tsv', route => route.abort());
    await page.goto('/');
    await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor({ state: 'visible' });
    await selectPack(page, PACKS[0]);
    await START(page).click();
    await expect(page.getByRole('alert').filter({ hasText: 'No lines could be loaded for this pack' })).toBeVisible();
    await expectTabFocusClearOfBar(page);
  });
});

test.describe('Small phone layout (320x568)', () => {
  test.use({ viewport: { width: 320, height: 568 } });

  test('a Tab-focused control is never hidden behind the sticky bar (normal state)', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS.find(p => p.name === "King's Indian Defense")!);
    await expectTabFocusClearOfBar(page);
  });

  test('a Tab-focused control is never hidden behind the sticky bar (error state)', async ({ page }) => {
    await page.route('**/lines/lines.tsv', route => route.abort());
    await page.goto('/');
    await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor({ state: 'visible' });
    await selectPack(page, PACKS.find(p => p.name === "King's Indian Defense")!);
    await START(page).click();
    await expect(page.getByRole('alert').filter({ hasText: 'No lines could be loaded for this pack' })).toBeVisible();
    await expectTabFocusClearOfBar(page);
  });
});

/**
 * Presses Tab through the whole page and checks every focused control sits fully
 * inside the viewport and does not overlap the `.sc-action` bar (the bar's own
 * controls are skipped).
 */
async function expectTabFocusClearOfBar(page: Page) {
  let visited = 0;
  for (let i = 0; i < 80; i++) {
    await page.keyboard.press('Tab');
    const result = await page.evaluate(() => {
      const el = document.activeElement as HTMLElement | null;
      const bar = document.querySelector('.sc-action');
      if (!el || el === document.body || !bar) return null;
      if (bar.contains(el)) return { inBar: true };
      const r = el.getBoundingClientRect();
      const b = bar.getBoundingClientRect();
      return {
        inBar: false,
        label: (el.textContent || el.getAttribute('aria-label') || el.tagName).slice(0, 40),
        inViewport: r.top >= 0 && r.bottom <= window.innerHeight,
        clearOfBar: r.bottom <= b.top + 0.5 || r.top >= b.bottom - 0.5,
      };
    });
    if (!result || result.inBar) continue;
    visited++;
    expect(result.inViewport, `"${result.label}" is inside the viewport`).toBe(true);
    expect(result.clearOfBar, `"${result.label}" is not covered by the bar`).toBe(true);
  }
  expect(visited, 'the loop reached many controls').toBeGreaterThan(30);
}

test.describe('Landscape phone layout (844x390)', () => {
  test.use({ viewport: { width: 844, height: 390 }, hasTouch: true });

  test('Start is on screen right after tapping a card, in a sticky bar', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS[0]);
    await expect(page.locator('.sc-action')).toHaveCSS('position', 'sticky');
    await expect(START(page)).toBeEnabled();
    await expect(START(page)).toBeInViewport({ ratio: 1 });
  });

  test('a Tab-focused control is never hidden behind the sticky bar', async ({ page }) => {
    await gotoSetup(page);
    await selectPack(page, PACKS[0]);
    await expectTabFocusClearOfBar(page);
  });
});

test.describe('Desktop layout', () => {
  test('Start stays in the page flow, not in a sticky bar', async ({ page }) => {
    await gotoSetup(page);
    await expect(page.locator('.sc-action')).toHaveCSS('position', 'static');
  });

  test('short desktop window (fine pointer) keeps Start in page flow, not sticky', async ({ page }) => {
    await page.setViewportSize({ width: 1400, height: 480 });
    await gotoSetup(page);
    await selectPack(page, PACKS[0]);
    await expect(page.locator('.sc-action')).toHaveCSS('position', 'static');
  });

  test('the four featured cards share one row', async ({ page }) => {
    await gotoSetup(page);
    const row = prioritiesRegion(page);
    const ys = [];
    for (const name of FEATURED_NAMES) ys.push((await packCard(row, name).boundingBox())!.y);
    for (const y of ys) expect(y).toBeCloseTo(ys[0], 0);
  });

  test('tap targets are at least 44px tall', async ({ page }) => {
    await gotoSetup(page);
    await expectTapTargets(page);
  });
});
