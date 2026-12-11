# HANDOFF: free-ideas (branch agent/free-ideas-c)

Implementation of `.agents/TASK.md` (no review findings existed; Bob's budget ran out).

## Part 1: contradiction audit (free play vs Learn)
`cargo run --example audit_theory`: all 44 positions that `theory.rs` and the Learn repertoires both annotate (25 QG, 19 Modern) show IDENTICAL explanation text (single source, `merged_annotations`). The `alternative` lines there are labelled alternatives and none recommends a different setup than Learn. Findings were in the family / after-book texts and one alternative; all fixed in `src/theory.rs`:

1. QG `common_mistakes`: "playing e3 before the dark bishop is out" is wrong for the Slav and QGA, where Learn plays e3 first. Now scoped to the Exchange QGD.
2. QG `typical_piece_placement`: named only Nc3/Nf3; Learn's Exchange line plays Nge2 (f3/e4 break). Added.
3. Modern `plans_for_player`: "expand with ...a6/...b5" unconditionally; Learn plays ...b5 mainly vs the 150 Attack / when White castles long. Now conditional, otherwise ...c5/...e5.
4. Modern after-book `plan_summary`: same unconditional ...b5. Fixed the same way.
5. Modern after-book `Trade` advice: "do not allow Bh6" contradicted Learn (Learn answers Be3/Qd2 with ...a6 and ...b5 counterplay). Reworded to Learn's plan.
6. QGA alternative `4.Qa4+ regains the pawn immediately via check`: not a claim I can stand behind. Softened to "a less common way to go after the c4 pawn".

Checked and left as is: Slav/QGA/Exchange specific after-book entries (castle short, Bxc4, a4, minority attack: all as Learn); pack descriptions/blurbs/covers (generic, no plan claims).

## Part 2: General ideas on every line
- New `src/ideas.rs` (re-exported by `theory.rs`): `general_ideas(group, entry_name, history) -> Vec<Idea{category,text}>`, `IdeaCategory` (Plan, King safety, Bishops, Knights & trades, Pawn structure, Watch out; text labels). 24 curated sets of 6 (QG Exchange/Slav/Accepted/default; Modern e4/Austrian/150/d4/flank; Pirc Classical/Austrian/150; KID Classical/Fianchetto/Sämisch/Four Pawns; Italian Giuoco/Evans/Two Knights/default; Caro-Kann Advance/Classical/Exchange-Panov/default) + neutral `GENERIC` when no pack. Chosen from pack, dataset name and SAN so far.
- UI (`theory_view.rs`, `board.rs`): `GeneralIdeas` component (text badge + sentence, one typeface, square corners, no glow). Shown (a) as the first block of the Opening ideas panel, visible from move 1 and updating with the moves, (b) in `EndStatePanel` (new prop `ideas`), outside the polite live region. No heights, live regions or double-move guards touched.
- CLAUDE.md: one paragraph added to the theory section.

## Tests
- Native (`ideas::tests`, 6 new): every curated set has 6 distinct categories, unique texts, <= 140 chars; every entry of every pack (and every prefix of it, move 0..n) gets 3-6 valid ideas; selection picks the expected set; every set is reachable from the dataset (modern-150 only off-book, allow-listed); QG and Modern ideas agree with `repertoire.rs` (key phrases must appear in both; castle short; ...c5/...e5 plans); pack texts do not ask for long castling and the family theory names the same plans.
- E2E `e2e/tests/general-ideas.spec.ts` (4 tests): QG and Modern list visible with 3-6 items and badges in the Opening ideas panel at move 1, and in the end panel after finishing a line (outside `aria-live`).

## Verify results (run here)
- `cargo test`: 173 passed, 0 failed.
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: ok.
- serve.py on port 18473 (stopped afterwards); from `e2e/`: full suite `--retries=0` run twice: 270 passed, 270 passed. `tests/theory.spec.ts --repeat-each=20`: 500 passed.
- Needed `npm ci` in `e2e/` (no node_modules in this worktree; gitignored).

STATUS: fixed
