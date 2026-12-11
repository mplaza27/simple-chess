# HANDOFF: polish3 (escalation tier, branch agent/polish3-c)

Finding: no review existed; this was the full implementation of the ticket (Bob's budget ran out), and the ticket is clear, so I implemented all 3 parts.

## Part 1: ideas agree (audit + fix)

Cause confirmed: Learn drill/study read `repertoire.rs` (`because` / `what_trying`), free play read `theory.rs` (`ANNOTATIONS`, `FamilyTheory`). `cargo run --example audit_theory` lists every shared position.

### Audit: where the two disagreed
Shared positions (same family + same SAN path): 25 for Queen's Gambit, 19 for Modern Defense. **0 of 44 had the same text** (two wordings of every move). Substantive differences:

| Place | theory.rs said | repertoire.rs says | Resolution |
|---|---|---|---|
| Modern, `typical_piece_placement` | "Black delays ...Nf6 to keep the f-pawn flexible / stop e5" | every Modern line plays ...Nf6 early and castles (Level 2 text: "Pirc setup ...Nf6, ...O-O and ...c6") | **Contradiction.** theory text rewritten: ...Nf6 early, ...c5/...e5 kept in reserve until pieces are developed |
| Modern, tactics | "...Qa5 pinning the c3-knight against an uncastled king on e1" | not used in any line; needs d2 empty, which the lines never reach | Removed (cannot stand behind it as typical) |
| QG, `plans_for_player` | "central breakthrough with e3-e4" | W01 plays Qc2 / Nge2 / O-O: the f3-e4 break and the b4-b5 minority attack | Reworded to "e3, Nge2, f3 and e4" |
| QG, minority attack | "(a3-b4-b5)" in two places | `(b4-b5)` | Aligned to b4-b5 |
| QGA after-book plan | "prepare e3-e4" (e3 already played) | recapture, castle, then centre | "Recapture Bxc4, castle, and prepare e4" |
| Move purposes (44 positions) | different sentences, some with opening names (Exchange Variation, Slav, Main Line Slav...) | learner-voice `because` / `what_trying` | Now one string (below). The opening names are not in the repertoire text; only `2.c4` got "The Queen's Gambit:" (an existing test wanted it) |
| Alternatives | theory-only | none | Kept in theory; checked, none contradicts the repertoire (e.g. 4.Qa4+ after QGA is loose wording, left as is) |

Move-order claims checked: the Elephant Trap order (4.Bg5 Nbd7 5.cxd5 exd5 6.Nxd5) is a different move order from W01 (3...Nf6 4.cxd5) but each is correct on its own. Carlsbad after-book line has 5...c6 6.e3 Be7 vs W01's 5...Be7 6.e3 c6: a transposition, not a contradiction. Pirc/KID/Italian/Caro-Kann are untouched.

### Fix
- `theory.rs`: `annotate()` now reads `merged_annotations()` (a `OnceLock` table). For `queens-gambit` (White repertoire) and `modern` (Black repertoire), every annotated position the repertoire also has takes the repertoire text (`because` for the learner's move, `what_trying` for the opponent's). Alternatives stay in theory. `annotate_nearest` goes through `annotate`, so the Why card and the end state follow.
- `repertoire.rs`: only `2.c4` text got a prefix "The Queen's Gambit:".
- Test `theory::tests::test_repertoire_is_the_single_source_for_annotated_positions`: for every repertoire node that free play annotates, the strings are identical (>= 15 shared positions per family, so it cannot go vacuous).

## Part 2: desktop spacing
- New `src/layout.rs`: one scale `SP1..SP8` (4/8/12/16/24/32 px), `PAGE_MAX_WIDTH` 800px, `GAME_MAX_WIDTH`, `SCREEN_PAD`.
- Setup: section gap 24px, panel gap 12px, card grid gap 12px; the "Your priorities" panel lost its extra 8px inset (it was misaligned with every other heading); the rating value moved beside its label (it floated 2 rows below the slider).
- Drill/study/pool: one screen padding (24/16/32) and `box-sizing`, header bars 12px gaps; the level title and the line badge no longer touch (they were glued together); ID badge and Copy ID share one height (32px, 44px on touch); banner paddings/margins 12/16.
- Game: move list, end panel and button row use the same 8/12/16 numbers.
- Reserved heights unchanged (banner slot 12rem/9rem, step card 10rem, Why card 14rem), so nothing jumps; `stable-ids.spec.ts` still passes. The tall empty banner slot above the drill board is the one thing I left: it is the "no jumping" reservation.
- Shots (1440x900 and 1280x800, 12 screens each: tour, setup full/viewport, Learn home, Free practice, drill, study, pool setup/playing, game start/midway, end state): `.agents/shots/before/` and `.agents/shots/after/`. Note: "before" was taken after Part 3 was in, so it already shows the hash badges/Copy ID (with the old oversized button). Tooling: `e2e/shots/shots.spec.ts` + `e2e/playwright.shots.config.ts` (not in the regression suite).

## Part 3: drill hash
- `trainer.rs`: `drill_hash(color, &[uci])` = FNV-1a 64 over `"W:"|"B:"` + UCI moves joined by spaces; top 25 bits as 5 Crockford base32 chars. Also `node_uci`, `nodes_hash`, `node_path_hash`, `settled_hash`, `RepertoireLine::hash`. W01 = `#P5KEC` (pinned).
- Unit test `test_drill_hash_unique_stable_and_pinned`: deterministic, pinned value, side matters, **no collisions at 5 chars** over every line and every move path of both repertoires (so no 6-char fallback needed), leaf path hash == line hash == settled hash.
- UI: `LineTag` (trainer_view.rs) = "Line W07 · #K7Q2M" + "Copy ID" button (`progress_io::copy_text`: clipboard API, fallback hidden textarea + `execCommand`; "Copied"/"Copy failed" for 1.5 s). Shown in: drill header (only once one line is left, otherwise just the candidate IDs, because the drill walks a tree), drill finish banner (`line-done`, "Finished Line W01 · #P5KEC"), Study header and every option ("W01 · #P5KEC · moves"), Random pool card (`pool-line-id`, hash of the path to the question's node; for a leaf it equals the line hash).
- CLAUDE.md: hash definition and "never change the algorithm" rule; the Part 1 single-source rule; spacing scale.
- E2E: `tests/drill-hash.spec.ts` (6 tests: pinned W01 hash, same after reload, all options distinct, switching lines and back, clipboard copy, no-clipboard fallback, pool card) and a drill-finish test in `trainer.spec.ts`. `setup-screen.spec.ts`: comment only.

## Verify (run here)
- `cargo test`: 154 passed, 0 failed.
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: ok.
- `PORT=8791 python3 serve.py`; from `e2e/`: `BASE_URL=http://127.0.0.1:8791 npx playwright test --retries=0` twice: see results below.

Playwright, `--retries=0`, run twice: **255 passed, 0 failed** both times (first full run had 2 stale assertions in `stable-ids.spec.ts` expecting the badge without a hash; updated to `Line W01 · #HASH`).

## Open
- Free-play "Why this move" no longer shows the opening names ("Exchange Variation", "Main Line Slav") for the QG/Modern positions, because the repertoire text has none. If wanted, add them to `repertoire.rs` (that is now the one place).
- The pool finish list ("Took most attempts") does not show hashes.
- `e2e/node_modules` needed `npm ci` + `npx playwright install chromium` in this checkout (browser 1208 was missing).

STATUS: fixed
