# HANDOFF: pool-levels (escalation tier, branch agent/pool-levels-c)

Verdict on the input: there was no review and no findings. The seed HANDOFF said Bob's budget ran out before any implementation, so the ticket (.agents/TASK.md) was clear and fixable. I implemented both parts.

## What changed
**Part 1: Random pool = whole opening lines** (`src/pool.rs`, `src/pool_view.rs`)
- `PoolItem { color, line }` (index in `extract_lines`); collection = every line of White/Black/Both, locked levels included. Presets 5/10/20/All, size clamped to the lines available.
- A turn is a run of one whole line from the start position; the opponent's replies are the line's book moves, auto-played (one `await`, guards: alive flag, generation via `try_get_untracked`, `pos == i`, `turn() != player`). Castling input reuses `normalize_castle_target` / `click_matches_node`.
- Clean run = no wrong move, no hint. 3 clean runs in a row remove a line. A wrong move or hint drops the streak to 0 at once, shows the book move and `because`, and the run is played to the end (counted once as not clean). No immediate repeat unless one line is left.
- UI: "14 lines left of 20", streak dots, line id + drill hash (`Line W05 · #K7Q2M`, Copy ID), `Clean N · Not clean M`, run result banner, "Next line ▶" / "See results ▶" button (no timer ends a run). Finish screen: totals, accuracy, hardest lines with id/hash, New pool / Back. Learn progress is untouched.

**Part 2: level picker on the Learn cards** (`src/trainer.rs`, `src/trainer_view.rs`, `src/app.rs`, `src/setup.rs`)
- Each card lists every level with "N of M moves mastered · K left to 100%". Unlocked levels: "Drill this level" (also as review when 100%) and, below 100%, "Finish this level". Locked levels: disabled button, tooltip says the free quiz is in Random pool. 90% unlock rule and "Continue Drill" unchanged.
- New pure code: `DrillMode {Continue, Level, Finish}`, `choose_focused_branch`, `level_just_full`, `Level::{left_to_full,is_full}`, `level_counts_text`, `level_left_text`, `LOCKED_LEVEL_NOTE`. `on_start_drill` is now `(Color, usize, DrillMode)`.
- Button aria-labels use "Level N" only (a title in the label collided with the tutorial spec's `/Queen's Gambit/` locator).

Tests added/changed: pool.rs unit tests rewritten for lines (3 clean runs removes, miss/hint resets, no immediate repeat, clamp, no replacement, determinism, finish, locked-level lines in the collection); trainer.rs tests for `choose_focused_branch` (never an out-of-level-only branch while in-level unmastered exist; review stays on the level) and level counts / 100% detection; `e2e/tests/pool.spec.ts` rewritten; 4 level-picker e2e tests in `e2e/tests/trainer.spec.ts`. CLAUDE.md: "Random pool" section rewritten, new "Level picker" section.

## Verify results
- `cargo test`: 156 passed, 0 failed.
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: success.
- `serve.py` on port 18473, from `e2e/`: `BASE_URL=http://127.0.0.1:18473 npx playwright test --retries=0` run twice on the final build: 261 passed both times. (An earlier run failed 1 test, `tutorial.spec.ts` "page cannot be clicked", because of the aria-label collision above; fixed and re-run.)
- Server stopped by its pid; scratch logs removed.

## Notes for the reviewer
- `node_path_hash` in trainer.rs is no longer used by the pool (still pinned by the drill-hash test).
- The pool e2e tests take about 1 minute for the longest case (N=2 Both, six full runs), because every run waits out the opponent's delays.

STATUS: fixed
