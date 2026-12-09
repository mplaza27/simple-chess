import { test, expect, Locator, Page } from '@playwright/test';
import { gotoSetup, waitForGameScreen, boardCell, findHintedSquares } from './helpers';

// Board square color constants (must match board.rs)
const HINT_FROM      = '#7b61ff'; // dark violet — piece to move
const HINT_TO        = '#a599ff'; // light violet — destination square
const LAST_MOVE_FROM = '#d9be8c'; // warm gold — last move origin
const LAST_MOVE_TO   = '#e3caa1'; // warm gold — last move destination
const SELECTED       = '#f6f669'; // yellow — selected piece

/** Regex matching an inline `background:<colour>` style. */
const bg = (colour: string) => new RegExp(`background:${colour.replace('#', '\\#')}`);

// ── Helpers ───────────────────────────────────────────────────────────────────

/**
 * Start QG pack as White.
 *
 * The pack picks a RANDOM variation and not all of them begin 1.d4 (some D64 lines
 * begin 1.Nf3). Tests must therefore never hard-code the book move: read it with
 * `readBookMove()`.
 */
async function startQGAsWhite(page: Parameters<typeof gotoSetup>[0]) {
  await gotoSetup(page);
  await page.getByText("★ Queen's Gambit").click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}

/** Start Modern Defense pack as Black — color is inferred from pack. */
async function startMDAsBlack(page: Parameters<typeof gotoSetup>[0]) {
  await gotoSetup(page);
  await page.getByText('★ Modern Defense').click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}

/** Start Pirc Defense pack as Black. */
async function startPircAsBlack(page: Parameters<typeof gotoSetup>[0]) {
  await gotoSetup(page);
  await page.getByText('★ Pirc Defense').click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}

/** Start King's Indian Defense pack as Black. */
async function startKIDAsBlack(page: Parameters<typeof gotoSetup>[0]) {
  await gotoSetup(page);
  await page.getByText("★ King's Indian Defense").click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}

/** Start Italian Game pack as White — all variations begin 1.e4 e5 2.Nf3 Nc6 3.Bc4. */
async function startItalianAsWhite(page: Parameters<typeof gotoSetup>[0]) {
  await gotoSetup(page);
  await page.getByText('Italian Game', { exact: true }).click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}

/** Start Caro-Kann Defense pack as Black — all variations begin 1.e4 c6. */
async function startCKAsBlack(page: Parameters<typeof gotoSetup>[0]) {
  await gotoSetup(page);
  await page.getByText('Caro-Kann Defense', { exact: true }).click();
  await page.getByRole('button', { name: '▶ Start Opening' }).click();
  await waitForGameScreen(page);
}

type Side = 'white' | 'black';
type BookMove = { from: string; to: string };

/** Square name ("d2") of a board cell, read from its aria-label ("d2: white pawn"). */
async function squareOf(cell: Locator): Promise<string> {
  const label = await cell.getAttribute('aria-label');
  return label!.slice(0, 2);
}

/**
 * Reads the current book move through the 3-state hint button (Hint → Piece → Move),
 * then cycles it back to Off. Works for any randomly drawn variation, so tests do
 * not depend on which line was chosen. Must be called on the human's turn.
 */
async function readBookMove(page: Page): Promise<BookMove> {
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
function nonBookMove(side: Side, book: BookMove): BookMove {
  const options: BookMove[] = side === 'white'
    ? [{ from: 'a2', to: 'a3' }, { from: 'h2', to: 'h3' }]
    : [{ from: 'a7', to: 'a6' }, { from: 'h7', to: 'h6' }];
  return options.find(m => m.from !== book.from || m.to !== book.to)!;
}

async function playMove(page: Page, side: Side, m: BookMove) {
  await boardCell(page, m.from, side).click();
  await boardCell(page, m.to, side).click();
}

/** The end-state panel (book line complete / left the book): a polite live region. */
const endPanel = (page: Page) => page.getByRole('status', { name: 'Training result' });
const moveList = (page: Page) => page.getByRole('region', { name: 'Move list' });

/**
 * Plays book moves for the human until the end-state panel appears. The line length
 * and who plays last vary with the random variation, so loop on the UI state.
 */
async function playRestOfBookLine(page: Page, side: Side) {
  for (let i = 0; i < 40; i++) {
    // Either the panel is up, or it is the human's turn again.
    await expect(endPanel(page).or(page.getByText(/Your turn \(/)).first()).toBeVisible({ timeout: 8_000 });
    if (await endPanel(page).isVisible()) return;
    await playMove(page, side, await readBookMove(page));
  }
  throw new Error('book line did not end within 40 human moves');
}

/** All the assertions that hold for ANY end-state panel (line complete or left book). */
async function expectLearningStopped(page: Page, side: Side) {
  const panel = endPanel(page);
  // Announced to screen readers, and keyboard focus moves to the first button.
  await expect(panel).toHaveAttribute('aria-live', 'polite');
  await expect(panel.getByRole('button', { name: '↩ Undo', exact: true })).toBeFocused();
  await expect(panel.getByRole('button', { name: '↩ Undo', exact: true })).toBeVisible();
  await expect(panel.getByRole('button', { name: 'Try another variation', exact: true })).toBeVisible();
  await expect(panel.getByRole('button', { name: '← Setup', exact: true })).toBeVisible();

  // The control row gives up its copies (exactly one visible Undo / Setup, no New Game), hint is gone.
  await expect(page.getByRole('button', { name: '↩ Undo' })).toHaveCount(1);
  await expect(page.getByRole('button', { name: '← Setup' })).toHaveCount(1);
  await expect(page.getByRole('button', { name: 'New Game' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /💡/ })).toHaveCount(0);

  // No "free play" promise anywhere, and the position no longer changes: no computer reply.
  await expect(page.getByText(/free play/i)).toHaveCount(0);
  const before = await moveList(page).textContent();
  await page.waitForTimeout(1_200); // > the 500 ms computer-move delay
  expect(await moveList(page).textContent()).toBe(before);

  // The board is locked even if it is the human's turn: selecting an own pawn does nothing.
  const pawn = page
    .locator('div[style*="grid-template-columns:repeat(8,"]')
    .locator(`> div[aria-label$="${side} pawn"]`)
    .first();
  await pawn.click();
  await expect(pawn).not.toHaveAttribute('style', bg(SELECTED));
  expect(await moveList(page).textContent()).toBe(before);
}

// ── Board presence ────────────────────────────────────────────────────────────

test.describe('Board presence', () => {
  test('board grid has exactly 64 cells', async ({ page }) => {
    await startQGAsWhite(page);
    const boardGrid = page.locator('div[style*="grid-template-columns:repeat(8,"]');
    const cells = boardGrid.locator('> div');
    await expect(cells).toHaveCount(64);
  });

  test('rank labels 1–8 are visible', async ({ page }) => {
    await startQGAsWhite(page);
    for (let rank = 1; rank <= 8; rank++) {
      await expect(page.getByText(String(rank)).first()).toBeVisible();
    }
  });

  test('file labels a–h are visible', async ({ page }) => {
    await startQGAsWhite(page);
    for (const file of ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h']) {
      await expect(page.getByText(file).first()).toBeVisible();
    }
  });

  test('status shows "Your turn (White)" at start', async ({ page }) => {
    await startQGAsWhite(page);
    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
  });
});

// ── Control buttons ───────────────────────────────────────────────────────────

test.describe('Control buttons', () => {
  test('New Game, ↩ Undo, ← Setup, and Mode toggle are all present', async ({ page }) => {
    await startQGAsWhite(page);
    await expect(page.getByRole('button', { name: 'New Game' })).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).toBeVisible();
    await expect(page.getByRole('button', { name: '← Setup' })).toBeVisible();
    await expect(page.getByRole('button', { name: /🎯 Drill|📖 Practice/ })).toBeVisible();
  });

  test('↩ Undo is visually dimmed (opacity:0.4) at game start', async ({ page }) => {
    await startQGAsWhite(page);
    const undo = page.getByRole('button', { name: '↩ Undo' });
    await expect(undo).toHaveAttribute('style', /opacity:0\.4/);
  });

  test('hint button "💡 Hint" is present in opening mode (White\'s turn)', async ({ page }) => {
    await startQGAsWhite(page);
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
  });
});

// ── Training Mode Toggle ───────────────────────────────────────────────────────

test.describe('Training modes', () => {
  test('training mode defaults to Drill and toggles to Practice', async ({ page }) => {
    await startQGAsWhite(page);
    const modeBtn = page.getByRole('button', { name: /🎯 Drill|📖 Practice/ });
    await expect(modeBtn).toHaveText('🎯 Drill');

    await modeBtn.click();
    await expect(page.getByRole('button', { name: '📖 Practice' })).toBeVisible();

    await page.getByRole('button', { name: '📖 Practice' }).click();
    await expect(page.getByRole('button', { name: '🎯 Drill' })).toBeVisible();
  });

  test('in Drill mode, a non-book move is rejected and no end-state panel appears', async ({ page }) => {
    await startQGAsWhite(page);
    const bad = nonBookMove('white', await readBookMove(page));
    await playMove(page, 'white', bad);

    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    await expect(endPanel(page)).toHaveCount(0);
    await expect(page.getByText(/You left the book/)).toHaveCount(0);
    // The move was not played: the pawn is still on its start square
    await expect(boardCell(page, bad.from)).toHaveAttribute('aria-label', /white pawn/);
  });

  test('Drill: repeated wrong moves highlight the piece, then the move ("Try again" nudges)', async ({ page }) => {
    await startQGAsWhite(page);
    const book = await readBookMove(page);
    const bad = nonBookMove('white', book);

    await playMove(page, 'white', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    await playMove(page, 'white', bad);
    await expect(page.getByText('Try the highlighted piece')).toBeVisible();
    await expect(boardCell(page, book.from)).toHaveAttribute('style', bg(HINT_FROM));
    await playMove(page, 'white', bad);
    await expect(page.getByText('Play the highlighted move')).toBeVisible();
    await expect(boardCell(page, book.to)).toHaveAttribute('style', bg(HINT_TO));
  });

  test('in Practice mode, a non-book legal move is accepted and the end-state panel explains it', async ({ page }) => {
    await startQGAsWhite(page);
    const bad = nonBookMove('white', await readBookMove(page));
    await page.getByRole('button', { name: '🎯 Drill' }).click();
    await expect(page.getByRole('button', { name: '📖 Practice' })).toBeVisible();

    await playMove(page, 'white', bad);

    // The board accepted the move…
    await expect(boardCell(page, bad.to)).toHaveAttribute('aria-label', /white pawn/);
    // …the status names both moves, and the panel carries the book move
    const status = page.getByText(/You played \S+\. Book move was \S+\./);
    await expect(status).toBeVisible();
    const bookSan = (await status.textContent())!.match(/Book move was (\S+)\./)![1];
    await expect(endPanel(page).getByRole('heading', {
      name: `You left the book at move 1 (book was ${bookSan})`,
      exact: true,
    })).toBeVisible();
    await expectLearningStopped(page, 'white');
  });

  test('left-book panel survives toggling the mode; Undo clears it and restores the position', async ({ page }) => {
    await startQGAsWhite(page);
    const bad = nonBookMove('white', await readBookMove(page));
    await page.getByRole('button', { name: '🎯 Drill' }).click();
    await playMove(page, 'white', bad);
    await expect(endPanel(page).getByRole('heading', { name: /^You left the book at move 1 \(book was \S+\)$/ })).toBeVisible();

    await page.getByRole('button', { name: '📖 Practice' }).click();
    await expect(page.getByRole('button', { name: '🎯 Drill' })).toBeVisible();
    await expect(endPanel(page).getByRole('heading', { name: /^You left the book/ })).toBeVisible();

    // Undo (from the panel) restores the on-book position and clears the panel
    await endPanel(page).getByRole('button', { name: '↩ Undo', exact: true }).click();
    await expect(endPanel(page)).toHaveCount(0);
    await expect(page.getByText(/You left the book/)).toHaveCount(0);
    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
    await expect(boardCell(page, bad.from)).toHaveAttribute('aria-label', /white pawn/);
    // The control row has its own Undo / New Game / Setup / Hint again
    await expect(page.getByRole('button', { name: 'New Game' })).toBeVisible();
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
  });

  test('Black: leaving the book at Black\'s first move reports move 1 with Black\'s book move', async ({ page }) => {
    await startMDAsBlack(page);
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
    const bad = nonBookMove('black', await readBookMove(page));
    await page.getByRole('button', { name: '🎯 Drill' }).click();

    await playMove(page, 'black', bad);

    await expect(page.getByText(/You played \S+\. Book move was \S+\./)).toBeVisible();
    await expect(endPanel(page).getByRole('heading', { name: /^You left the book at move 1 \(book was \S+\)$/ })).toBeVisible();
    await expectLearningStopped(page, 'black');
  });

  test('Undo after Drill nudges recomputes the status (no stale "Try the highlighted piece")', async ({ page }) => {
    await startQGAsWhite(page);
    const book = await readBookMove(page);
    const bad = nonBookMove('white', book);
    await playMove(page, 'white', bad);
    await playMove(page, 'white', bad);
    await expect(page.getByText('Try the highlighted piece')).toBeVisible();

    // Play the book move; wait for the computer's reply (or the end of a very short line)
    await playMove(page, 'white', book);
    await expect(page.getByText('Try the highlighted piece')).toHaveCount(0);
    await expect(page.getByText(/Your turn \(White\)|Opening complete/).first()).toBeVisible({ timeout: 8_000 });

    await page.getByRole('button', { name: '↩ Undo' }).click();
    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
    await expect(page.getByText('Try the highlighted piece')).toHaveCount(0);
    // …and no piece is highlighted either, so the message and the board agree
    expect((await findHintedSquares(page)).from).toBeNull();
  });
});

// ── End of the book line (learn mode stops) ───────────────────────────────────

test.describe('End of book line', () => {
  // A whole line is up to ~20 plies; each computer reply takes 500 ms.
  test.setTimeout(90_000);

  test('White (QG): finishing the line shows "Book line complete"; nothing replies, board locked', async ({ page }) => {
    await startQGAsWhite(page);
    await playRestOfBookLine(page, 'white');

    await expect(endPanel(page).getByRole('heading', { name: 'Book line complete', exact: true })).toBeVisible();
    await expect(page.getByText(/move (\d+)\/\1/)).toBeVisible(); // counter reached N/N
    await expectLearningStopped(page, 'white');
  });

  test('Black (Modern): finishing the line shows "Book line complete"; nothing replies, board locked', async ({ page }) => {
    await startMDAsBlack(page);
    await playRestOfBookLine(page, 'black');

    await expect(endPanel(page).getByRole('heading', { name: 'Book line complete', exact: true })).toBeVisible();
    await expect(page.getByText(/move (\d+)\/\1/)).toBeVisible();
    await expectLearningStopped(page, 'black');
  });

  test('Undo from the panel returns to a playable position; the line can be finished again', async ({ page }) => {
    await startQGAsWhite(page);
    await playRestOfBookLine(page, 'white');

    await endPanel(page).getByRole('button', { name: '↩ Undo', exact: true }).click();
    await expect(endPanel(page)).toHaveCount(0);
    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();

    await playRestOfBookLine(page, 'white');
    await expect(endPanel(page).getByRole('heading', { name: 'Book line complete', exact: true })).toBeVisible();
  });

  test('"Try another variation" starts a fresh game', async ({ page }) => {
    await startQGAsWhite(page);
    await playRestOfBookLine(page, 'white');

    await endPanel(page).getByRole('button', { name: 'Try another variation', exact: true }).click();
    await expect(endPanel(page)).toHaveCount(0);
    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
    await expect(page.getByRole('button', { name: 'New Game' })).toBeVisible();
  });

  test('"← Setup" in the panel returns to the setup screen', async ({ page }) => {
    await startMDAsBlack(page);
    await playRestOfBookLine(page, 'black');

    await endPanel(page).getByRole('button', { name: '← Setup', exact: true }).click();
    await expect(page.getByText('★ Featured Opening Packs')).toBeVisible();
  });
});

// ── Opening name header ───────────────────────────────────────────────────────

test.describe('Opening name header', () => {
  test('opening name and move counter are shown above the board', async ({ page }) => {
    await startQGAsWhite(page);
    const name = page.getByText(/Queen's Gambit|Slav|Semi-Slav/).first();
    await expect(name).toBeVisible();
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();

    const nameBox = await name.boundingBox();
    const boardBox = await boardCell(page, 'a8').boundingBox();
    expect(nameBox).not.toBeNull();
    expect(boardBox).not.toBeNull();
    expect(nameBox!.y).toBeLessThan(boardBox!.y);
  });
});

// ── Accessibility ─────────────────────────────────────────────────────────────

test.describe('Accessibility', () => {
  test('buttons keep their visible text as accessible name', async ({ page }) => {
    await startQGAsWhite(page);
    for (const name of ['New Game', '↩ Undo', '← Setup', '🎯 Drill', '💡 Hint']) {
      await expect(page.getByRole('button', { name, exact: true })).toBeVisible();
    }
  });

  test('squares can be selected and moved with Enter and Space', async ({ page }) => {
    await startQGAsWhite(page);
    const book = await readBookMove(page);
    await boardCell(page, book.from).focus();
    await page.keyboard.press('Enter');
    await boardCell(page, book.to).focus();
    await page.keyboard.press('Space');

    await expect(boardCell(page, book.to)).toHaveAttribute('aria-label', /white (pawn|knight)/);
    await expect(boardCell(page, book.to)).toHaveAttribute('style', bg(LAST_MOVE_TO));
  });
});

// ── Hint cycle ────────────────────────────────────────────────────────────────

test.describe('Hint cycle', () => {
  test('hint button cycles Off → Piece → Move → Off', async ({ page }) => {
    await startQGAsWhite(page);

    const hintBtn = page.getByRole('button', { name: /💡/ });
    await expect(hintBtn).toHaveText('💡 Hint');

    await hintBtn.click();
    await expect(page.getByRole('button', { name: '💡 Piece' })).toBeVisible();

    await page.getByRole('button', { name: '💡 Piece' }).click();
    await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();

    await page.getByRole('button', { name: '💡 Move' }).click();
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
  });
});

// ── Hint highlights — White side (QG pack) ──────────────────────────────────

test.describe('Hint highlights — White (QG)', () => {
  test.beforeEach(async ({ page }) => {
    await startQGAsWhite(page);
  });

  // The drawn variation may start 1.d4 or 1.Nf3, so the hinted squares are read
  // from the UI (readBookMove) and then compared with what the hint highlights.

  test('💡 Piece: only the from-square turns violet, the to-square stays normal', async ({ page }) => {
    const book = await readBookMove(page);
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await expect(page.getByRole('button', { name: '💡 Piece' })).toBeVisible();

    await expect(boardCell(page, book.from, 'white')).toHaveAttribute('style', bg(HINT_FROM));
    await expect(boardCell(page, book.to, 'white')).not.toHaveAttribute('style', bg(HINT_TO));
  });

  test('💡 Move: both from-square and to-square are violet', async ({ page }) => {
    const book = await readBookMove(page);
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await page.getByRole('button', { name: '💡 Piece' }).click();
    await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();

    await expect(boardCell(page, book.from, 'white')).toHaveAttribute('style', bg(HINT_FROM));
    await expect(boardCell(page, book.to, 'white')).toHaveAttribute('style', bg(HINT_TO));
  });

  test('hint resets after playing the correct book move', async ({ page }) => {
    const book = await readBookMove(page);
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await expect(boardCell(page, book.from, 'white')).toHaveAttribute('style', bg(HINT_FROM));

    await playMove(page, 'white', book);

    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
    await expect(boardCell(page, book.from, 'white')).not.toHaveAttribute('style', bg(HINT_FROM));
  });
});

// ── Last-move highlight & Move list in SAN ────────────────────────────────────

test.describe('Last-move highlight & Move list', () => {
  test('playing the book move highlights its squares and adds SAN to the move list', async ({ page }) => {
    await startQGAsWhite(page);
    await expect(moveList(page)).toContainText('Move history appears here');

    const book = await readBookMove(page);
    await playMove(page, 'white', book);

    // Last move highlight on the from- and to-square
    await expect(boardCell(page, book.from, 'white')).toHaveAttribute('style', bg(LAST_MOVE_FROM));
    await expect(boardCell(page, book.to, 'white')).toHaveAttribute('style', bg(LAST_MOVE_TO));

    // Move list starts with "1." followed by a SAN move (e.g. d4 or Nf3, depending on the line)
    await expect(moveList(page)).toContainText(/1\.\s*[a-hNBRQKO]/);
  });
});

// ── Material and Captured pieces ──────────────────────────────────────────────

test.describe('Material and Captured pieces display', () => {
  test('displays player labels for human and computer', async ({ page }) => {
    await startQGAsWhite(page);
    await expect(page.getByText(/👤 White \(You\)/)).toBeVisible();
    await expect(page.getByText(/🤖 Black \(Computer\)/)).toBeVisible();
  });
});

// ── Hint highlights — Black side (Modern Defense pack) ──────────────────────
//
// Modern Defense as Black: computer (White) plays first, then hint shows Black's
// book move (g7→g6), discovered dynamically via findHintedSquares().

test.describe('Hint highlights — Black (Modern Defense)', () => {
  test.beforeEach(async ({ page }) => {
    await startMDAsBlack(page);
    // Wait for computer (White) to play its first move
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
  });

  test('💡 Piece: from-square turns violet on Black\'s board', async ({ page }) => {
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await expect(page.getByRole('button', { name: '💡 Piece' })).toBeVisible();

    const { from } = await findHintedSquares(page);
    expect(from).not.toBeNull();
    await expect(from!).toHaveAttribute('style', new RegExp(`background:${HINT_FROM.replace('#', '\\#')}`));
  });

  test('💡 Move: both from and to squares are violet on Black\'s board', async ({ page }) => {
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await page.getByRole('button', { name: '💡 Piece' }).click();
    await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();

    const { from, to } = await findHintedSquares(page);
    expect(from).not.toBeNull();
    expect(to).not.toBeNull();
    await expect(from!).toHaveAttribute('style', new RegExp(`background:${HINT_FROM.replace('#', '\\#')}`));
    await expect(to!).toHaveAttribute('style', new RegExp(`background:${HINT_TO.replace('#', '\\#')}`));
  });

  test('hint resets after playing the correct move', async ({ page }) => {
    // Activate full hint to discover the correct move
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await page.getByRole('button', { name: '💡 Piece' }).click();
    await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();

    const { from, to } = await findHintedSquares(page);
    expect(from).not.toBeNull();
    expect(to).not.toBeNull();

    // Play the hinted move
    await from!.click();
    await to!.click();

    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
  });
});

// ── Board orientation — Black ─────────────────────────────────────────────────

test.describe('Board orientation (Black)', () => {
  test('board is flipped: h1 is the first cell, a8 the last, rank 1 on top', async ({ page }) => {
    await startMDAsBlack(page);
    const cells = page.locator('div[style*="grid-template-columns:repeat(8,"]').locator('> div');
    await expect(cells.nth(0)).toHaveAttribute('aria-label', /^h1/);
    await expect(cells.nth(63)).toHaveAttribute('aria-label', /^a8/);

    // Visually: Black's king (e8) is nearer the bottom than White's king (e1)
    const e1 = await boardCell(page, 'e1', 'black').boundingBox();
    const e8 = await boardCell(page, 'e8', 'black').boundingBox();
    expect(e1!.y).toBeLessThan(e8!.y);
    // …and a-file is on the right
    const a1 = await boardCell(page, 'a1', 'black').boundingBox();
    const h1 = await boardCell(page, 'h1', 'black').boundingBox();
    expect(a1!.x).toBeGreaterThan(h1!.x);
  });

  // The rank labels are the column of 8 cells whose style has grid-template-rows but no
  // grid-template-columns; the file labels are the row whose columns start with "1.4rem repeat(8,".
  const rankLabels = (page: Page) =>
    page.locator('div[style*="grid-template-rows:repeat(8,"]:not([style*="grid-template-columns"])').locator('> div');
  const fileLabels = (page: Page) =>
    page.locator('div[style*="grid-template-columns:1.4rem repeat(8,"]').locator('> div').filter({ hasText: /^[a-h]$/ });

  test('flipped board labels run 1→8 top-to-bottom and h→a left-to-right', async ({ page }) => {
    await startMDAsBlack(page);
    await expect(rankLabels(page)).toHaveText(['1', '2', '3', '4', '5', '6', '7', '8']);
    await expect(fileLabels(page)).toHaveText(['h', 'g', 'f', 'e', 'd', 'c', 'b', 'a']);
  });

  test('White board labels run 8→1 top-to-bottom and a→h left-to-right', async ({ page }) => {
    await startQGAsWhite(page);
    await expect(rankLabels(page)).toHaveText(['8', '7', '6', '5', '4', '3', '2', '1']);
    await expect(fileLabels(page)).toHaveText(['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h']);
  });
});

// ── Auto-play as Black ────────────────────────────────────────────────────────

test.describe('Auto-play as Black (Modern Defense)', () => {
  // Do not assert the transient "Computer thinking (White)" text: it only exists for the
  // 500 ms before the first computer move. Assert the end state instead.
  test('computer (White) plays first when human is Black', async ({ page }) => {
    await startMDAsBlack(page);
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });

  test('computer move completes within 8s and shows "Your turn (Black)"', async ({ page }) => {
    await startMDAsBlack(page);
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });
});

test.describe('Auto-play as Black (Pirc & King\'s Indian)', () => {
  test('Pirc: computer (White) plays first, then Black turn appears with ...d6 book move hinted', async ({ page }) => {
    await startPircAsBlack(page);
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();

    // Check hint highlights Black's first book move (...d6: d7 -> d6)
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await page.getByRole('button', { name: '💡 Piece' }).click();
    await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();
    await expect(boardCell(page, 'd7', 'black')).toHaveAttribute('style', new RegExp(`background:${HINT_FROM.replace('#', '\\#')}`));
    await expect(boardCell(page, 'd6', 'black')).toHaveAttribute('style', new RegExp(`background:${HINT_TO.replace('#', '\\#')}`));
  });

  test('King\'s Indian: computer (White) plays first, then Black turn appears with ...Nf6 book move hinted', async ({ page }) => {
    await startKIDAsBlack(page);
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();

    // Check hint highlights Black's first book move (...Nf6: g8 -> f6)
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await page.getByRole('button', { name: '💡 Piece' }).click();
    await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();
    await expect(boardCell(page, 'g8', 'black')).toHaveAttribute('style', new RegExp(`background:${HINT_FROM.replace('#', '\\#')}`));
    await expect(boardCell(page, 'f6', 'black')).toHaveAttribute('style', new RegExp(`background:${HINT_TO.replace('#', '\\#')}`));
  });
});

// ── New Game ──────────────────────────────────────────────────────────────────

test.describe('New Game', () => {
  test('New Game resets status and move counter to 0/N', async ({ page }) => {
    await startQGAsWhite(page);

    await page.getByRole('button', { name: 'New Game' }).click();

    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).toHaveAttribute('style', /opacity:0\.4/);
  });
});
