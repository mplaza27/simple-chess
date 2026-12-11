# HANDOFF (escalation tier, branch agent/copy-board-c)

The ticket was an implementation task (no review existed, Bob made no changes), so I implemented it.

## Part 0: short Why text
Three explanations were <= 25 chars ("White bolsters e5 and d4.", "White claims queenside space.", "White prepares e4."). Expanded in `src/repertoire.rs` (single source). New native test `test_every_why_explanation_is_a_real_explanation` (theory.rs) fails on any merged annotation <= 30 chars. The >20 e2e assertion is unchanged.

## Copy board
- `src/export.rs`: pure `export_text(&ExportCtx)` (replays UCI, SAN incl. castling/promotion, text block + serde JSON with fixed key order). 8 unit tests.
- `src/copy_view.rs`: `CopyBoard` button (btn_style, right-aligned, fixed-width role=status "Copied" for 2 s with generation + alive guards, textarea fallback). No scroll calls.
- `trainer.rs`: `drill_export_ctx` (never book moves), `study_export_ctx` (next book move), `pool_export_ctx` (none); unit test pins no spoilers.
- Wired into board.rs (free play, "engine ~rating"), trainer_view.rs (drill, study), pool_view.rs.
- `e2e/tests/copy-board.spec.ts` (5 tests: all screens, clipboard read, JSON parse, drill no spoiler, layout stable). CLAUDE.md updated.

## Verify
- `cargo test`: 166 passed.
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: ok.
- Playwright (serve.py on port 18431, `--retries=0`): theory Modern end-of-book test `--repeat-each=40`: 40/40; full suite 266/266 twice.
- Note: run the new spec as `tests/copy-board.spec.ts`; the bare word `copy-board` also matches the worktree path.

STATUS: fixed
