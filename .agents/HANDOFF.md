# HANDOFF: Random pool (implemented by Claude, escalation tier)

Situation: not a review fix. The first mate's handoff said Bob's budget ran out and there was no review, so I implemented `.agents/TASK.md` directly.

## What changed
- `src/pool.rs` (new, pure): `Side`, `collection`, `clamp_size`, `sample` (no replacement, injected RNG), `Pool` (3 in a row removes, wrong/hint resets and gives no credit to the following correct move, one miss counted per question, never the same question twice in a row unless it is the last one, finish, `accuracy_percent`, `hardest`). 14 unit tests.
- `src/pool_view.rs` (new): `PoolScreen` with setup / playing / finished stages. Reuses the drill's helpers (castling normalisation, `click_matches_node`, 1050 ms feedback hold, `alive` flag + generation guard after the single `await`). Fixed-height status block and banner slot, no scroll calls, one typeface, square corners, `role=status` (correct) / `role=alert` (wrong, hint).
- `src/trainer_view.rs`: palette/helper items made `pub(crate)`; "🎲 Random pool" button on the Learn home (new `on_start_pool` prop). `src/setup.rs`, `src/app.rs`: pass-through and `AppPhase::Pool`. `src/lib.rs`: modules.
- `e2e/tests/pool.spec.ts` (4 tests): setup + size cap, N=3 with a wrong answer (counts, no credit) then a full clear to the finish screen (totals, accuracy, hardest with line ID, New pool, Back), N=1 streak dots + hint reset + clear, flat board.
- `CLAUDE.md`: new "Random pool" section.

## Not done (optional per ticket)
- Persisting an unfinished session (`simple-chess.pool.v1`) and the resume prompt: not built, noted in CLAUDE.md.

## Verify (all run in this worktree)
- `cargo test`: 152 passed, 0 failed (14 new in `pool::tests`).
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: success.
- Playwright, `PORT=18417 python3 serve.py`, `BASE_URL=http://localhost:18417 npx playwright test --retries=0` in `e2e/`: 248 passed, run twice, both green.

## Notes for the reviewer
- The board carries `data-book` (the book move) as an e2e hook; the Hint button reveals the same, so nothing new is exposed to a player.
- A hint counts as a miss for the counters and resets the streak (matches the ticket).

STATUS: fixed
