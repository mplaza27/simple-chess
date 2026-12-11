import { Page, Locator, expect } from '@playwright/test';

export type Side = 'white' | 'black';

/** localStorage key of the guided tutorial's "seen" flag (TUTORIAL_STORAGE_KEY in tutorial_view.rs). */
export const TUTORIAL_KEY = 'simple-chess.tutorial.v1';

/**
 * Marks the guided tutorial as seen before the app starts, so its overlay does not block
 * other specs. Runs on every navigation of the page (the fixture in fixtures.ts calls it).
 */
export async function seedTutorialSeen(page: Page): Promise<void> {
  await page.addInitScript((key) => {
    try { window.localStorage.setItem(key, 'seen'); } catch { /* storage blocked */ }
  }, TUTORIAL_KEY);
}
export type BookMove = { from: string; to: string };

/** Square name ("d2") of a board cell, read from its aria-label ("d2: white pawn"). */
export async function squareOf(cell: Locator): Promise<string> {
  const label = await cell.getAttribute('aria-label');
  return label!.slice(0, 2);
}

/**
 * Reads the current book move through the 3-state hint button (Hint → Piece → Move),
 * then cycles it back to Off. Works for any randomly drawn variation, so tests do
 * not depend on which line was chosen. Must be called on the human's turn.
 */
export async function readBookMove(page: Page): Promise<BookMove> {
  await page.getByRole('button', { name: '💡 Hint' }).click();
  await page.getByRole('button', { name: '💡 Piece' }).click();
  await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();
  const { from, to } = await findHintedSquares(page);
  expect(from).not.toBeNull();
  expect(to).not.toBeNull();
  const book = { from: await squareOf(from!), to: await squareOf(to!) };
  await page.getByRole('button', { name: '💡 Move' }).click();
  await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
  return book;
}

/** A legal first-rank-pawn move that is never the book move (a-pawn, else h-pawn). */
export function nonBookMove(side: Side, book: BookMove): BookMove {
  const options: BookMove[] = side === 'white'
    ? [{ from: 'a2', to: 'a3' }, { from: 'h2', to: 'h3' }]
    : [{ from: 'a7', to: 'a6' }, { from: 'h7', to: 'h6' }];
  return options.find(m => m.from !== book.from || m.to !== book.to)!;
}

export async function playMove(page: Page, side: Side, m: BookMove) {
  await boardCell(page, m.from, side).click();
  await boardCell(page, m.to, side).click();
}

/**
 * Navigate to the app and wait for both phases of WASM+data loading:
 *  1. WASM initializes  → heading "♟ Simple Chess ♟" becomes visible
 *  2. 5 TSV fetches complete (Suspense resolves) → hidden data-loaded marker appears
 */
export async function gotoSetup(page: Page): Promise<void> {
  await page.goto('/');
  // Phase 1: WASM init
  await page.getByRole('heading', { name: '♟ Simple Chess ♟' }).waitFor({ state: 'visible' });
  // Phase 2: opening data loaded (Suspense resolved — hidden span with data-loaded="true")
  await page.locator('[data-loaded="true"]').waitFor({ state: 'attached' });
}

// ── Setup screen: opening packs ──────────────────────────────────────────────

/** Section headings of the setup hierarchy (from `Category::label()` in families.rs). */
export const SECTIONS = {
  white: 'Play as White',
  e4: 'Defend vs 1.e4 (Black)',
  d4: 'Defend vs 1.d4 (Black)',
  versatile: 'Versatile (Black, works vs 1.e4, 1.d4 and more)',
} as const;

export type PackInfo = {
  name: string;
  side: Side;
  section: string;
  featured: boolean;
  /** Text after "Answers " on a Black card; null for White packs. */
  answers: string | null;
  /** Text after "Covers: " on the card. */
  covers: string;
  /** The started opening's name always begins like this, whichever variation is drawn. */
  openingName: RegExp;
};

export const PACKS: PackInfo[] = [
  { name: "Queen's Gambit", side: 'white', section: SECTIONS.white, featured: true, answers: null,
    covers: "Queen's Gambit Declined · Queen's Gambit Accepted · Slav · Semi-Slav",
    openingName: /^(Queen's Gambit|Slav Defense|Semi-Slav Defense)/ },
  { name: 'Italian Game', side: 'white', section: SECTIONS.white, featured: false, answers: null,
    covers: 'Giuoco Piano · Evans Gambit · Two Knights', openingName: /^Italian Game/ },
  { name: 'Pirc Defense', side: 'black', section: SECTIONS.e4, featured: true, answers: '1.e4',
    covers: 'Austrian · Classical · 150 Attack', openingName: /^Pirc Defense/ },
  { name: 'Caro-Kann Defense', side: 'black', section: SECTIONS.e4, featured: false, answers: '1.e4',
    covers: 'Advance · Classical · Exchange · Panov', openingName: /^Caro-Kann Defense/ },
  { name: "King's Indian Defense", side: 'black', section: SECTIONS.d4, featured: true, answers: '1.d4',
    covers: 'Classical · Orthodox · Sämisch · Fianchetto · Four Pawns', openingName: /^King's Indian Defense/ },
  { name: 'Modern Defense', side: 'black', section: SECTIONS.versatile, featured: true,
    answers: '1.e4, 1.d4 and more',
    covers: 'Semi-Averbakh · Two Knights · Bishop Attack · Lizard', openingName: /^Modern Defense/ },
];

export const FEATURED_PACKS = PACKS.filter(p => p.featured);

/** The "Your priorities" row. */
export function prioritiesRegion(page: Page): Locator {
  return page.getByRole('region', { name: 'Your priorities', exact: true });
}

/** One collapsible hierarchy section, found by its heading text. */
export function sectionRegion(page: Page, label: string): Locator {
  return page.getByRole('region', { name: label, exact: true });
}

/** The toggle button inside a section heading. */
export function sectionToggle(page: Page, label: string): Locator {
  return sectionRegion(page, label).getByRole('heading').getByRole('button');
}

/** A pack card inside `scope` (the whole page, the priorities row or a section). */
export function packCard(scope: Page | Locator, name: string): Locator {
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return scope.getByRole('button', { name: new RegExp(`^(?:★\\s*)?${escaped}`) });
}

/**
 * Click a pack's card. By default featured packs are picked in "Your priorities"
 * and the rest in their section; pass `via` to force one.
 */
export async function selectPack(
  page: Page,
  pack: PackInfo,
  via: 'priorities' | 'section' = pack.featured ? 'priorities' : 'section',
): Promise<void> {
  const scope = via === 'priorities' ? prioritiesRegion(page) : sectionRegion(page, pack.section);
  await packCard(scope, pack.name).click();
}

/**
 * Wait for the game screen to be visible (← Setup button is the canary).
 */
export async function waitForGameScreen(page: Page): Promise<void> {
  await page.getByRole('button', { name: '← Setup' }).waitFor({ state: 'visible' });
}

/**
 * Returns a Playwright locator for a specific board square by algebraic notation.
 *
 * The board grid renders squares in row-major order based on perspective:
 *
 * **White perspective** (rank 8 at top, file a at left):
 *   a8 (cell 0) → h8 (cell 7) → a7 (cell 8) → … → h1 (cell 63)
 *   idx = (7 - rank_0indexed) * 8 + file_0indexed
 *
 * **Black perspective** (rank 1 at top, file h at left):
 *   h1 (cell 0) → a1 (cell 7) → h2 (cell 8) → … → a8 (cell 63)
 *   idx = rank_0indexed * 8 + (7 - file_0indexed)
 *
 * @param page  - Playwright Page object
 * @param sq    - Algebraic square notation, e.g. "e4", "d2", "g7"
 * @param color - Board perspective: 'white' (default) or 'black'
 */
export function boardCell(page: Page, sq: string, color: 'white' | 'black' = 'white'): Locator {
  const file = sq.charCodeAt(0) - 97; // 'a'=97; a→0 … h→7
  const rank = parseInt(sq[1]) - 1;   // '1'→0 … '8'→7
  const idx = color === 'white'
    ? (7 - rank) * 8 + file
    : rank * 8 + (7 - file);
  // The 8×8 grid has style "grid-template-columns:repeat(8,..." (distinct from
  // the file-label row which starts with "1.4rem repeat(8,...").
  return page
    .locator('div[style*="grid-template-columns:repeat(8,"]')
    .locator('> div')
    .nth(idx);
}

// Board square color constants (must match board.rs)
const HINT_FROM = '#7b61ff'; // dark violet — piece to move
const HINT_TO   = '#a599ff'; // light violet — destination square

/**
 * Scans the 64 board cells to find which squares have hint highlighting.
 * Returns the `from` and `to` locators (or null if not found).
 *
 * Useful for tests where the first Black move varies by variation
 * (e.g. g7→g6 for Modern, d7→d6 for Pirc, g8→f6 for King's Indian).
 */
export async function findHintedSquares(page: Page): Promise<{
  from: Locator | null;
  to: Locator | null;
}> {
  const grid = page.locator('div[style*="grid-template-columns:repeat(8,"]');
  const cells = grid.locator('> div');
  let from: Locator | null = null;
  let to: Locator | null = null;

  const count = await cells.count();
  for (let i = 0; i < count; i++) {
    const cell = cells.nth(i);
    const style = await cell.getAttribute('style') ?? '';
    if (style.includes(HINT_FROM)) {
      from = cell;
    } else if (style.includes(HINT_TO)) {
      to = cell;
    }
  }
  return { from, to };
}

/** The "All levels (N)" disclosure of a Learn card (collapsed by default). */
export function allLevelsToggle(page: Page, card: 'white' | 'black'): Locator {
  return page.locator(`[data-tour="learn-${card}"]`).getByTestId('all-levels-toggle');
}

/** Opens the "All levels" list on both Learn cards (idempotent) so `level-row` rows are visible. */
export async function expandLevels(page: Page, cards: Array<'white' | 'black'> = ['white', 'black']): Promise<void> {
  for (const card of cards) {
    const t = allLevelsToggle(page, card);
    if ((await t.getAttribute('aria-expanded')) !== 'true') await t.click();
    await expect(t).toHaveAttribute('aria-expanded', 'true');
  }
}
