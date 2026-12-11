# HANDOFF: chess-prune (pack audit + free-play ECO evaluation)

Branch `agent/chess-prune-c`. Implementation of `.agents/TASK.md` (there was no worker review to fix: the seed
commit only marked the start). One-sentence call: the ticket is clear, so everything was implemented; no decision
file needed.

## Part 1: pack audit (`cargo run --example pack_audit`)

"Reaches" = a dataset line of the pack ends on a position that a Learn line passes through (any move order).

| Pack | Dataset lines | Curated theory (annotated lines) | Idea sets | Learn lines | Dataset lines in the Learn tree / ending on a Learn position | Learn lines that reach it | Verdict |
|---|---|---|---|---|---|---|---|
| Queen's Gambit | 334 | 49 | 4 | W01..W42 (42) | 39 / 44 | W01-W08 W11 W14 W24-W29 W31 W38 W39 | KEEP (Learn pack) |
| Modern Defense | 39 | 25 | 5 | B01..B63 (63) | 11 / 11 | 43 of 63 Black lines | KEEP (Learn pack) |
| Pirc Defense | 28 | 27 | 3 | none | 0 / 7 | B01 B02 B29 B37 B58 B59 B60 | KEEP (Modern transposes into it: 1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 and the Austrian/150 setups) |
| King's Indian Defense | 116 | 34 | 4 | none | 0 / 13 | B07 B08 B11 B12 B15 B16 B18 B19 B23 B24 B41 B42 B61 B62 B63 | KEEP (the owner's own example: Modern becomes KID after 1.d4 g6 ... Nf6 d6) |
| Italian Game | 181 | 15 | 4 | none | 0 / 0 | none | REMOVED |
| Caro-Kann Defense | 104 | 19 | 4 | none | 0 / 0 | none | REMOVED |

Decision and its one soft spot: Italian and Caro-Kann satisfy "no Learn lines AND no transposition connection"
(0 of 181 and 0 of 104 lines touch any Learn position; Black Learn never plays 1...c6 or 1...e5, White Learn never
plays 1.e4). Their curated data is NOT empty (15 and 19 annotated lines, 4 idea sets each), but it is the thinnest of
the six packs (Pirc 27, KID 34) and is only the same kind of text the kept packs have on top of their Learn lines.
I read the owner's question ("meaningful data other than QG and Modern, if not remove") as deciding it, so both are
removed. Reversing is cheap: revert the removal commit (the TSV rows and the theory text are all in git).

What was removed: `GroupKey::{ItalianGame, CaroKann}` (+ their `Family`, `is_italian_game`, `is_caro_kann`, `entry_in_group` arms),
their `FamilyTheory`/after-book/annotation tables (`theory.rs`), the 8 idea sets (`ideas.rs`), the `theory_view` id mapping, the
dataset-sweep tests in `openings.rs`, and the e2e that named them (`openings.spec.ts` describes, `game-screen.spec.ts` helpers,
`helpers.ts` PACKS, `theory.spec.ts`, `setup-screen.spec.ts`). Pack IDs P5/P6 are retired, never reused (next is P7).
Both names were added to `UNAVAILABLE_OPENINGS` in `setup.rs`, so search shows them as "Not yet available" with the request panel
(7 requestable now; new e2e `removed pack ... is only requestable`). The tutorial and README never named them. PRD.md, NEXT.md and
CLAUDE.md were updated. The TSV rows stay (stable IDs).

## Part 2: Stockfish evaluation and exclusions

Tooling (dev only, stdlib Python + the `stockfish` binary, never in the WASM): `examples/dump_uci.rs` -> `scripts/eval_positions.py`
(depth 16, multipv 1, centipawns from White's view; resumable; each position once) -> `scripts/out/eval.csv` (7282 rows: `<ID> end` and
`<ID> prev` = two plies earlier) and `scripts/out/eval_e3.csv`; `examples/build_excluded.rs` decides and writes
`assets/openings/excluded.tsv` + `.agents/eval-report.md`. Commands are in CLAUDE.md. Stockfish 19 was installed with `brew`.

Thresholds (exact, also in the report and the example header):

| Code | Rule |
|---|---|
| E1 unsound | pack line: the learner is below -150 cp after the line. Non-pack line: one side beyond 300 cp (no pack means no known side). The "sound gambit, keep if >= -100" exception cannot fire (it would need the line to be both >= -100 and < -150). |
| E2 dubious | name has Reversed / Anti- / Joke / Hippopotamus / Bongcloud / Barnes / Fool's AND the eval is poor (pack: learner below -50; other: abs >= 100); or the same final position as an earlier entry kept in the same pack (none exist: 3641 distinct final positions) |
| E3 contradicts Learn | QG / Modern line, first Learn learner position where the line plays another move: Learn's move better for the learner by > 50 cp. 7 lines deviate, the largest gap is 8 cp: **0 excluded** (table in the report) |
| E4 too short | 2 plies or fewer, unless the entry is a pack root (name equals a pack name) |

Learn-related lines (134 dataset lines in the Learn tree or ending on a Learn position) are never excluded (unit-tested).

Result: **136 of 3641 lines excluded** (E1 37, E2 7, E3 0, E4 92).

| Pack | Dataset lines | Excluded | Left |
|---|---|---|---|
| Queen's Gambit | 334 | 1 (D10 #0158, E2: "Anti-Winawer Gambit", learner -61) | 333 |
| Modern Defense | 39 | 2 (B06 #0193 Fianchetto Gambit -252, B06 #0196 Masur Gambit -240; E1) | 37 |
| Pirc Defense | 28 | 1 (B07 #0241 150 Attack, Inner Doll, -167; E1) | 27 |
| King's Indian Defense | 116 | 0 | 116 |
| no pack (never offered today) | 3124 | 132 | 2992 |

Only 4 pack lines are hidden today because the four packs are mostly sound; the other 132 are in ECO lines no pack offers (Fool's Mate,
Hippopotamus, one-move "openings"). Sample table with evals: `.agents/eval-report.md`.

Runtime: `src/excluded.rs` (`Excluded`, `fetch_excluded`, `fetch_playable_entries`, `learn_related`). `SetupScreen` loads
`fetch_playable_entries`, so the random variation picker, the lines handed to the game and all pack draws skip excluded lines; a failed
`excluded.tsv` fetch excludes nothing; `parse_opening` still parses any excluded line (direct ID lookup). `trunk` copies the file with the
other TSVs (`copy-dir`). The "Covers:" test still reads the raw TSVs (terms are broad; the files lose 4 pack lines).

Unit tests (`excluded::tests`): file parses, every (eco,row) exists with a known reason and one row per line, excluded lines still parse,
Learn-related lines never excluded, no pack left empty (>= 10 left) and per-pack counts pinned (`EXPECTED_PACK_COUNTS`), playable +
excluded = all. E2E `excluded-lines.spec.ts`: the shipped file is never drawn (12 starts across the 4 packs); a route-intercepted
`excluded.tsv` that excludes every Modern line but the root always draws that one line; a 404 excludes nothing.

## Verify (all run on this branch)

- `cargo test`: 182 passed, 0 failed.
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: success (dist has `openings/excluded.tsv`).
- `PORT=18473 python3 serve.py`, from `e2e/`: `BASE_URL=http://127.0.0.1:18473 npx playwright test --retries=0` twice: both runs 269 passed (last section).

## Notes for the reviewer

- Evals are depth 16, single-PV, taken at the last ply of a line, which can be mid-exchange (a gambit pawn just taken); E1 therefore only fires well
  past a pawn (-150). The two Modern gambits and the Pirc Inner Doll line are the borderline-looking cases; their `prev` evals are in the report.
- `setup-screen.spec.ts`: the "listed vs featured" size test now compares the Pirc card in its section with its priorities card; section
  counts and colour-line counts were updated for 4 packs.
- Files added: `src/excluded.rs`, `assets/openings/excluded.tsv`, `scripts/eval_positions.py`, `scripts/out/eval*.csv`,
  `examples/{pack_audit,dump_uci,build_excluded}.rs`, `e2e/tests/excluded-lines.spec.ts`, `.agents/eval-report.md`.

## Playwright results

Run 1: 269 passed (2.5 m). Run 2: 269 passed (2.7 m). Both with `--retries=0` against a build with the dummy `FORMSPREE_ENDPOINT`.
(The suite was 241 tests; the Italian/Caro-Kann describes were removed and `excluded-lines.spec.ts` plus the requestable-pack tests added.)

STATUS: fixed
