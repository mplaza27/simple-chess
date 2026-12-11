# lines.tsv — the ONE lines table

One row per opening line the app knows: the 105 Learn lines and the 3,641 free-play lines of the
lichess dataset. It is the single source for a line's identity, listing, hiding and engine eval.
Tab separated, UTF-8, a header row, append-only: **never reorder or delete a row** (hide it with
`is_hidden`), never reuse an `id`.

| # | Column | Meaning |
|---|---|---|
| 1 | `id` | Stable key, unique. Learn `W01`..`W42` / `B01`..`B63`; dataset `D35 #0412` (ECO + the row number the line had in the retired per-ECO file; written out, never recomputed from the position in this file). |
| 2 | `source` | `learn` or `dataset`. |
| 3 | `side` | The side a learner plays: `white`, `black`, or empty (unknown / both). Learn: from the id; dataset: the colour of its pack, empty with no pack. |
| 4 | `eco` | ECO code (dataset only, else empty). |
| 5 | `name` | Opening name (dataset) or the repertoire name (Learn). |
| 6 | `moves` | PGN movetext in SAN, e.g. `1. d4 d5 2. c4`. |
| 7 | `pack` | `queens-gambit`, `modern`, `pirc`, `kings-indian`, or empty (no pack). Learn: `W` lines are `queens-gambit`, `B` lines `modern`. |
| 8 | `final_fen` | FEN of the position after `moves` (checked against the moves). |
| 9 | `eval_cp` | Stockfish centipawns from White's view at the end position (depth 16); empty if not evaluated (all Learn rows). |
| 10 | `is_hidden` | `0` or `1`: hidden from free play (pickers, counters, random draws). Learn rows are always `0`. A hidden line still parses by direct ID lookup. |
| 11 | `hidden_reason` | `E1` unsound, `E2` dubious / duplicate, `E3` contradicts Learn, `E4` too short; non-empty if and only if `is_hidden` is `1`. |
| 12 | `hash` | Learn drill hash `#XXXXX` (never changes); empty for dataset rows. |

Learn explanation TEXT is not here: it is prose per tree node and stays in `src/repertoire.rs`.

## Tools

- `cargo run --example build_lines -- --check` — consistency check (columns, unique ids, the
  hidden rule, `final_fen` against `moves`, side/pack values, no empty pack, Learn rows against the
  repertoire trees). The same check runs in `cargo test` (`lines::tests`).
- `cargo run --example build_lines -- --learn` — re-sync the Learn rows after adding a line
  (new ids W43.. / B64.. append; also add the id to `WHITE_LINE_IDS` / `BLACK_LINE_IDS`).
- `python3 scripts/eval_positions.py --lines assets/lines/lines.tsv --depth 16` — fill empty `eval_cp`
  cells with Stockfish (`brew install stockfish`).
- `cargo run --example build_excluded -- --write` — decide `is_hidden` / `hidden_reason` from
  `eval_cp` (rules in `.agents/eval-report.md` and `examples/build_excluded.rs`).
