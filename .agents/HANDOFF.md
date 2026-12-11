# HANDOFF — chess-lines-c (ONE lines table)

Task (`.agents/TASK.md`) was an implementation task, not a review fix: no worker had started and there were no REVIEW files, so I implemented all of it. Nothing was ambiguous enough to need DECISION.md.

## Old tables -> new columns (all in `assets/lines/lines.tsv`, 12 columns, see `assets/lines/README.md`)

| Old | Now |
|---|---|
| `assets/openings/{a..e}.tsv` (`eco, name, pgn`; ID = ECO + 1-based row in its file) | rows with `source=dataset`: `id` (`D35 #0412`, written out), `eco`, `name`, `moves` |
| `assets/openings/excluded.tsv` (`eco,row,reason`) | `is_hidden` (0/1) + `hidden_reason` (E1..E4, non-empty iff hidden) |
| `scripts/out/eval.csv` (`<ID> end`) | `eval_cp` (end position, White's view). The `<ID> prev` values are dropped (they only fed one report column) |
| `scripts/out/eval_e3.csv` (E3 evidence) | deleted; `build_excluded` now reads a scratch `.agents/tmp/eval_e3.csv` it asks you to regenerate (steps in CLAUDE.md) |
| `WHITE_LINE_IDS` / `BLACK_LINE_IDS` (repertoire.rs) | KEPT (tree lookup key is the move text); rows `source=learn` (`W01..B63`, `side`, `moves`, `hash`, `name` = repertoire name, `pack` queens-gambit/modern); pinned to the file by `lines::check` and `lines::tests` |
| pinned hashes `repertoire_extra::tests::LINES` | KEPT; new test `test_lines_table_matches_the_pinned_hashes` checks the file against it |
| pack filters by name (`entry_in_group`) | KEPT; the `pack` column is checked against them (`GroupKey::slug/from_slug/of_entry`); `side` = the pack's colour |
| `final_fen` | new column, checked against `moves` |
| `.agents/new-line-hashes.csv` | kept as a record of the owner's differing hashes (not a table the app reads); no `temp*.csv` references remain in docs (owner's files in the myspace root untouched) |

## Round-trip proof (one-off migration, run before the old files were deleted)
- 3,641 dataset ids with the same eco / name / moves, same order. 
- Exactly the same 136 hidden ids with the same reasons (E1 37, E2 7, E3 0, E4 92).
- 3,641 of 3,641 end evals identical.
- 105 Learn rows (ids, moves, hash from `extract_lines`); `test_drill_hash_unique_stable_and_pinned` untouched and passing.
- `build_excluded --write` on the migrated file (with the old eval_e3.csv) rewrote `lines.tsv` byte-identically: the hiding rules reproduce the shipped flags.
- Permanent pins: `lines::tests::counts_are_pinned` (3641 / 105 / 136 and per reason), `pack_counts_are_documented`.

## Changes
- New `src/lines.rs`: `Line` struct, `HEADER`, strict `Line::parse_row`, lenient `parse_lines`, `to_tsv`, `fetch_lines` (one request to `./lines/lines.tsv`; failure = empty list = the existing "Couldn't load the opening data" alert), native `embedded_lines`, `learn_rows`, `learn_related`, and `check` (columns, unique ids, hidden rule, FEN vs moves, side/pack, no pack under 10 visible lines, Learn rows vs `extract_lines` both ways). Tests include `check_catches_each_kind_of_damage` and a byte-for-byte round trip.
- `openings.rs`: `OpeningEntry` kept as the thin view (`Line::entry`); `fetch_all_entries` (every dataset row) and `fetch_playable_entries` (skips `is_hidden`) now read the one table. `excluded.rs` deleted; `setup.rs` imports `fetch_playable_entries` from `openings`. A hidden line still parses by direct ID lookup.
- `examples/build_lines.rs` (`--check`, `--learn`), `build_excluded` rewritten to flip `is_hidden` in the table (idempotent), `compare_lines` / `pack_audit` read the table, `dump_uci` deleted. `scripts/eval_positions.py --lines lines.tsv` fills empty `eval_cp` in place from `final_fen` (tested on a scratch copy; other columns untouched).
- `index.html` copy-dir -> `assets/lines`; `serve.py` gzips `.tsv` (732 KB -> ~119 KB on the wire); still fetched lazily, not in the WASM.
- e2e: `excluded-lines.spec.ts` -> `hidden-lines.spec.ts` (shipped hidden rows never drawn; intercepted table hiding all Modern but the root always draws the root; a 404 shows the load alert); `setup-screen.spec.ts` abort routes point at `lines/lines.tsv`.
- Docs: CLAUDE.md ("Lines table" section + updated stable-ID, hiding and build notes), README ("Lines table"), PRD, NEXT, `assets/lines/README.md`.

## Decisions
1. Dataset rows come first in file order (old a..e order, so "first in file order" in E2 stays), Learn rows last; new Learn lines append.
2. `side` for dataset rows = pack colour, empty without a pack; Learn `pack` = `queens-gambit` (W) / `modern` (B), `eval_cp` empty for Learn.
3. Kept `WHITE_LINE_IDS` / `BLACK_LINE_IDS` (the task allows it when replacing is not simple).
4. Dropped the `prev` eval (report column only).

## Verify (all run in this worktree)
- `cargo test`: 188 passed, 0 failed.
- `cargo run --example build_lines -- --check`: `assets/lines/lines.tsv: OK (3746 rows: 3641 dataset, 105 learn, 136 hidden)`.
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: ok; `dist/lines/lines.tsv` 731,951 bytes.
- `serve.py` on port 8731; `e2e/` `BASE_URL=http://127.0.0.1:8731 npx playwright test --retries=0` twice: 269 passed, 0 failed both times. (Needed `npm ci` and `npx playwright install chromium` in this worktree; nothing committed for that.) Server stopped afterwards.

STATUS: fixed
