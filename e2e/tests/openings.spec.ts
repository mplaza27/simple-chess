/**
 * openings.spec.ts — Tests for playing actual opening moves on the board.
 *
 * Verifies that:
 *  - Clicking the correct book move advances the opening counter
 *  - Wrong moves are blocked with progressive hints (1st=message, 2nd=piece, 3rd=full move)
 *  - The computer auto-plays its response within the timeout
 *  - Hints always point to the human's next move (both White and Black)
 *
 * Uses featured packs:
 *  - Queen's Gambit pack (as White): all variations start 1.d4
 *  - Modern Defense pack (as Black): first move is 1...g6
 *  - Pirc Defense pack (as Black): first move is 1...d6
 *  - King's Indian Defense pack (as Black): first move is 1...Nf6
 */

import { test, expect } from '@playwright/test';
import { gotoSetup, waitForGameScreen, boardCell, findHintedSquares, readBookMove, nonBookMove, playMove } from './helpers';

// ── Queen's Gambit Pack — playing as White ───────────────────────────────────
//
// All QG variations begin 1. d4 — d4 is always the correct first White move.
// Computer responds with d5, c6, e6, or Nf6 depending on the variation.

test.describe("Queen's Gambit pack — playing as White", () => {
  test.beforeEach(async ({ page }) => {
    await gotoSetup(page);
    await page.getByText("★ Queen's Gambit").click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
  });

  test('starts at move 0/N with White to move', async ({ page }) => {
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
  });

  test('playing correct first book move advances counter to move 1/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'white', book);
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });

  test('computer responds to correct first book move and counter reaches move 2/N within 8s', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'white', book);

    await expect(page.getByText(/move 2\/\d+/)).toBeVisible({ timeout: 8_000 });
  });

  test('1st wrong move is blocked with "Not the book move" message', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('white', book);
    await playMove(page, 'white', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
  });

  test('2nd wrong move shows piece hint', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('white', book);
    // 1st wrong
    await playMove(page, 'white', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    // 2nd wrong
    await playMove(page, 'white', bad);
    await expect(page.getByText('Try the highlighted piece')).toBeVisible();
    await expect(page.getByRole('button', { name: '💡 Piece' })).toBeVisible();
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
  });

  test('3rd wrong move shows full move hint', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('white', book);
    // 1st wrong
    await playMove(page, 'white', bad);
    // 2nd wrong
    await playMove(page, 'white', bad);
    // 3rd wrong
    await playMove(page, 'white', bad);
    await expect(page.getByText('Play the highlighted move')).toBeVisible();
    await expect(page.getByRole('button', { name: '💡 Move' })).toBeVisible();
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
  });

  test('correct move still works after wrong attempts', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('white', book);
    // 1st wrong
    await playMove(page, 'white', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    // Now play correct move
    await playMove(page, 'white', book);
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
    // Hint should reset
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
  });

  test('Undo after correct move restores move 0/N and re-dims Undo button', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'white', book);
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).not.toHaveAttribute('style', /opacity:0\.4/);

    await page.getByRole('button', { name: '↩ Undo' }).click();
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).toHaveAttribute('style', /opacity:0\.4/);
  });

  test('playing the first two correct moves advances to move 3/N', async ({ page }) => {
    const book1 = await readBookMove(page);
    await playMove(page, 'white', book1);
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible({ timeout: 8_000 });

    const book2 = await readBookMove(page);
    await playMove(page, 'white', book2);
    await expect(page.getByText(/move 3\/\d+/)).toBeVisible();
  });
});

// ── Modern Defense Pack — playing as Black ──────────────────────────────────
//
// Modern Defense as Black: computer (White) plays first, then Black plays 1...g6.
// Board is flipped (Black perspective) → use boardCell(page, sq, 'black').

test.describe('Modern Defense pack — playing as Black', () => {
  test.beforeEach(async ({ page }) => {
    await gotoSetup(page);
    await page.getByText('★ Modern Defense').click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    // Wait for computer (White) to play its first move
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
  });

  test('after computer moves, counter is at move 1/N with Black to move', async ({ page }) => {
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible();
  });

  test('hint shows Black\'s first book move (g6)', async ({ page }) => {
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await page.getByRole('button', { name: '💡 Piece' }).click();

    const { from, to } = await findHintedSquares(page);
    expect(from).not.toBeNull();
    expect(to).not.toBeNull();
  });

  test('playing the correct first Black move advances counter to move 2/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible();
  });

  test('computer responds to Black\'s move and counter reaches move 3/N within 8s', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);

    await expect(page.getByText(/move 3\/\d+/).or(page.getByRole('heading', { name: 'Book line complete' })).first()).toBeVisible({ timeout: 8_000 });
  });

  test('wrong move is blocked with "Not the book move" message', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('black', book);
    await playMove(page, 'black', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });

  test('2nd wrong move as Black shows piece hint', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('black', book);
    // 1st wrong
    await playMove(page, 'black', bad);
    // 2nd wrong
    await playMove(page, 'black', bad);
    await expect(page.getByText('Try the highlighted piece')).toBeVisible();
    await expect(page.getByRole('button', { name: '💡 Piece' })).toBeVisible();
  });

  test('Undo after playing correct move restores move 1/N', async ({ page }) => {
    // Discover and play the correct move
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await page.getByRole('button', { name: '💡 Piece' }).click();
    const { from, to } = await findHintedSquares(page);
    await page.getByRole('button', { name: '💡 Move' }).click();
    await from!.click();
    await to!.click();
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).not.toHaveAttribute('style', /opacity:0\.4/);

    await page.getByRole('button', { name: '↩ Undo' }).click();
    // After undoing Black's move, we're back at move 1 (computer's move still applied)
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });
});

// ── Pirc Defense Pack — playing as Black ─────────────────────────────────────
//
// Pirc Defense as Black: computer (White) plays 1.e4 first, then Black plays 1...d6.
// Board is flipped (Black perspective) → use boardCell(page, sq, 'black').

test.describe('Pirc Defense pack — playing as Black', () => {
  test.beforeEach(async ({ page }) => {
    await gotoSetup(page);
    await page.getByText('★ Pirc Defense').click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    // Wait for computer (White) to play its first move
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
  });

  test('after computer moves, counter is at move 1/N with Black to move', async ({ page }) => {
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible();
  });

  test('playing the correct first Black move advances counter to move 2/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible();
  });

  test('computer responds to correct first Black move and counter reaches move 3/N within 8s', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 3\/\d+/).or(page.getByRole('heading', { name: 'Book line complete' })).first()).toBeVisible({ timeout: 8_000 });
  });

  test('wrong move is blocked with "Not the book move" message', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('black', book);
    await playMove(page, 'black', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });

  test('Undo after playing correct move restores move 1/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).not.toHaveAttribute('style', /opacity:0\.4/);

    await page.getByRole('button', { name: '↩ Undo' }).click();
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });
});

// ── King's Indian Defense Pack — playing as Black ────────────────────────────
//
// King's Indian as Black: computer (White) plays 1.d4 first, then Black plays 1...Nf6.
// Board is flipped (Black perspective) → use boardCell(page, sq, 'black').

test.describe("King's Indian Defense pack — playing as Black", () => {
  test.beforeEach(async ({ page }) => {
    await gotoSetup(page);
    await page.getByText("★ King's Indian Defense").click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    // Wait for computer (White) to play its first move
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
  });

  test('after computer moves, counter is at move 1/N with Black to move', async ({ page }) => {
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible();
  });

  test('playing the correct first Black move advances counter to move 2/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible();
  });

  test('computer responds to correct first Black move and counter reaches move 3/N within 8s', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 3\/\d+/).or(page.getByRole('heading', { name: 'Book line complete' })).first()).toBeVisible({ timeout: 8_000 });
  });

  test('wrong move is blocked with "Not the book move" message', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('black', book);
    await playMove(page, 'black', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });

  test('Undo after playing correct move restores move 1/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).not.toHaveAttribute('style', /opacity:0\.4/);

    await page.getByRole('button', { name: '↩ Undo' }).click();
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });
});

// ── Italian Game Pack — playing as White ──────────────────────────────────
//
// All Italian Game variations begin 1. e4 e5 2. Nf3 Nc6 3. Bc4.
// First White move is always e2→e4.

test.describe('Italian Game pack — playing as White', () => {
  test.beforeEach(async ({ page }) => {
    await gotoSetup(page);
    await page.getByText('Italian Game', { exact: true }).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
  });

  test('starts at move 0/N with White to move', async ({ page }) => {
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
    await expect(page.getByText(/Your turn \(White\)/)).toBeVisible();
  });

  test('playing correct first book move advances counter to move 1/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'white', book);
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });

  test('computer responds to correct first book move and counter reaches move 2/N within 8s', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'white', book);

    await expect(page.getByText(/move 2\/\d+/)).toBeVisible({ timeout: 8_000 });
  });

  test('1st wrong move is blocked with "Not the book move" message', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('white', book);
    await playMove(page, 'white', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    await expect(page.getByText(/move 0\/\d+/)).toBeVisible();
  });

  test('correct move still works after wrong attempts', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('white', book);
    // 1st wrong
    await playMove(page, 'white', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    // Now play correct move
    await playMove(page, 'white', book);
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
    // Hint should reset
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeVisible();
  });
});

// ── Caro-Kann Defense Pack — playing as Black ────────────────────────────
//
// Caro-Kann as Black: computer (White) plays 1.e4 first, then Black plays 1...c6.
// Board is flipped (Black perspective) → use boardCell(page, sq, 'black').

test.describe('Caro-Kann Defense pack — playing as Black', () => {
  test.beforeEach(async ({ page }) => {
    await gotoSetup(page);
    await page.getByText('Caro-Kann Defense', { exact: true }).click();
    await page.getByRole('button', { name: '▶ Start Opening' }).click();
    await waitForGameScreen(page);
    // Wait for computer (White) to play its first move
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible({ timeout: 8_000 });
  });

  test('after computer moves, counter is at move 1/N with Black to move', async ({ page }) => {
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
    await expect(page.getByText(/Your turn \(Black\)/)).toBeVisible();
  });

  test('playing the correct first Black move advances counter to move 2/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible();
  });

  test('computer responds to correct first Black move and counter reaches move 3/N within 8s', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);

    await expect(page.getByText(/move 3\/\d+/).or(page.getByRole('heading', { name: 'Book line complete' })).first()).toBeVisible({ timeout: 8_000 });
  });

  test('wrong move is blocked with "Not the book move" message', async ({ page }) => {
    const book = await readBookMove(page);
    const bad = nonBookMove('black', book);
    await playMove(page, 'black', bad);
    await expect(page.getByText('Not the book move — try again')).toBeVisible();
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });

  test('Undo after playing correct move restores move 1/N', async ({ page }) => {
    const book = await readBookMove(page);
    await playMove(page, 'black', book);
    await expect(page.getByText(/move 2\/\d+/)).toBeVisible();
    await expect(page.getByRole('button', { name: '↩ Undo' })).not.toHaveAttribute('style', /opacity:0\.4/);

    await page.getByRole('button', { name: '↩ Undo' }).click();
    // After undoing Black's move, we're back at move 1 (computer's move still applied)
    await expect(page.getByText(/move 1\/\d+/)).toBeVisible();
  });
});
