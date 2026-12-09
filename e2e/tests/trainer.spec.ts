import { test, expect } from '@playwright/test';
import { gotoSetup, boardCell } from './helpers';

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
    await expect(alert).toContainText('Correct!');
    await expect(alert).toContainText('centre');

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

    await expect(alert).toContainText('Correct!');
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
      },
      active_level_white: 0,
      active_level_black: 0,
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
    await expect(page.getByRole('alert')).toContainText('Correct!');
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
      active_level_white: 0,
      active_level_black: 0,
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
});
