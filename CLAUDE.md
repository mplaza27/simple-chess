# CLAUDE.md — Project Notes for AI Assistants

Coding notes, known gotchas, and API quirks learned while building this project.

---

## Build & Toolchain

- **Build**: `source .env && ~/.cargo/bin/trunk build --release` (not `cargo build`). The `source .env` exports `FORMSPREE_ENDPOINT` so `option_env!()` picks it up at compile time.
- **Serve**: `python3 serve.py` — trunk has no built-in gzip; serve.py compresses WASM 1.2 MB → ~200 KB
- **Tests**: `~/.cargo/bin/cargo test` (runs natively, fast — no browser needed)
- **`.env` file**: Contains `FORMSPREE_ENDPOINT=...`. Gitignored — never commit secrets.
- **Trunk needs `cargo` in PATH**: if trunk can't find cargo, add `~/.cargo/bin` to PATH or set `CARGO` env var
- **Network access**: server must bind `0.0.0.0`, not `127.0.0.1`, to be reachable from other machines

## Python & Virtual Environment

- **Always use the project venv** for Python scripts to avoid system-level bloat.
- **Venv location**: `venv/` in project root (created with `python3 -m venv --without-pip venv`)
  - `python3-venv` package is NOT installed system-wide. Use `--without-pip` flag.
  - The venv has no pip; all scripts must use stdlib only (urllib, json, time, os).
- **Activate**: `source venv/bin/activate` before running scripts
- **Run scripts**: `venv/bin/python3 scripts/fetch_explorer_cache.py` (or activate first)
- **`venv/` is in `.gitignore`** — do not commit it
- **fetch_explorer_cache.py**: Uses only stdlib (urllib.request, json, time). No packages needed.
  Lichess Explorer rate-limits aggressively (~1 req/s). Script uses 1.5 s delay + exponential
  backoff (5 s → 10 s → 20 s → 40 s) on 429 errors. Run when rate limit has reset.

---

## shakmaty 0.30 API Gotchas

- `board.iter()` — NOT `board.pieces()` (doesn't exist in 0.30). Returns `(Square, Piece)` pairs.
- `position.play_unchecked(chess_move)` — takes `Move` **by value**, NOT by reference. Do NOT write `&chess_move`.
- `File::new(file_u8.into())` and `Rank::new(rank_u8.into())` — the argument must be `u32`, use `.into()` to coerce from `u8`.
- `San::from_ascii(token.as_bytes())` — takes `&[u8]`, convert with `.as_bytes()`.
- `san.to_move(&position)` — validates legality and returns concrete `Move`.
- `chess_move.from()` returns `Option<Square>` (for drop moves in variants); safe to unwrap for standard chess moves.

---

## Leptos 0.7 Patterns

- `#[derive(PartialEq)]` is **required** on any type used inside `Memo<T>`. Leptos compares old/new values to decide whether to rerun dependents.
- Doc comments with code blocks in Rust doc-tests: use ` ```text ` not ` ``` ` for ASCII art or non-Rust content, or the doc-test runner will try to compile it.
- `into_any()` is needed when two branches of a conditional return different concrete view types (type erasure to `AnyView`).
- `.get()` inside reactive closures (subscribes). `.get_untracked()` in event handlers (no subscription).
- `StoredValue::new(data)` — holds non-reactive data inside Leptos's ownership system so closures can access it.
- `collect_view()` — use instead of `.collect::<Vec<_>>()` when building a list of views.

## Auto-play Double-Move Bug (FIXED — do not regress)

**Root cause**: The auto-play `Effect` subscribes to multiple signals (`game`, `op_move_idx`, `deviated`). When they change in the same tick, the Effect fires multiple times, spawning duplicate `spawn_local` tasks with the same `generation` snapshot. The first task applies the computer's move. The second task then resumes after the async `lookup_explorer(...).await` — and without a second guard it applies another move on the human's turn.

**Fix**: Two guards in the async task:
1. Immediately after `TimeoutFuture::new(500).await` — checks generation and turn.
2. Immediately after `lookup_explorer(...).await` — re-checks generation and turn again.

Both `await` points are suspension points where the JS event loop can run other tasks. Either guard alone is insufficient. The pattern is:
```rust
// After each .await:
if generation_h.get_untracked() != gen_snapshot { return; }
let current = game_h.get_untracked();
if current.turn() == player_color { return; }
if current.outcome() != Outcome::InProgress { return; }
```

**Never remove either guard.** If the Explorer API is changed to non-async, remove guard 2; but guard 1 must always remain.

## Opening Dataset Edge Cases

- **Transpositions**: Many dataset entries reach a position via non-canonical move order (e.g. "QGD: Baltic Defense, Pseudo-Slav" plays Nf3 before c4). Do NOT assert fixed move-order sequences on swept dataset entries.
- **False name matches**: `name.contains("Queen's Gambit")` also matches "Zukertort Opening: Queen's Gambit Invitation" (1-move entry). Use `name.starts_with(...)` for family filtering.
- **False "Modern Defense" matches**: `name.contains("Modern Defense")` matches "Hungarian Opening: Reversed Modern Defense" (a White system). Use `name.starts_with("Modern Defense")`.
- **Test strategy**: Dataset sweeps → assert parse succeeds + count entries. Specific move-structure tests → use hardcoded PGNs.

---

## Performance Lessons

- **Never render all list items at startup.** Rendering 3,641 rows creates ~14,564 DOM nodes crossing the WASM↔JS bridge — the browser freezes. Cap with `BROWSE_LIMIT = 50` (no search) / `SEARCH_LIMIT = 100` (with search).
- **Don't embed large data with `include_str!()`** — the lines table (~730 KB) would inflate the WASM binary. Serve it separately and fetch with `gloo-net` at runtime. Use `<link data-trunk rel="copy-dir" href="assets/lines" />` to copy it to `dist/`. `serve.py` gzips `.tsv` (~120 KB on the wire).
- **Trunk `copy-dir` strips the parent path**: `href="assets/lines"` copies to `dist/lines/`, NOT `dist/assets/lines/`. The fetch URL is `./lines/lines.tsv`.
- **`gloo-net` is WASM-only**: add it under `[target.'cfg(target_arch = "wasm32")'.dependencies]` so `cargo test` (native) still compiles. Gate the `use gloo_net::...` import with `#[cfg(target_arch = "wasm32")]`.
- **Dual-cfg async fn for native+WASM**: provide a `#[cfg(not(target_arch = "wasm32"))]` fallback using `include_str!` so native tests don't need a server. The `async fn` resolves immediately on native since `include_str!` is synchronous.
- **`LocalResource::new` awaiting**: inside `Suspend::new`, `resource.await` returns the resolved data. Use `.iter().cloned().collect::<Vec<_>>()` to get an owned `Vec` regardless of the exact wrapper type Leptos uses.
- **Async loading pattern in Leptos 0.7**: `LocalResource::new(|| fetch_fn())` + `<Suspense fallback=...>` + `Suspend::new(async move { ... })`.

---

## Opening Request System (Phase 8)

The 3,600+ opening browser was removed. `setup.rs` now displays curated packs from `families.rs`
(4 packs, all featured: QG, MD, Pirc, KID; 7 requestable: Sicilian, Ruy Lopez, French, Nimzo-Indian, London, plus the removed Italian Game and Caro-Kann) and a Formspree-backed request form.

### Setup screen structure (`setup.rs` + `families.rs`)
`families.rs` is the single source of truth. `Category` (`PlayAsWhite`, `VsE4`, `VsD4`, `Versatile`)
gives each pack its section heading (`label()`), its colour (`player_color()`, derived — a pack has no
colour field) and the White first move it answers (`answers()`). `Family.covers` feeds the "Covers: …" line;
`test_covers_match_dataset` requires each term to start a name segment (split on `:` / `,`) of a real dataset line of `lines.tsv`.
Top to bottom the screen is: the Learn trainer (`LearnHomeCards`, see below), then a `<section>` "Free practice" (h2) holding the opening picker:
1. Opponent rating slider (`#sc-rating`, labelled "Opponent Rating").
2. `<section>` "Your priorities" (h3): the four `priority: true` packs as prominent cards, titled "★ Name".
3. `<section>` "Browse by what you face" (h3): one `<section>` per `Category`, each `h4 > button.sc-toggle[aria-expanded][aria-controls]`
   with the label and "N pack(s)". Sections holding a featured pack start expanded. Listed featured cards say "Featured", not "★".
   Collapsing uses `display:none`, so a collapsed card is not in the accessibility tree.
4. `div.sc-action`: `role=status` selection summary ("Selected: X · you play Black" + description) and "▶ Start Opening".
   Up to 640px wide, or up to 500px tall (landscape phones), it is a full-bleed sticky bottom bar (safe-area padding, description hidden, `html{scroll-padding-bottom:7rem}` keeps Tab-focused controls clear of it); otherwise it stays in the page flow.
5. "Request an Opening": search (`aria-label="Search openings"`), result rows (`button.sc-row`, show the category label), request panels.

Every pack appears twice (priorities row and its section) and selection is mirrored: both cards are `aria-pressed="true"`.
A card is a `<button class="sc-card" aria-pressed>` with a visible "✓ Selected" text. Data load failure shows `role=alert`
instead of the hidden `[data-loaded="true"]` marker; Start on a pack with no loaded lines shows a `role=alert` too.

### CSS classes (setup screen)
Styling is inline except `SETUP_CSS` in `setup.rs` (one `<style>` block): `sc-card`, `sc-toggle`, `sc-row`, `sc-btn`, `sc-field`
(3px focus ring; hover brightness only inside `@media (hover:hover)`), `sc-action` (sticky bottom bar on phones) and
`sc-desc` (hidden on phones). Other screens still have no classes (the tour uses `.sc-tour-*`, `.sc-howto`).

### Key constants (top of `setup.rs`):
- `FORMSPREE_ENDPOINT`: read at compile time via `option_env!("FORMSPREE_ENDPOINT")`. Set as env var
  before building (`export FORMSPREE_ENDPOINT=https://formspree.io/f/YOUR_ID`). When unset, the
  request system auto-disables (queue appears closed). In CI, set as a GitHub Actions secret.
- `REQUESTS_OPEN: bool = true` — set `false` + rebuild to close the queue.
- `MAX_REQUESTS_PER_WEEK: usize = 2` — per-user rolling 7-day limit.

### Request flow checks (round 4)
Verified e2e in `request-flow.spec.ts` (needs a build with `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test`; the POST is route-intercepted): body `{"opening": name}`, success state, 2/week limit (3rd blocked, no POST), entries older than 7 days do not count, HTTP 500 / network error show `role=alert` "Error: ..." and do NOT consume a slot (retry works), free-text request works for any name. The closed state (`queue_closed(REQUESTS_OPEN, FORMSPREE_ENDPOINT)`, unit-tested) shows "Requests are temporarily closed".

### localStorage rate limiting (WASM-only):
```rust
// Key: "chess_opening_requests"  Value: Vec<f64> (JS Date.now() timestamps)
// Filter to timestamps within the last week_ms = 7 * 24 * 60 * 60 * 1000.0
```
Use `gloo_storage::LocalStorage::{get, set}` (already a WASM dep from `explorer.rs`).
Native cfg fallback: `requests_remaining()` returns `MAX_REQUESTS_PER_WEEK`, `record_request()` is a no-op.

### Formspree submission (WASM-only):
Use `gloo_net::http::Request::post(FORMSPREE_ENDPOINT)` with `Content-Type: application/json`
and `Accept: application/json`. Native cfg fallback: `submit_opening_request()` returns `Ok(())`.

### SelectedEntry enum (updated):
```rust
pub enum SelectedEntry {
    Group(GroupKey),    // Available pack → "▶ Start Opening" enabled
    Request(String),    // Unavailable opening name → request panel shown
}
```
`Single(OpeningEntry)` was removed — no individual line selection anymore.

### Lines loading still required:
Keep `LocalResource::new(fetch_playable_entries)` + `Suspense` to populate `all_entries_sv`
for the pack random variation picker. Just hide the visible list from the Suspend view.

---

## Opening theory in the game screen (`theory.rs` + `theory_view.rs`)

`theory.rs` is pure content (`family_theory`, `annotate`, `annotate_nearest`, `after_book`, `generic_tip`).
**One source of truth for the two Learn repertoires**: for Queen's Gambit (`queens-gambit` = White repertoire) and Modern Defense (`modern` = Black repertoire), `annotate` returns the repertoire's own text (`because` for the learner's move, `what_trying` for the opponent's) for every position both cover (`merged_annotations`); theory keeps only the `alternative`. Edit the wording in `repertoire.rs`, never in `ANNOTATIONS`, for those positions (`test_repertoire_is_the_single_source_for_annotated_positions`). Keep `FamilyTheory` claims consistent with the repertoire (e.g. the Modern repertoire plays ...Nf6 early; the QG Exchange plans are the b4-b5 minority attack and the e3/Nge2/f3/e4 break). `cargo run --example audit_theory` lists every shared position.
**General ideas** (`ideas.rs`, re-exported by `theory.rs`): `general_ideas(group, entry_name, history) -> Vec<Idea { category, text }>`, 3-6 one-sentence bullets (one per `IdeaCategory`: Plan, King safety, Bishops, Knights & trades, Pawn structure, Watch out; max 140 chars) for EVERY free-play line. One curated static set per pack and structure (QG Exchange/Slav/Accepted/default, Modern e4/Austrian/150/d4/flank, Pirc, KID), chosen from the pack, the dataset name and the SAN played so far; `GENERIC` when the pack is unknown. QG/Modern sets follow `repertoire.rs` (castle short, minority attack b4-b5 or e3/Nge2/f3/e4, ...c5/...e5, ...a6+...b5 vs the 150 Attack); `ideas::tests` pin key phrases against the repertoire text, so change both together. `GeneralIdeas` (`theory_view.rs`, `data-testid="general-ideas"`/`general-idea`, text badges) shows in the Opening ideas panel (first block, from move 1, follows the moves) and in `EndStatePanel` (prop `ideas`, outside the live region). E2E: `general-ideas.spec.ts`.

`theory_view.rs` is the glue to the board:
- Setup passes the chosen `GroupKey` explicitly: `SetupScreen`'s `on_start(color, opening, rating, entries, idx, group)`
  → `app.rs` keeps it in `game_group` → `ChessBoard` prop `group: Option<GroupKey>`. Never guess the pack from entry names.
- `theory_id(GroupKey)` maps a pack to its theory family id (exhaustive `match`; unit test requires `family_theory` to know every key).
- `WhyCard` (labelled `role=region` "Why this move", deliberately NOT `aria-live`) shows `why_content(...)`: `annotate_nearest` text,
  the alternative, a muted "Nearest explained position" note on a prefix match, `generic_tip` otherwise. Never empty.
- `OpeningIdeas` is a collapsible panel (button `aria-expanded`, region "Opening ideas"). It starts collapsed when
  `innerWidth < 600 || innerHeight < 700` (`ideas_start_collapsed`), follows resize/orientation until the user toggles it, then keeps their choice.
  The window `resize` listener is removed in `on_cleanup` (dropping the `WindowListenerHandle` does NOT remove it) and its closure uses `try_*` signal access.
- `AfterBookSummary` (position, plan) and `AfterBookAdvice` (list with a text badge per `AdviceKind`, `advice_badge`) fill the end-state panel
  (`EndStatePanel` prop `after: Option<&'static AfterBook>`). The panel is `role=group` "Training result"; only its heading + summary are in the
  inner `role=status` `aria-live=polite` region, the advice list and buttons are outside it. `board.rs` computes `after` once when the end state
  first appears (history read untracked). `ChessBoard` scrolls the window to the top on mount.
- `board.rs` palette consts `BORDER/ACCENT/PANEL/TEXT` and `FONT` are `pub(crate)` so the other views share the retro brown palette and the one typeface.
- E2E: `e2e/tests/theory.spec.ts`; book moves are read with `readBookMove` (hint button), never assumed.

---

## Stable IDs (never renumber)

- **Learn lines**: `W01..W42` / `B01..B63` (105 lines; W01..W17 and B01..B26 were the first 43, the owner's expanded list added the rest) are rows of `assets/lines/lines.tsv` (see "Lines table") and live in the const tables `WHITE_LINE_IDS` / `BLACK_LINE_IDS` (`repertoire.rs`, pinned to the file by `lines::check`), keyed by the line's move text (`RepertoireLine::title()`), not by position. A new line takes the next free number (W43.., B64..); never renumber or reuse. A line that ends on an inner node (W12, W15, B15, B20: shorter lines that longer ones extend) is still a line: `extract_lines` emits it, in front of the longer ones, whenever its title has an ID. `RepertoireLine::id(color)` reads them; shown as `data-testid="line-id"` badges in Study (header + `W01 · ...` options) and the drill header (`line_badge_text`: several candidate IDs until the walk reaches one leaf).
- **Free-play lines**: `D35 #0412` = ECO + the row number the line had in its retired per-ECO TSV (`OpeningEntry::row`, `opening_id`); it is written in the `id` column of `lines.tsv`, never recomputed from the position in the file. The table is append-only: never reorder or delete rows. Shown in the game header (`Line D35 #0412`, the drawn variation).
- **Packs**: `GroupKey::id()` (`P1..P4`, `families.rs`; P5 Italian Game and P6 Caro-Kann were removed, never reuse them: the next pack is P7), on the pack cards (`data-testid="pack-id"`) and at the end of "Selected: ...".
- Unit tests pin uniqueness and format for all three.
- **Hashes of the 62 lines added later**: the owner's CSV lists a hash for each that the pinned algorithm does not give (they cannot be reproduced; the 43 old ones match). The app uses the algorithm's hash; `repertoire_extra::tests::LINES` pins all 105 (`.agents/new-line-hashes.csv` lists both). Never change a row.
- **Drill hash** `#K7Q2M` (`trainer.rs`: `drill_hash`, `nodes_hash`, `node_path_hash`, `settled_hash`, `RepertoireLine::hash`): FNV-1a 64 (offset `0xcbf29ce484222325`, prime `0x100000001b3`) over the bytes of `"W:"` / `"B:"` (the learner's side) followed by the line's UCI moves joined by single spaces (castling as king to g/c file, `node_uci`); the TOP 25 bits (`h >> 39`) are written as 5 Crockford base32 characters (`0-9A-Z` without I L O U). Deterministic, no randomness. **NEVER change the algorithm, the alphabet, the length or the UCI form**: every hash already shared would change (`test_drill_hash_unique_stable_and_pinned` pins `W01 = #P5KEC` and asserts no collisions over every line and every move path; if one ever appears, lengthen to 6 globally, which is itself a breaking change). A leaf's path hash equals its line's hash; the Random pool shows the hash of the line being played. The drill header shows it only once one line is left (`settled_hash`), otherwise just the candidate IDs; Study (header + option text), the pool card (`pool-line-id`) show it. `LineTag` (`trainer_view.rs`) renders "Line W07 · #K7Q2M" plus a "Copy ID" button (`data-testid="copy-id"`, `progress_io::copy_text`: `navigator.clipboard` first, then a hidden textarea + `execCommand("copy")`; says "Copied" / "Copy failed" for 1.5 s, fixed width). The drill's bottom row shows only the plain text "Finished line" (`line-done`, no ID/hash/Copy ID, 44px high like the buttons) next to "Next Drill Line"; ID, hash and Copy ID live only in the top tag. E2E: `drill-hash.spec.ts`.

## Lines table (`assets/lines/lines.tsv`, `lines.rs`)

ONE file is the single source for the identity, listing, hiding and eval of every line: 105 Learn rows (`W01..`, `B01..`) and 3,641 dataset rows (`D35 #0412`). Header row, tab separated, UTF-8, append-only. Columns (fixed order, explained in `assets/lines/README.md`): `id`, `source` (`learn`|`dataset`), `side` (`white`|`black`|empty), `eco`, `name`, `moves` (SAN movetext), `pack` (`queens-gambit`|`modern`|`pirc`|`kings-indian`|empty, `GroupKey::slug`), `final_fen`, `eval_cp` (Stockfish, White's view, empty if not evaluated), `is_hidden` (`0`|`1`), `hidden_reason` (`E1..E4`, non-empty iff hidden), `hash` (Learn drill hash `#XXXXX`).
- Fetched at runtime (`lines::fetch_lines`, one request, lazy like before); native tests embed it (`lines::embedded_lines`). A failed fetch gives an empty list and the setup alert. `OpeningEntry` is the thin free-play view of a dataset row (`Line::entry`); hidden rows never reach the pickers, counters or draws, but a direct ID lookup still parses them.
- `lines::check(&[Line])` is THE consistency check (columns/values, unique ids, hidden rule, `final_fen` replays from `moves`, side/pack values and agreement with the pack name filters, no pack under 10 visible lines, Learn rows equal `extract_lines` in id/moves/hash/name both ways, Learn never hidden). It runs in `cargo test` (`lines::tests`) and as `cargo run --example build_lines -- --check`. `build_lines -- --learn` re-syncs the Learn rows after a new line. The const `WHITE_LINE_IDS` / `BLACK_LINE_IDS` stay in `repertoire.rs` (the tree lookup key is the move text) and are pinned to the file by test.
- Never edit `lines.tsv` by hand for hiding or eval: `scripts/eval_positions.py --lines` fills `eval_cp`, `build_excluded -- --write` flips `is_hidden`. Learn explanation TEXT stays in `repertoire.rs`.
- Merged from (one-off, verified before deletion: same 3,641 ids with the same eco/name/moves, the same 136 hidden ids with the same reasons, the same 3,641 end evals, 105 Learn ids and hashes unchanged): `assets/openings/{a..e,excluded}.tsv`, `scripts/out/eval.csv`, `eval_e3.csv`. `.agents/new-line-hashes.csv` stays as the record of the owner's differing hashes.

## Pack decisions and hidden free-play lines (chess-prune)

- **Packs kept: QG, Modern, Pirc, KID. Removed: Italian Game, Caro-Kann** (now requestable via the search list). Evidence: `cargo run --example pack_audit` (dataset lines per pack, lines in the Learn tree, lines ending on a Learn position in another move order, Learn line IDs reaching them). Pirc is reached by Modern lines B01 B02 B29 B37 B58 B59 B60, KID by B07 B08 B11 B12 B15 B16 B18 B19 B23 B24 B41 B42 B61 B62 B63, because the Modern repertoire plays ...g6/...Bg7/...d6/...Nf6 and meets 1.d4 and 3.Nc3 d6 setups. Italian (181 dataset lines) and Caro-Kann (104) have no Learn line and no position in common with either tree (0 of 0), only the same kind of curated theory as every other pack. Dataset rows of removed packs stay in `lines.tsv` (stable IDs, `pack` empty); `theory.rs`, `ideas.rs`, tests and e2e of the two packs are gone. Re-adding a pack: new `GroupKey` variant with the next free ID (P7).
- **Hiding = `is_hidden` / `hidden_reason` (E1..E4) in `lines.tsv`** (no separate excluded file any more). `lines.rs`: `learn_related` (native only); `openings::fetch_playable_entries` (what `SetupScreen` loads: the random variation picker, the lines handed to the game and all pack draws see only visible dataset lines). Rows are never deleted and `parse_opening` still parses a hidden line (direct ID lookup). Never hide a Learn-related line (`learn_related_lines_are_never_hidden`); `EXPECTED_PACK_COUNTS` in `lines.rs` pins (dataset lines, hidden) per pack; `counts_are_pinned` pins 3641 dataset / 105 Learn / 136 hidden (E1 37, E2 7, E3 0, E4 92).
- **How it is built** (dev tools only, never bundled in the WASM; Stockfish via `brew install stockfish`):
  `python3 scripts/eval_positions.py --lines assets/lines/lines.tsv --depth 16` (stdlib only; Stockfish over UCI from each row's `final_fen`, fills the empty `eval_cp` cells in place, cp from White's view, resumable), then `cargo run --example build_excluded -- --e3-positions > .agents/tmp/e3_in.tsv`, `python3 scripts/eval_positions.py .agents/tmp/e3_in.tsv .agents/tmp/eval_e3.csv --depth 16` (E3 evidence, scratch, not committed), `cargo run --example build_excluded -- --write` (flips `is_hidden`/`hidden_reason` in `lines.tsv` and writes `.agents/eval-report.md`; it is idempotent on the shipped file). The old `scripts/out/*.csv` and `dump_uci` are gone (git history keeps them).
- **Thresholds** (documented in `build_excluded.rs` and the report): E1 pack line: learner below -150 cp (non-pack lines: one side beyond 300); E2 odd name (Reversed / Anti- / Joke / Hippopotamus / Bongcloud / Barnes / Fool's) with a poor eval, or a transposition duplicate (the dataset has none: 3641 distinct final positions); E3 QG/Modern line whose first deviation from a Learn learner move is worse by more than 50 cp (7 deviating lines, none worse than 50); E4 two plies or fewer unless a pack root. Conservative: Learn lines, and anything without an eval, are kept.
- E2E: `hidden-lines.spec.ts` (the shipped file's hidden rows are never drawn; a route-intercepted `lines/lines.tsv` hiding every Modern line but one always draws that line; a 404 shows the load alert).

## Copy board (`export.rs` + `copy_view.rs`)

- `export::export_text(&ExportCtx)` is pure: it replays UCI moves from the start position and returns the plain-text block plus a fenced ```json block (fixed key order via serde structs). `copy_view::CopyBoard ctx=...` is the right-aligned button (`data-testid="copy-board"`, fixed-width `role=status` "Copied" for 2 s, textarea fallback if `progress_io::copy_text` fails) placed under the button row of the game, drill, study and pool screens.
- **Spoilers**: `book_moves: None` omits `bookMoves`; the drill and pool builders (`trainer::drill_export_ctx`, `pool_export_ctx`) must NEVER set it, and no `because` text is ever exported. Only `study_export_ctx` includes the next book move. Pinned by `export_contexts_never_spoil_the_drill_and_study_shows_the_book_move`; E2E `copy-board.spec.ts` (run it as `tests/copy-board.spec.ts`: the bare word also matches the worktree dir name).
- Every "Why this move" text must exceed 20 characters (`test_every_why_explanation_is_a_real_explanation`); edit short texts in `repertoire.rs`.

## Spacing scale (`layout.rs`)

- ONE scale: `SP1..SP8` = 4/8/12/16/24/32 px. Gaps inside a card or row: 8/12; blocks inside a section: 12/16; sections: 24 (+ 1px `BORDER` divider); screen padding `SCREEN_PAD` (24 16 32). Cards pad 12x16. Content column `PAGE_MAX_WIDTH` (800px, centred); the free-play column is `GAME_MAX_WIDTH`. New inline styles use these numbers, not ad-hoc rem values.
- ID badges and "Copy ID" share one height (`.sc-line-id`, `.sc-copy` in `TRAINER_CSS`: 32px, 44px on coarse pointers). `e2e/shots/` + `playwright.shots.config.ts` take the before/after screenshots (`OUT=../.agents/shots/after BASE_URL=... npx playwright test -c playwright.shots.config.ts`); they are not part of the regression suite.

## Flat screen (no vertical jumping)

- Areas above or around the board have a fixed height and scroll inside: game status bar (`min-height`), material bars (`height:2.2rem`), move list, Why card (`14rem`), drill banner slot (`.sc-banner-slot`, 12rem), study step card (`.sc-step-slot`, 10rem), drill level header (`min-height`). Do not let a banner mount into the flow above the board.
- Never call a scroll API on a move; the only scroll is scroll-to-top on mount. `EndStatePanel` focuses with `preventScroll`. `e2e/tests/stable-ids.spec.ts` asserts board top and `scrollY` stay within 1px (it dispatches the hint clicks, because a real click would scroll).

## Saving and moving progress

- Key `simple-chess.progress.v1` holds `Progress` (`nodes` plus `saved_at`, JS ms, `#[serde(default)]`; set by `save_progress`).
- "Download progress" writes `simple-chess-progress.json`: `{"app":"simple-chess","version":1,"progress":{...}}` (`wrap_progress`). "Restore progress" runs `unwrap_progress` (accepts the wrapper or a bare old-format `Progress`; rejects wrong app/version, corrupt, over 512 KB) and asks inline before replacing existing progress. DOM glue is in `progress_io.rs` (wasm-gated).

---

## Playwright E2E Tests

Suite lives in `e2e/` (separate npm project, not in Rust workspace).

```bash
# Prerequisites: server must be running at localhost:8080
python3 serve.py &
cd e2e && npx playwright test
npx playwright show-report     # after failures
```

Key constraints:
- Setup screen: prefer ARIA roles. Pack cards are `<button aria-pressed>`; use the `helpers.ts` helpers (`prioritiesRegion`,
  `sectionRegion`, `sectionToggle`, `packCard`, `selectPack`, `PACKS`, `SECTIONS`) instead of raw text. A pack has two cards
  (priorities row + its section), so scope `packCard(...)` to one region. Only `.sc-action` is selected by class (sticky-bar tests).
- Other screens have no CSS classes/IDs — selectors use Unicode button text, ARIA roles, structural locators
- Tests must not assume which variation is drawn: match the opening family prefix (`PackInfo.openingName`)
- Phone tests use `test.use({ viewport: { width: 375, height: 800 } })`; Start is sticky there, so do not scroll to it; landscape tests use 844x390. `expectTabFocusClearOfBar` (setup-screen.spec.ts) guards focus visibility
- `↩ Undo` uses `opacity:0.4` in style (not `disabled` attr) — check `toHaveAttribute('style', /opacity:0\.4/)`
- Two-phase WASM load: heading appears first, then TSV data loads — `gotoSetup()` waits for hidden `[data-loaded="true"]` marker
- No visible opening list — data loads invisibly for pack random picker only (a failed load shows an alert, see above)
- Auto-play delay is 500 ms + optional Explorer HTTP — use 8 s timeout on turn-change assertions (free play only; the trainer drill uses 450 ms and no Explorer, see the trainer notes)
- `boardCell(page, sq)` helper in `helpers.ts` converts algebraic notation to grid cell locator

---

## Repertoire Trainer ("Learn" Mode)

- `repertoire.rs`: Pure data and tree structures for the two curated repertoires (White Queen's Gambit, Black Modern Defense). The first 17 White / 26 Black lines are the hand-nested trees; the other 25 White / 37 Black lines are flat data in `repertoire_extra_data.rs` / `repertoire_extra_data_black.rs` (`x("1.d4 ...", &[texts])`, merged by `repertoire_extra::merge_all`). **Texts are given only for moves that are not already in the tree, in order**; a new move whose position + move already exists (a transposition) takes that node's text automatically (`pos_key` = FEN without the move clocks), so one position never has two explanations (`test_same_position_same_text`). `cargo run --example plan_extra` lists the moves that still need a text. Compiled trees are cached (`OnceLock`) and cloned. 105 lines: White 42, Black 63; Black has 7 roots (1.e4 1.d4 1.c4 1.Nf3 1.b3 1.f4 1.g3). Every player move has a `because` thought process; every opponent move has a `what_trying` description.
- Levels are prefix rules on node IDs (`queens_gambit_levels`, `modern_defense_levels`): White L1/L2 = QGD main line (5 moves each), L3 QGA, L4 Slav, L5 countergambits + `2...Nf6` + QGD side lines (3...c5/c6/Be7), L6 everything but 1...d5. Black L1-L3 = 1.e4 core / Austrian+Classical (`4.Nf3`) / every other `3.Nc3 d6` setup; L4 = all other 1.e4 lines; L5 = 1.d4; L6 = flank openings (1.c4, 1.Nf3, 1.b3, 1.f4, 1.g3). A new move lands in the first level that claims it.
- `trainer.rs`: Pure engine logic: disjoint levels (a move belongs to the first level that claims it), streak-based mastery (3 consecutive correct answers with no hint and no miss on that move; a hinted or missed move never earns credit, tracked by `Attempt`), unlock gating (>=90% mastered in a level, transitive across all prior levels: level `n` is unlocked iff every level `0..n` is complete; a drop in an earlier level re-locks subsequent levels; a locked level neither credits nor penalises: `Attempt::{hint,wrong,correct}_gated(.., creditable)` leave the streak and missed flag untouched, `Progress::record_uncredited_correct` only bumps the accuracy counters), `choose_opponent_branch` (the drill's opponent reply: among branches holding unmastered nodes of an unlocked level, the active level first, then weak nodes of earlier unlocked levels, weighted toward the lowest streaks, random tie-break, no branch starved; a re-locked level's branches are never chosen over a drillable one), castling input helpers (shakmaty reports castling as king square -> **rook** square, so the drill accepts king -> g/c file or king -> rook), and `drill_level_for_line` / `first_line_for_level` (Study -> Drill links). The drill stops before a move that is not offered (`is_node_offered`: a later level, or a level that is locked right now) so locked levels earn no credit and lose nothing; `level_just_completed` makes the "Level N complete" banner fire only for the level being drilled. The `*_in(levels, ..)` helpers (`is_level_unlocked_in`, `is_node_creditable_in`) take the drill's cached level list instead of rebuilding the tree. `save_progress` returns false when localStorage refuses; the drill then shows a small non-blocking note. Progress JSON uses `#[serde(default)]`: missing or unknown fields (e.g. the old `active_level_*`) still load.
- `trainer_view.rs`: UI components for Learn home cards on setup screen (`LearnHomeCards`), interactive drill board (`TrainerDrillScreen`), and study walkthrough (`TrainerStudyScreen`).
  - The drill's 64 squares are created once and styled reactively, so keyboard focus survives a move (Enter/Space play a square). The grid style must keep the literal `grid-template-columns:repeat(8,` and each square must be a direct child `div` (the e2e `boardCell` helper relies on both). Squares are >= 44px; below ~375px wide the board scrolls sideways.
  - Opponent auto-play keeps the double-move guards (generation counter checked after the `TimeoutFuture`, plus a `turn() == color` re-check). Never remove them. It also checks an `alive` flag cleared in `on_cleanup` (and reads the generation with `try_get_untracked`), so leaving the drill with an opponent move pending never touches disposed signals (that used to panic in wasm).
  - The drill's auto-play delay is 450 ms and there is NO async lookup after it (no Explorer HTTP in the trainer), so there is exactly one `await` (the `TimeoutFuture`) and one guard point after it. Do not add a second `await` (the second guard from the free-play notes only applies to `lookup_explorer`); if one is ever added, re-check `alive`, the generation and `turn() == color` after it.
  - One reply per position: the Learn home shows `ONE_REPLY_NOTE` ("One reply per position. If your opponent leaves the book (e.g. Grunfeld, Benko), the drill ends and shows what to do next in free practice.") and `FREE_PRACTICE_POINTER` ("Pick this opening in Free practice to play past the book."). The drill ends with `off_book_message` (names the opponent move that has no reply) or `off_book_after_player_move` (the book stops after the player's last move); both point to the Setup section "Free practice". The drill only plays book moves, so these show when the book itself ends, not when a real opponent deviates.
  - A hint (or a miss) on an already mastered move resets its streak to 0 (owner decision), so the percent and a level unlock can drop. `HINT_RESETS_NOTE` ("A hint resets that move: ...") is shown under the progress bars on the Learn cards and in the drill; `test_hint_or_miss_on_a_mastered_move_resets_it_and_can_relock` pins it.
  - Feedback hold: when a banner is showing, the opponent reply (which clears it) waits `opponent_delay_ms(true)` = 1050 ms (`FEEDBACK_HOLD_MS` 1000 + margin) instead of 450 ms; still one `await` and one guard point. A wrong move/hint banner is only replaced by newer feedback.
  - Correct-move explanation hold (round 4): `GOOD_FEEDBACK_HOLD_MS = 7500` then a `FEEDBACK_FADE_MS = 600` opacity fade (`.sc-fade[data-fading]` in `TRAINER_CSS`, instant under `prefers-reduced-motion`), then the text is removed; `good_feedback_phase` is the pure timing helper, `show_good_feedback` (drill and pool) owns the timer task (its own two awaits, separate from the opponent task) and re-checks `alive`, a generation counter and that the text is still its own. The opponent reply is NOT delayed by it (`opponent_delay_ms(true)` stays 1050 ms) and no longer clears a correct explanation (it still clears a wrong/hint banner). The reserved banner slot never changes height. E2E: `feedback-fade.spec.ts` (page.clock).
  - Feedback banners: two persistent, separate live regions (`role="status"` for a correct move, `role="alert"` for a wrong move/hint) that only swap their text, never nested inside another live region; the feedback is cleared when the opponent's move is played. If an opponent book move cannot be applied, the drill stops with a message and a "Back to Learn" button.
  - Both colour cards come from one `rep_card` function. Level count is `levels.len()`, not a literal.
- `examples/dump_repertoire.rs`: `cargo run --example dump_repertoire > .agents/repertoire-lines.md` prints every line, every `because`/`what_trying` text and the levels.
- Persistence: Stored as a serde_json string (serde was already a dependency) in localStorage under key `'simple-chess.progress.v1'`. Deserialization gracefully falls back to empty defaults on missing or corrupt data.
- **Lines to double-check on the Lichess explorer**:
  - *Not independently verified*: Modern Defense `4.Be3 a6 5.Qd2 Nd7 6.O-O-O b5` (150 Attack) and `4.Bc4 Nf6 5.Qe2 O-O` (vs 6.e5).
  - *Web-confirmed* (Wikipedia, Chess.com, 365chess): Albin Counter-Gambit `5.g3 Be6 6.Nbd2 Qd7 7.Bg2` and Pirc Classical `6...c6`.

---

## Random pool (`pool.rs` + `pool_view.rs`)

- Learn home button "🎲 Random pool" (`AppPhase::Pool`, `on_start_pool` through `SetupScreen` -> `LearnHomeCards`). One screen with three stages: setup (side White/Black/Both, `#pool-size` number input + presets 5/10/20/All, "▶ Start pool"), playing, finished ("New pool" / "Back").
- The pool unit is a whole opening LINE (`PoolItem { color, line }`, `line` = index in `extract_lines`; id `W01..`/`B01..` via `RepertoireLine::id`, drill hash via `RepertoireLine::hash`). `pool.rs` is pure and takes an injected `rng(n) -> index`. `collection(side)` = every line of the chosen repertoire(s), locked levels included. `sample` is a partial Fisher-Yates (no replacement, size clamped by `clamp_size`). `Pool::next` starts a run and never repeats the last line unless one is left.
- A turn = a RUN: the player plays the whole line from the start position (their colour at the bottom; the opponent's replies are the line's book moves, auto-played). A run is CLEAN when no wrong move and no hint happened in it. `finish_run` -> `RunResult::{Clean(streak), Removed, NotClean}`: a line leaves the pool after `POOL_STREAK` (3) clean runs in a row. `miss()` / `use_hint()` set the streak to 0 at once and spoil the run, but the run is still played to the end (the book move and its `because` are shown); a not-clean run counts once. `clean`/`not_clean` count finished runs; `hardest(n)` lists lines with more than 3 runs.
- Session state is in memory only: it never touches `simple-chess.progress.v1` (Learn progress).
- `pool_view.rs` keeps the line's nodes + a `pos` index (no Effect). The opponent's reply is scheduled by `step()` after the run starts and after each player move: exactly ONE `await` (the `TimeoutFuture`, 450 ms, or `opponent_delay_ms(true)` = 1050 ms while a banner is up), then guards: `alive` flag, generation via `try_get_untracked`, `pos == i`, `turn() != player`. Never remove them. Input is ignored when `expected` (the player's book node) is `None`. The run end shows `pool-run-result` (inside the existing `role=status` region) and enables "Next line ▶" / "See results ▶" (no timer ends a run). Status block `min-height:7.4rem`, banner slot `height:9rem`; no scroll calls.
- Test hooks: `data-testid` `pool-board` (`data-book="e2-e4"` = the player's book move now, empty on the opponent's turn and after the line; `data-side="white|black"`), `pool-left` ("14 lines left of 20"), `pool-counts` ("Clean 3 · Not clean 1"), `pool-dot` (`data-filled`), `pool-streak`, `pool-line-id` (`Line W05 · #K7Q2M`), `pool-prompt`, `pool-run-result`, `pool-summary`, `pool-hardest`. E2E: `e2e/tests/pool.spec.ts` (a whole run takes a few seconds; use `waitForTurnOrEnd`).
- The trainer palette, `btn_style`, `piece_glyph`, `display_order` etc. in `trainer_view.rs` are `pub(crate)` so the pool screen reuses them.

## Level picker on the Learn cards

- **Current level + dropdown (round 4)**: each card shows only the current level (`data-testid="current-level"`, the level "Continue Drill" uses) and a disclosure button `data-testid="all-levels-toggle"` ("All levels (N)", `aria-expanded`/`aria-controls`, collapsed by default; the signal lives outside the card's reactive closure so the choice survives progress updates). Expanded, the `<ul>` holds every `level-row` as before. E2E: `expandLevels(page)` in `helpers.ts` before reading `level-row`s.

- Each card lists every level (`data-testid="level-row"`, `data-level`, `data-state` = `open|full|locked`) with `level-counts` "N of M moves mastered · K left to 100%" (`level_counts_text`, `level_left_text`). Unlocked rows have "Drill this level" (`DrillMode::Level`) and, below 100%, "Finish this level" (`DrillMode::Finish`: same drill plus a "Level N is at 100%" banner, `level_just_full`). A fully mastered level is offered as review. Locked rows: disabled button, `title` = `LOCKED_LEVEL_NOTE` (free quiz is in Random pool). The 90% unlock rule and "Continue Drill" (`DrillMode::Continue`) are unchanged.
- `on_start_drill` is `(Color, level_idx, DrillMode)`; `AppPhase::TrainerDrill { color, level_idx, mode }`. In a focused mode the drill uses `choose_focused_branch` (branches with unmastered moves of THAT level first; review rotates over branches holding the level; other levels' weak moves are not chased), everything else (`is_node_offered`, gating, guards) is as in Continue.

---

## Guided Tutorial (`tutorial_view.rs`)

- Phone rules: the card is `position:fixed` and pinned inside the viewport (width `100vw - 1.2rem - safe-area insets`, max 30rem; `max-height:48vh`, `100vh - 1.2rem` and tighter padding under 500px tall), text >= 0.9rem (count line 0.8rem), buttons >= 44px, safe-area bottom/top offsets. `card_at_top` puts the card at the bottom for a tall target that starts near the top (landscape), so the target's heading stays visible. The target is scrolled into view before the ring is drawn. E2E: "Tour on a phone" tests at 375x800, 390x844, 360x740, 844x390.

- A plain click-through: 6 steps (purpose, openings, request, Learn as White, progress and levels, ready), each at most two short sentences (unit-tested). The card has only Back / Next (Done on the last step) and a small "Skip tour" link. No step asks the user to click anything in the app.
- Never auto-starts: a first visit shows no overlay and the page is not `inert`. The tour is an option under "❓ How it works" (`data-tour="how-it-works"`, `aria-expanded`/`aria-controls="sc-howto-panel"`): the button toggles an inline panel (`data-testid="howto-panel"`, `role=region`, `HOW_IT_WORKS_LINES` summary, "Start the guided tour" button `data-testid="start-tour"`, `START_TOUR_LABEL`) in `setup.rs`; Escape closes the panel and focuses the button; starting the tour closes the panel. No localStorage flag any more (`simple-chess.tutorial.v1` is unused).
- `TutorialCtl` (Copy; signals `active`, `step`) is provided as context by `App`. `App` wraps the phase view in `<div inert=...>` while the tour is active, so the page behind the card cannot be clicked or focused. The overlay itself sits outside that wrapper.
- Targets are found by `data-tour` attributes (`title`, `packs`, `request`, `learn-white`, `progress-white`, `how-it-works`); do not rename them without updating `STEPS` and `e2e/tests/tutorial.spec.ts`. `TutorialOverlay` polls the target's geometry every 60 ms and draws one thin soft outline (`.sc-tour-ring`, 2px, no animation, no dim backdrop) plus `.sc-tour-card`. `prefers-reduced-motion` turns the ring's position transition off. Escape closes, Tab cycles inside the card, focus returns to "How it works".
- E2E: no fixture is needed (nothing auto-starts); `tutorial.spec.ts` `open(page)` goes How it works -> Start the guided tour, `load(page)` does not start it. The suite needs a build with a dummy `FORMSPREE_ENDPOINT` (e.g. `http://127.0.0.1:9/f/tour-test trunk build --release`) so the request button exists.

---

## Look and feel (restyle)

- ONE typeface: `board::FONT` (`'Courier New', monospace`). `App` injects `html,body{font-family:FONT} button,input,select,textarea{font-family:inherit}`, so no control falls back to the browser default (that was the "all the font changed" bug on the Learn cards and drill). Never hard-code another font-family; no new typefaces.
- Few boxes: sections are separated by spacing and 1px `BORDER` dividers, not frames. Cards (pack cards, the two Learn cards, move list, header bar, status bar) keep one thin border; nothing sits in a bordered parent. Square corners everywhere (no `border-radius`, except round dots).
- Trainer buttons use `trainer_view::btn_style(primary)` (same family as "Start Opening": uppercase, 0.85rem, 44px tall). "Why this move" and "Opening ideas" are plain divider-topped sections below the board controls, so the board stays near the top of the game screen.

---

## Project Architecture

```
game.rs (pure logic, no UI)
  ↑ called by
board.rs (Leptos UI component)
  ↑ mounted by
app.rs (phase manager: Setup ↔ Game ↔ TrainerDrill ↔ TrainerStudy)

repertoire.rs (pure opening tree data & thoughts)
  ↑ used by
trainer.rs (streak-based mastery engine, opponent-branch chooser, curriculum logic)
  ↑ rendered through
trainer_view.rs (Learn cards, Drill screen, Study walkthrough)

theory.rs (pure opening theory content)
  ↑ shown through
theory_view.rs (Why card, Opening ideas, post-book advice; used by board.rs)

lines.rs (the ONE lines table: fetch lines.tsv, parse, check)
  ↑ viewed by
openings.rs (OpeningEntry view of a dataset row + PGN parsing)
  ↑ used by
setup.rs (opening selector UI + curated request form)
  ↑ called back from
app.rs
```

- Keep game.rs free of any UI imports. Tests run natively against it.
- All signals live in the component that owns them. Pass callbacks down with `impl Fn(...) + 'static`.

---

## Line comparison (`examples/compare_lines.rs`)

`cargo run --example compare_lines -- --write` writes `.agents/line-compare.md` and exits 1 on a real contradiction: (a) same position + move with different text inside Learn, (b) free-play lines that follow a Learn line and leave it on the learner's move (listed as alternatives), free-play annotations (`theory.rs`) whose text differs from Learn's for the same position in ANY move order, (c) duplicate and transposed lines. `theory::merged_annotations` is position-keyed (transposition-aware), so Learn's text wins for every move order. The Why card adds "Learn plays X here; Y is an alternative." (`theory::learn_move_at`, `theory_view::learn_note`) when the learner's own move differs from Learn at that position. `cargo run --example audit_theory` ends each family with "N differing (must be 0)".
