import { test, expect } from './fixtures';
import type { Page } from '@playwright/test';
import { gotoSetup, boardCell, expandLevels, allLevelsToggle } from './helpers';

/** The green "✓ Correct!" feedback banner (role=status; wrong moves and hints use role=alert). */
function correctBanner(page: Page) {
  return page.getByRole('status').filter({ hasText: 'Correct!' });
}

test.describe('Repertoire Trainer (Learn Mode)', () => {
  test('Learn home cards are visible with progress bars and level labels', async ({ page }) => {
    await gotoSetup(page);

    // Repertoire Trainer section
    const trainerRegion = page.getByRole('region', { name: 'Repertoire Trainer' });
    await expect(trainerRegion).toBeVisible();

    // White Card
    await expect(trainerRegion.getByText("Play White: Queen's Gambit")).toBeVisible();
    await expect(trainerRegion.getByRole('progressbar', { name: "Queen's Gambit overall progress" })).toBeVisible();
    await expect(trainerRegion.getByText(/Level 1 of 6/).first()).toBeVisible();
    await expect(trainerRegion.getByRole('button', { name: '▶ Continue Drill' }).first()).toBeVisible();
    await expect(trainerRegion.getByRole('button', { name: '📖 Study Lines' }).first()).toBeVisible();

    // Black Card
    await expect(trainerRegion.getByText('Play Black: Modern Defense')).toBeVisible();
    await expect(trainerRegion.getByRole('progressbar', { name: 'Modern Defense overall progress' })).toBeVisible();
    await expect(trainerRegion.getByRole('button', { name: '▶ Continue Drill' }).nth(1)).toBeVisible();
    await expect(trainerRegion.getByRole('button', { name: '📖 Study Lines' }).nth(1)).toBeVisible();
  });

  test('Drill mode (White QG): wrong move auto-shows hint and rejects move; right move gives thought explanation', async ({ page }) => {
    await gotoSetup(page);
    const trainerRegion = page.getByRole('region', { name: 'Repertoire Trainer' });

    // Click Continue Drill on White Queen's Gambit card
    await trainerRegion.getByRole('button', { name: '▶ Continue Drill' }).first().click();

    // Verify Drill Screen loaded
    await expect(page.getByText("White: Queen's Gambit")).toBeVisible();
    await expect(page.getByRole('progressbar', { name: 'Level progress' })).toBeVisible();

    // Play wrong move: a2 -> a3
    await boardCell(page, 'a2', 'white').click();
    await boardCell(page, 'a3', 'white').click();

    // Wrong move rejected: alert message appears with automatic hint and explanation
    const alert = page.getByRole('alert');
    await expect(alert).toBeVisible();
    await expect(alert).toContainText('Not the repertoire move');
    await expect(alert).toContainText('d4');

    // Play correct repertoire move: d2 -> d4
    await boardCell(page, 'd2', 'white').click();
    await boardCell(page, 'd4', 'white').click();

    // Success feedback appears with because explanation
    const ok = correctBanner(page);
    await expect(ok).toContainText('Correct!');
    await expect(ok).toContainText('centre');

    // Black auto-replies with 1...d5 within 5s
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
  });

  test('Drill mode (Black Modern): board flipped, White plays first, hint works', async ({ page }) => {
    await gotoSetup(page);
    const trainerRegion = page.getByRole('region', { name: 'Repertoire Trainer' });

    // Click Continue Drill on Black Modern Defense card
    await trainerRegion.getByRole('button', { name: '▶ Continue Drill' }).nth(1).click();

    // Verify Drill Screen loaded
    await expect(page.getByText('Black: Modern Defense')).toBeVisible();

    // White plays e4 automatically
    await expect(page.getByText(/White plays e4/)).toBeVisible({ timeout: 5000 });

    // Click Hint button
    await page.getByRole('button', { name: '💡 Hint' }).click();
    const alert = page.getByRole('alert');
    await expect(alert).toBeVisible();
    await expect(alert).toContainText('g6');

    // Play correct move: g7 -> g6 (Black board perspective)
    await boardCell(page, 'g7', 'black').click();
    await boardCell(page, 'g6', 'black').click();

    await expect(correctBanner(page)).toContainText('Correct!');
  });

  test('Level unlock gating via seeded progress in localStorage', async ({ page }) => {
    // Seed progress with all Level 1 White nodes mastered
    const seed = JSON.stringify({
      nodes: {
        'w:d4': { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false },
        'w:d4_d5_c4': { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false },
        'w:d4_d5_c4_e6_Nc3': { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false },
        'w:d4_d5_c4_e6_Nc3_Nf6_cxd5': { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false },
        'w:d4_d5_c4_e6_Nc3_Nf6_cxd5_exd5_Bg5': { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false },
      },
      active_level_white: 1,
      active_level_black: 0,
    });

    await page.addInitScript((val) => {
      localStorage.setItem('simple-chess.progress.v1', val);
    }, seed);

    await gotoSetup(page);

    const trainerRegion = page.getByRole('region', { name: 'Repertoire Trainer' });
    // Level 2 is unlocked and displayed
    await expect(trainerRegion.getByText(/Level 2 of 6/)).toBeVisible();

    // Overall progress bar is > 0%
    const progressbar = trainerRegion.getByRole('progressbar', { name: "Queen's Gambit overall progress" });
    const now = await progressbar.getAttribute('aria-valuenow');
    expect(parseInt(now || '0')).toBeGreaterThan(0);
  });

  test('Right move raises the percent and the progress survives a reload', async ({ page }) => {
    // 1.d4 needs one more correct answer (streak 2 of 3); seed only if nothing is stored yet,
    // so the init script does not overwrite the saved progress on reload.
    const seed = JSON.stringify({
      nodes: {
        'w:d4': { streak: 2, total_attempts: 2, correct_attempts: 2, hint_count: 0, last_missed: false },
        // One mastered move of a later level: the Queen's Gambit has ~150 moves now, so a single
        // move is 0% (floor). With two mastered moves the overall percent shows 1%. The Level 1 bar stays 0.
        'w:d4_Nf6_c4': { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false },
      },
    });
    await page.addInitScript((val) => {
      if (localStorage.getItem('simple-chess.progress.v1') === null) {
        localStorage.setItem('simple-chess.progress.v1', val);
      }
    }, seed);

    await gotoSetup(page);
    const trainerRegion = page.getByRole('region', { name: 'Repertoire Trainer' });
    const overall = trainerRegion.getByRole('progressbar', { name: "Queen's Gambit overall progress" });
    await expect(overall).toHaveAttribute('aria-valuenow', '0');

    await trainerRegion.getByRole('button', { name: '▶ Continue Drill' }).first().click();
    const levelBar = page.getByRole('progressbar', { name: 'Level progress' });
    await expect(levelBar).toHaveAttribute('aria-valuenow', '0');

    // Play 1.d4 (the only first move): third correct answer in a row masters the node
    await boardCell(page, 'd2', 'white').click();
    await boardCell(page, 'd4', 'white').click();
    await expect(correctBanner(page)).toContainText('Correct!');
    await expect(levelBar).not.toHaveAttribute('aria-valuenow', '0');

    // Back on the setup screen the overall percent has risen, and it persists across a reload
    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await expect(overall).not.toHaveAttribute('aria-valuenow', '0');
    const before = await overall.getAttribute('aria-valuenow');

    await page.reload();
    await gotoSetup(page);
    await expect(
      page
        .getByRole('region', { name: 'Repertoire Trainer' })
        .getByRole('progressbar', { name: "Queen's Gambit overall progress" }),
    ).toHaveAttribute('aria-valuenow', before!);
  });

  test('Study mode ("Walk me through it") steps through both sides with thoughts', async ({ page }) => {
    await gotoSetup(page);
    const trainerRegion = page.getByRole('region', { name: 'Repertoire Trainer' });

    // Open Study mode for Queen's Gambit
    await trainerRegion.getByRole('button', { name: '📖 Study Lines' }).first().click();

    await expect(page.getByText("Study: Queen's Gambit")).toBeVisible();
    await expect(page.getByText('Starting Position')).toBeVisible();
    await expect(page.getByText('Move 0 /')).toBeVisible();

    // Step 1: Next -> White's 1.d4
    await page.getByRole('button', { name: 'Next ▶' }).click();
    await expect(page.getByText('1. d4')).toBeVisible();
    await expect(page.getByText('Your Move')).toBeVisible();
    await expect(page.getByText(/centre/)).toBeVisible();

    // Step 2: Next -> Black's 1...d5
    await page.getByRole('button', { name: 'Next ▶' }).click();
    await expect(page.getByText('1... d5')).toBeVisible();
    await expect(page.getByText('Opponent Reply')).toBeVisible();

    // Step 3: Back -> back to 1.d4
    await page.getByRole('button', { name: '◀ Back' }).click();
    await expect(page.getByText('1. d4')).toBeVisible();

    // Start Drill from study mode
    await page.getByRole('button', { name: '▶ Start Drill' }).click();
    await expect(page.getByText("White: Queen's Gambit")).toBeVisible();
  });

  test('Reset progress clears stats after confirm', async ({ page }) => {
    const seed = JSON.stringify({
      nodes: {
        'w:d4': { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false },
      },
    });

    await page.addInitScript((val) => {
      localStorage.setItem('simple-chess.progress.v1', val);
    }, seed);

    await gotoSetup(page);

    const trainerRegion = page.getByRole('region', { name: 'Repertoire Trainer' });
    await trainerRegion.getByRole('button', { name: '↺ Reset progress' }).click();

    // Confirmation banner is shown
    await expect(page.getByText('Reset all progress?')).toBeVisible();
    await page.getByRole('button', { name: 'Yes, Reset' }).click();

    // Progress bar reset to 0%
    const progressbar = trainerRegion.getByRole('progressbar', { name: "Queen's Gambit overall progress" });
    await expect(progressbar).toHaveAttribute('aria-valuenow', '0');
  });

  // ── Round 2 ────────────────────────────────────────────────────────────────

  const MASTERED = { streak: 3, total_attempts: 3, correct_attempts: 3, hint_count: 0, last_missed: false };
  const W_L1 = [
    'w:d4',
    'w:d4_d5_c4',
    'w:d4_d5_c4_e6_Nc3',
    'w:d4_d5_c4_e6_Nc3_Nf6_cxd5',
    'w:d4_d5_c4_e6_Nc3_Nf6_cxd5_exd5_Bg5',
  ];
  const QGD = 'w:d4_d5_c4_e6_Nc3_Nf6_cxd5_exd5_Bg5_Be7_e3';
  const W_L2 = [QGD, `${QGD}_c6_Bd3`, `${QGD}_c6_Bd3_O-O_Qc2`, `${QGD}_c6_Bd3_O-O_Qc2_Nbd7_Nge2`, `${QGD}_c6_Bd3_O-O_Qc2_Nbd7_Nge2_Re8_O-O`];
  const B_L1_BEFORE_CASTLE = [
    'w:e4_g6',
    'w:e4_g6_d4_Bg7',
    'w:e4_g6_d4_Bg7_Nc3_d6',
    'w:e4_g6_d4_Bg7_Nc3_d6_f4_Nf6',
  ];
  const B_CASTLE = 'w:e4_g6_d4_Bg7_Nc3_d6_f4_Nf6_Nf3_O-O';

  async function seed(page: Page, nodes: Record<string, object>) {
    await page.addInitScript((val) => {
      if (localStorage.getItem('simple-chess.progress.v1') === null) {
        localStorage.setItem('simple-chess.progress.v1', val);
      }
    }, JSON.stringify({ nodes }));
  }
  const allMastered = (ids: string[]) => Object.fromEntries(ids.map(id => [id, MASTERED]));
  const streakOf = (page: Page, id: string) =>
    page.evaluate((nid) => {
      const p = JSON.parse(localStorage.getItem('simple-chess.progress.v1') || '{"nodes":{}}');
      return p.nodes[nid] ? p.nodes[nid].streak : 0;
    }, id);
  const move = async (page: Page, from: string, to: string, side: 'white' | 'black') => {
    await boardCell(page, from, side).click();
    await boardCell(page, to, side).click();
  };
  const trainer = (page: Page) => page.getByRole('region', { name: 'Repertoire Trainer' });

  /** Black drill with Level 1 mastered except the castling move: the opponent line is deterministic. */
  async function blackDrillToCastle(page: Page) {
    await seed(page, allMastered(B_L1_BEFORE_CASTLE));
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).nth(1).click();
    await expect(page.getByText(/White plays e4/)).toBeVisible({ timeout: 5000 });
    await move(page, 'g7', 'g6', 'black');
    await expect(page.getByText(/White plays d4/)).toBeVisible({ timeout: 5000 });
    await move(page, 'f8', 'g7', 'black');
    await expect(page.getByText(/White plays Nc3/)).toBeVisible({ timeout: 5000 });
    await move(page, 'd7', 'd6', 'black');
    await expect(page.getByText(/White plays f4/)).toBeVisible({ timeout: 5000 });
    await move(page, 'g8', 'f6', 'black');
    await expect(page.getByText(/White plays Nf3/)).toBeVisible({ timeout: 5000 });
  }

  test('Drill castling: clicking the king, then the king destination g8, plays O-O', async ({ page }) => {
    await blackDrillToCastle(page);
    await move(page, 'e8', 'g8', 'black');
    await expect(correctBanner(page)).toContainText('Correct!');
    await expect(boardCell(page, 'g8', 'black')).toHaveAttribute('aria-label', 'g8: Black King');
    await expect(boardCell(page, 'f8', 'black')).toHaveAttribute('aria-label', 'f8: Black Rook');
    expect(await streakOf(page, B_CASTLE)).toBe(1);
  });

  test('Drill castling: clicking the king, then the rook h8, plays O-O', async ({ page }) => {
    await blackDrillToCastle(page);
    await move(page, 'e8', 'h8', 'black');
    await expect(correctBanner(page)).toContainText('Correct!');
    await expect(boardCell(page, 'g8', 'black')).toHaveAttribute('aria-label', 'g8: Black King');
    await expect(boardCell(page, 'f8', 'black')).toHaveAttribute('aria-label', 'f8: Black Rook');
    expect(await streakOf(page, B_CASTLE)).toBe(1);
  });

  test('Hint button is disabled on the opponent\'s turn', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).nth(1).click();
    const hint = page.getByRole('button', { name: '💡 Hint' });
    // White (the opponent) moves first in the Black drill
    await expect(hint).toBeDisabled();
    await expect(page.getByText(/White plays e4/)).toBeVisible({ timeout: 5000 });
    await expect(hint).toBeEnabled();
    // After the player's own move it is the opponent's turn again
    await move(page, 'g7', 'g6', 'black');
    await expect(hint).toBeDisabled();
    await expect(page.getByText(/White plays d4/)).toBeVisible({ timeout: 5000 });
    await expect(hint).toBeEnabled();
  });

  test('A hinted move earns no streak credit', async ({ page }) => {
    await seed(page, { 'w:d4': { ...MASTERED, streak: 2 } });
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await page.getByRole('button', { name: '💡 Hint' }).click();
    await move(page, 'd2', 'd4', 'white');
    await expect(correctBanner(page)).toContainText('No streak credit');
    expect(await streakOf(page, 'w:d4')).toBe(0);
    await expect(page.getByRole('progressbar', { name: 'Level progress' })).toHaveAttribute('aria-valuenow', '0');
  });

  test('A missed move earns no streak credit for the correct move that follows', async ({ page }) => {
    await seed(page, { 'w:d4': { ...MASTERED, streak: 2 } });
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await move(page, 'a2', 'a3', 'white');
    await expect(page.getByRole('alert')).toContainText('Not the repertoire move');
    await move(page, 'd2', 'd4', 'white');
    await expect(correctBanner(page)).toContainText('No streak credit');
    expect(await streakOf(page, 'w:d4')).toBe(0);
  });

  test('Mastering a level shows the banner, and "Next level" starts the next level', async ({ page }) => {
    const nodes = allMastered(W_L1);
    nodes['w:d4_d5_c4_e6_Nc3_Nf6_cxd5_exd5_Bg5'] = { ...MASTERED, streak: 2 };
    await seed(page, nodes);
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();

    await move(page, 'd2', 'd4', 'white');
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c2', 'c4', 'white');
    await expect(page.getByText(/Black plays e6/)).toBeVisible({ timeout: 5000 });
    await move(page, 'b1', 'c3', 'white');
    await expect(page.getByText(/Black plays Nf6/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c4', 'd5', 'white');
    await expect(page.getByText(/Black plays exd5/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c1', 'g5', 'white');

    const banner = page.getByRole('status').filter({ hasText: 'Level 1 complete' });
    await expect(banner).toContainText('Level 1 complete (90%+)! Level 2 unlocked.');
    await expect(banner).not.toContainText('Next Level Unlocked');
    await expect(page.getByRole('progressbar', { name: 'Level progress' })).toHaveAttribute('aria-valuenow', '100');

    await page.getByRole('button', { name: 'Next level ▶' }).click();
    await expect(page.getByText("Level 2: QGD Main Line Depth").first()).toBeVisible();
    await expect(page.getByRole('status').filter({ hasText: 'Level 1 complete' })).toHaveCount(0);
  });

  test('Study Lines opens the active level, and Start Drill from Study carries the studied line\'s level', async ({ page }) => {
    await seed(page, allMastered([...W_L1, ...W_L2]));
    await gotoSetup(page);
    await expect(trainer(page).getByText(/Level 3 of 6/)).toBeVisible();

    await trainer(page).getByRole('button', { name: '📖 Study Lines' }).first().click();
    // Level 3 is the Queen's Gambit Accepted: the first line of that level is shown, not line 0
    await expect(page.locator('#study-line option:checked')).toContainText('dxc4');

    await page.getByRole('button', { name: '▶ Start Drill' }).click();
    await expect(page.getByText("Level 3: Queen's Gambit Accepted").first()).toBeVisible();
  });

  test('Start Drill from Study never opens a locked level', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '📖 Study Lines' }).first().click();
    const select = page.locator('#study-line');
    const value = await select.locator('option', { hasText: '2.c4 dxc4' }).first().getAttribute('value');
    await select.selectOption(value!);
    await page.getByRole('button', { name: '▶ Start Drill' }).click();
    await expect(page.getByText('Level 1: QGD Core Fundamentals').first()).toBeVisible();
  });

  test('Board squares are at least 44px on a 390px-wide screen (drill and study)', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    for (const sq of ['a1', 'd4', 'h8']) {
      const box = await boardCell(page, sq, 'white').boundingBox();
      expect(box!.width).toBeGreaterThanOrEqual(43.9);
      expect(box!.height).toBeGreaterThanOrEqual(43.9);
    }
    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await trainer(page).getByRole('button', { name: '📖 Study Lines' }).first().click();
    const box = await boardCell(page, 'e4', 'white').boundingBox();
    expect(box!.width).toBeGreaterThanOrEqual(43.9);
    expect(box!.height).toBeGreaterThanOrEqual(43.9);
  });

  test('Heading levels: panel h2, drill and study titles h1', async ({ page }) => {
    await gotoSetup(page);
    await expect(trainer(page).getByRole('heading', { level: 2, name: '★ Repertoire Trainer' })).toBeVisible();
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await expect(page.getByRole('heading', { level: 1, name: "White: Queen's Gambit" })).toBeVisible();
    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await trainer(page).getByRole('button', { name: '📖 Study Lines' }).first().click();
    await expect(page.getByRole('heading', { level: 1, name: "Study: Queen's Gambit" })).toBeVisible();
    await expect(page.getByRole('heading', { level: 2, name: 'Starting Position' })).toBeVisible();
    await page.getByRole('button', { name: 'Next ▶' }).click();
    await expect(page.getByRole('heading', { level: 2, name: '1. d4' })).toBeVisible();
  });

  test('Board squares work from the keyboard (Enter and Space) and keep focus', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    const d2 = boardCell(page, 'd2', 'white');
    await d2.focus();
    await page.keyboard.press('Enter');
    await expect(d2).toHaveAttribute('aria-pressed', 'true');
    await expect(d2).toBeFocused();
    const d4 = boardCell(page, 'd4', 'white');
    await d4.focus();
    await page.keyboard.press('Space');
    await expect(correctBanner(page)).toContainText('Correct!');
    await expect(d4).toBeFocused();
    await expect(d4).toHaveAttribute('aria-label', 'd4: White Pawn');
  });

  test('The home card does not overclaim "every Black defense"', async ({ page }) => {
    await gotoSetup(page);
    await expect(trainer(page).getByText(/every Black defense/)).toHaveCount(0);
  });

  // ── Round 3 ────────────────────────────────────────────────────────────────

  test('The Learn home shows the one-reply-per-position note', async ({ page }) => {
    await gotoSetup(page);
    await expect(trainer(page).getByText(
      'One reply per position. If your opponent leaves the book (e.g. Grunfeld, Benko), the drill ends and shows what to do next in free practice.'
    )).toBeVisible();
  });

  test('Leaving the Black drill while White\'s first move is pending raises no page error', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).nth(1).click();
    // White's e4 is scheduled 450 ms out; leave at once (the fixture fails the test on a page error).
    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await page.waitForTimeout(1200);
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
    // The app still works afterwards: a fresh drill plays White's e4.
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).nth(1).click();
    await expect(page.getByText(/White plays e4/)).toBeVisible({ timeout: 5000 });
  });

  test('Leaving the White drill while Black\'s reply is pending raises no page error', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await move(page, 'd2', 'd4', 'white');
    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await page.waitForTimeout(1200);
    await expect(page.getByRole('region', { name: 'Repertoire Trainer' })).toBeVisible();
  });

  test('End of the book: the drill ends and says what to do next in free practice', async ({ page }) => {
    await seed(page, allMastered(W_L1));
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await move(page, 'd2', 'd4', 'white');
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c2', 'c4', 'white');
    await expect(page.getByText(/Black plays e6/)).toBeVisible({ timeout: 5000 });
    await move(page, 'b1', 'c3', 'white');
    await expect(page.getByText(/Black plays Nf6/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c4', 'd5', 'white');
    await expect(page.getByText(/Black plays exd5/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c1', 'g5', 'white');
    await expect(page.getByText(/Black plays Be7/)).toBeVisible({ timeout: 5000 });
    await move(page, 'e2', 'e3', 'white');
    await expect(page.getByText(/Black plays c6/)).toBeVisible({ timeout: 5000 });
    await move(page, 'f1', 'd3', 'white');
    await expect(page.getByText(/Black plays O-O/)).toBeVisible({ timeout: 5000 });
    await move(page, 'd1', 'c2', 'white');
    await expect(page.getByText(/Black plays Nbd7/)).toBeVisible({ timeout: 5000 });
    await move(page, 'g1', 'e2', 'white');
    await expect(page.getByText(/Black plays Re8/)).toBeVisible({ timeout: 5000 });
    await move(page, 'e1', 'g1', 'white');
    await expect(page.getByText(/End of the book/)).toContainText('Pick this opening in Free practice to play past the book.');
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeDisabled();
    await expect(page.getByRole('button', { name: '▶ Next Drill Line' })).toBeVisible();
  });

  test('Finished drill line: header and finish banner show the line ID and its fixed hash; Copy ID copies it', async ({ page }) => {
    await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    await seed(page, allMastered(W_L1));
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    // Several lines are still possible at the start: only candidate IDs, no hash yet.
    await expect(page.getByTestId('line-id')).toContainText(/^Line W\d\d/);
    await expect(page.getByTestId('line-id')).not.toContainText('#');
    const steps: [string, string, string?][] = [
      ['d2', 'd4', 'd5'], ['c2', 'c4', 'e6'], ['b1', 'c3', 'Nf6'], ['c4', 'd5', 'exd5'], ['c1', 'g5', 'Be7'],
      ['e2', 'e3', 'c6'], ['f1', 'd3', 'O-O'], ['d1', 'c2', 'Nbd7'], ['g1', 'e2', 'Re8'], ['e1', 'g1'],
    ];
    for (const [from, to, reply] of steps) {
      await move(page, from, to, 'white');
      if (reply) await expect(page.getByText(new RegExp(`Black plays ${reply}`))).toBeVisible({ timeout: 5000 });
    }
    // W01 is the only line through this leaf. Its hash is pinned: the algorithm never changes.
    const hash = '#P5KEC';
    await expect(page.getByTestId('line-id')).toHaveText(`Line W01 \u00b7 ${hash}`);
    await expect(page.getByTestId('line-done')).toHaveText(`Finished Line W01 \u00b7 ${hash}`);
    const doneCopy = page.getByTestId('line-done').locator('xpath=following-sibling::button[@data-testid="copy-id"]');
    await doneCopy.click();
    await expect(doneCopy).toHaveText('Copied');
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(hash);
  });

  // ── Round 4 ────────────────────────────────────────────────────────────────

  test('The Learn home points to Free practice and says a hint resets a move', async ({ page }) => {
    await gotoSetup(page);
    await expect(trainer(page).getByText('Pick this opening in Free practice to play past the book.')).toBeVisible();
    await expect(trainer(page).getByText(/A hint resets that move/).first()).toBeVisible();
    // The section the messages point to exists on the same screen.
    await expect(page.getByRole('heading', { level: 2, name: 'Free practice' })).toBeVisible();
    await expect(page.getByRole('region', { name: 'Free practice' })).toBeVisible();
  });

  test('The drill shows the hint-resets note near the level progress bar', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await expect(page.getByText(/A hint resets that move/)).toBeVisible();
  });

  test('A hint on a mastered move resets it, and the percent and unlock drop', async ({ page }) => {
    await seed(page, allMastered(W_L1));
    await gotoSetup(page);
    const overall = trainer(page).getByRole('progressbar', { name: "Queen's Gambit overall progress" });
    const before = parseInt((await overall.getAttribute('aria-valuenow')) || '0');
    expect(before).toBeGreaterThan(0);
    await expect(trainer(page).getByText(/Level 2 of 6/).first()).toBeVisible();

    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await page.getByRole('button', { name: '💡 Hint' }).click();
    expect(await streakOf(page, 'w:d4')).toBe(0);

    await page.getByRole('button', { name: '← Back to Setup' }).click();
    const after = parseInt((await overall.getAttribute('aria-valuenow')) || '0');
    expect(after).toBeLessThan(before);
    // 4 of 5 Level 1 moves = 80% < 90%: Level 2 is locked again.
    await expect(trainer(page).getByText(/Level 1 of 6/).first()).toBeVisible();
  });

  test('The "Correct!" banner is still visible 700 ms after the move, then cleared by the reply', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await move(page, 'd2', 'd4', 'white');
    await expect(correctBanner(page)).toContainText('Correct!');
    await page.waitForTimeout(700);
    await expect(correctBanner(page)).toContainText('Correct!');
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
    await expect(correctBanner(page)).toHaveCount(0);
  });

  test('The old "Correct!" text is cleared when the opponent moves', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await move(page, 'd2', 'd4', 'white');
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
    await expect(correctBanner(page)).toHaveCount(0);
  });

  test('Level unlocking is transitive: resetting level 1 locks level 2 and level 3', async ({ page }) => {
    await seed(page, { ...allMastered(W_L1), ...allMastered(W_L2) });
    await gotoSetup(page);
    await expect(trainer(page).getByText(/Level 3 of 6/).first()).toBeVisible();

    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await page.getByRole('button', { name: '💡 Hint' }).click();
    expect(await streakOf(page, 'w:d4')).toBe(0);

    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await expect(trainer(page).getByText(/Level 1 of 6/).first()).toBeVisible();
  });

  // ── Round 6 ────────────────────────────────────────────────────────────────

  test('A re-locked level is not offered: the line stops before it and its streak is untouched', async ({ page }) => {
    // Level 1 mastered, plus 6.e3 of Level 2 mastered: Level 2 is the active level.
    await seed(page, { ...allMastered(W_L1), [QGD]: MASTERED });
    await gotoSetup(page);
    await expect(trainer(page).getByText(/Level 2 of 6/).first()).toBeVisible();
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();

    await move(page, 'd2', 'd4', 'white');
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c2', 'c4', 'white');
    await expect(page.getByText(/Black plays e6/)).toBeVisible({ timeout: 5000 });

    // Miss 3.Nc3 (a Level 1 move): Level 1 drops to 80%, so Level 2 re-locks.
    await move(page, 'a2', 'a3', 'white');
    await expect(page.getByRole('alert')).toContainText('Not the repertoire move');
    await move(page, 'b1', 'c3', 'white');
    await expect(page.getByText(/Black plays Nf6/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c4', 'd5', 'white');
    await expect(page.getByText(/Black plays exd5/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c1', 'g5', 'white');

    // 6.e3 belongs to the re-locked Level 2: the drill ends before it, and nothing is erased.
    await expect(page.getByText(/Black plays Be7/)).toBeVisible({ timeout: 5000 });
    await expect(page.getByText(/locked right now/)).toBeVisible();
    await expect(page.getByRole('button', { name: '💡 Hint' })).toBeDisabled();
    expect(await streakOf(page, QGD)).toBe(3);
    expect(await streakOf(page, 'w:d4_d5_c4_e6_Nc3')).toBe(0);
    await expect(page.getByRole('status').filter({ hasText: 'Level 2 complete' })).toHaveCount(0);
  });

  test('A browser that refuses to store the progress shows a small note and keeps drilling', async ({ page }) => {
    await page.addInitScript(() => {
      const original = Storage.prototype.setItem;
      Storage.prototype.setItem = function (key: string, value: string) {
        if (key === 'simple-chess.progress.v1') throw new DOMException('full', 'QuotaExceededError');
        return original.call(this, key, value);
      };
    });
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await expect(page.getByText(/Could not save your progress/)).toHaveCount(0);
    await move(page, 'd2', 'd4', 'white');
    await expect(page.getByText(/Could not save your progress/)).toBeVisible();
    await expect(correctBanner(page)).toContainText('Correct!');
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
  });

  test('Feedback live regions are not nested inside each other', async ({ page }) => {
    await gotoSetup(page);
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await move(page, 'a2', 'a3', 'white');
    await expect(page.getByRole('alert')).toContainText('Not the repertoire move');
    await move(page, 'd2', 'd4', 'white');
    await expect(correctBanner(page)).toBeVisible();
    await expect(page.locator('[aria-live] [role="status"], [aria-live] [role="alert"], [role="status"] [role="status"], [role="alert"] [role="alert"], [role="status"] [role="alert"], [role="alert"] [role="status"]')).toHaveCount(0);
  });

  // ── Level picker on the Learn cards ────────────────────────────────────────

  const levelRow = (page: Page, card: 'white' | 'black', n: number) =>
    page.locator(`[data-tour="learn-${card}"] [data-testid="level-row"][data-level="${n}"]`);

  test('Level dropdown: only the current level shows; "All levels (6)" reveals every row and keeps its state', async ({ page }) => {
    await seed(page, allMastered(W_L1));
    await gotoSetup(page);
    for (const card of ['white', 'black'] as const) {
      await expect(allLevelsToggle(page, card)).toHaveAttribute('aria-expanded', 'false');
      await expect(allLevelsToggle(page, card)).toContainText('All levels (6)');
      await expect(page.locator(`[data-tour="learn-${card}"] [data-testid="level-row"]:visible`)).toHaveCount(0);
      await expect(page.locator(`[data-tour="learn-${card}"]`).getByTestId('current-level')).toHaveCount(1);
    }
    // White's current level is the first not-complete one (level 2); Black's is level 1.
    await expect(page.locator('[data-tour="learn-white"]').getByTestId('current-level')).toHaveAttribute('data-level', '2');
    await expect(page.locator('[data-tour="learn-black"]').getByTestId('current-level')).toHaveAttribute('data-level', '1');
    const cur = page.locator('[data-tour="learn-white"]').getByTestId('current-level');
    await expect(cur.getByRole('button', { name: /^Drill this level/ })).toBeEnabled();

    const toggle = allLevelsToggle(page, 'white');
    await toggle.focus();
    await page.keyboard.press('Enter');
    await expect(toggle).toHaveAttribute('aria-expanded', 'true');
    await expect(page.locator('[data-tour="learn-white"] [data-testid="level-row"]:visible')).toHaveCount(6);
    // Black stays collapsed; the choice survives a progress change (a hint-free re-render).
    await expect(allLevelsToggle(page, 'black')).toHaveAttribute('aria-expanded', 'false');
    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await expect(page.locator('[data-tour="learn-white"] [data-testid="level-row"]:visible')).toHaveCount(0);
  });

  test('Level picker: every level is listed with counts; the first is selectable, the rest are locked with a tooltip', async ({ page }) => {
    await gotoSetup(page);
    await expandLevels(page);
    for (const card of ['white', 'black'] as const) {
      await expect(page.locator(`[data-tour="learn-${card}"] [data-testid="level-row"]`)).toHaveCount(6);
    }
    const first = levelRow(page, 'white', 1);
    await expect(first).toHaveAttribute('data-state', 'open');
    await expect(first.getByTestId('level-counts')).toHaveText('0 of 5 moves mastered · 5 left to 100%');
    await expect(first.getByRole('button', { name: /^Drill this level/ })).toBeEnabled();
    await expect(first.getByRole('button', { name: /^Finish this level/ })).toBeVisible();

    const locked = levelRow(page, 'white', 2);
    await expect(locked).toHaveAttribute('data-state', 'locked');
    await expect(locked.getByTestId('level-counts')).toHaveText('0 of 5 moves mastered · 5 left to 100%');
    const lockedDrill = locked.getByRole('button', { name: /^Drill this level/ });
    await expect(lockedDrill).toBeDisabled();
    await expect(lockedDrill).toHaveAttribute('title', /Random pool/);
    await expect(locked.getByRole('button', { name: /^Finish this level/ })).toHaveCount(0);
    // Black has the same picker.
    await expect(levelRow(page, 'black', 2).getByRole('button', { name: /^Drill this level/ })).toBeDisabled();
    await expect(levelRow(page, 'black', 1).getByRole('button', { name: /^Drill this level/ })).toBeEnabled();
  });

  test('Level picker: a fully mastered level is offered as review, the next level can be finished', async ({ page }) => {
    await seed(page, allMastered(W_L1));
    await gotoSetup(page);
    await expandLevels(page);

    const done = levelRow(page, 'white', 1);
    await expect(done).toHaveAttribute('data-state', 'full');
    await expect(done.getByTestId('level-counts')).toHaveText('5 of 5 moves mastered · 100% mastered');
    await expect(done.getByRole('button', { name: /^Drill this level/ })).toBeEnabled();
    await expect(done.getByRole('button', { name: /^Finish this level/ })).toHaveCount(0);

    const next = levelRow(page, 'white', 2);
    await expect(next).toHaveAttribute('data-state', 'open');
    await expect(next.getByTestId('level-counts')).toHaveText('0 of 5 moves mastered · 5 left to 100%');
    await expect(next.getByRole('button', { name: /^Finish this level/ })).toBeVisible();
    // Level 3 is still locked.
    await expect(levelRow(page, 'white', 3)).toHaveAttribute('data-state', 'locked');
    await expect(levelRow(page, 'white', 3).getByRole('button', { name: /^Drill this level/ })).toBeDisabled();
  });

  test('"Drill this level" opens that level (also an earlier one); "Continue Drill" still follows the active level', async ({ page }) => {
    await seed(page, allMastered(W_L1));
    await gotoSetup(page);
    await expandLevels(page);

    // Continue Drill: the active level (2).
    await trainer(page).getByRole('button', { name: '▶ Continue Drill' }).first().click();
    await expect(page.getByText('Level 2: QGD Main Line Depth').first()).toBeVisible();
    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await expandLevels(page);

    // Review of the mastered level 1.
    await levelRow(page, 'white', 1).getByRole('button', { name: /^Drill this level/ }).click();
    await expect(page.getByText('Level 1: QGD Core Fundamentals').first()).toBeVisible();
    await expect(page.getByText(/5\/5 moves mastered/)).toBeVisible();
    // The drill plays: 1.d4 is the book move and the opponent answers.
    await move(page, 'd2', 'd4', 'white');
    await expect(correctBanner(page)).toContainText('Correct!');
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await expandLevels(page);

    // Level 2 through "Finish this level".
    await levelRow(page, 'white', 2).getByRole('button', { name: /^Finish this level/ }).click();
    await expect(page.getByText('Level 2: QGD Main Line Depth').first()).toBeVisible();
  });

  test('"Finish this level" announces 100% when the last move of the level is mastered', async ({ page }) => {
    const nodes = allMastered(W_L1);
    nodes['w:d4_d5_c4_e6_Nc3_Nf6_cxd5_exd5_Bg5'] = { ...MASTERED, streak: 2 };
    await seed(page, nodes);
    await gotoSetup(page);
    await expandLevels(page);
    const row = levelRow(page, 'white', 1);
    await expect(row.getByTestId('level-counts')).toHaveText('4 of 5 moves mastered · 1 left to 100%');
    await row.getByRole('button', { name: /^Finish this level/ }).click();
    await expect(page.getByText('Level 1: QGD Core Fundamentals').first()).toBeVisible();

    await move(page, 'd2', 'd4', 'white');
    await expect(page.getByText(/Black plays d5/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c2', 'c4', 'white');
    await expect(page.getByText(/Black plays e6/)).toBeVisible({ timeout: 5000 });
    await move(page, 'b1', 'c3', 'white');
    await expect(page.getByText(/Black plays Nf6/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c4', 'd5', 'white');
    await expect(page.getByText(/Black plays exd5/)).toBeVisible({ timeout: 5000 });
    await move(page, 'c1', 'g5', 'white');

    await expect(page.getByRole('status').filter({ hasText: 'Level 1 is at 100%' })).toBeVisible();
    await expect(page.getByRole('progressbar', { name: 'Level progress' })).toHaveAttribute('aria-valuenow', '100');
    await page.getByRole('button', { name: '← Back to Setup' }).click();
    await expandLevels(page);
    await expect(levelRow(page, 'white', 1).getByTestId('level-counts')).toHaveText('5 of 5 moves mastered · 100% mastered');
    await expect(levelRow(page, 'white', 1).getByRole('button', { name: /^Finish this level/ })).toHaveCount(0);
  });

});
