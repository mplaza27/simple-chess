# NEXT.md — Handoff Prompt for Fresh Session

## Project Overview

Rust/Leptos 0.7/WASM chess opening trainer. Pure client-side app — no backend
server. Uses shakmaty for chess logic, Unicode pieces, retro brown palette.

## How to Get Oriented

1. **Read `CLAUDE.md`** first — build commands, shakmaty API gotchas, Leptos
   patterns, request system design, Playwright test notes.
2. **Read `PRD.md`** — full requirements. Phase 6 (training modes) is the next
   thing to build.
3. **Skim the source** in dependency order:
   - `src/game.rs` — pure chess logic (shakmaty wrapper, no UI imports)
   - `src/explorer.rs` — Lichess Explorer API client + 3-tier cache
   - `src/openings.rs` — OpeningEntry view + PGN-to-moves parsing (`lines.rs` loads the table)
   - `src/board.rs` — game board Leptos component
   - `src/setup.rs` — setup screen: Learn trainer, then the "Free practice" section ("Your priorities" cards, collapsible sections per `Category`, request system UI; structure in `CLAUDE.md`)
   - `src/app.rs` — root component, phase management (Setup <-> Game)

## Current State (after Repertoire Trainer "Learn" Mode)

- **Repertoire Trainer (Learn mode) and Opening Trainer are implemented and covered by tests** (see `.agents/HANDOFF.md`).
  - **Repertoire Trainer ("Learn" mode)**:
    - `src/repertoire.rs`: Tree structures for White Queen's Gambit and Black Modern Defense. Every player move has a `because` thought process; every opponent reply has a `what_trying` description.
    - `src/trainer.rs`: Streak-based mastery (3 consecutive correct answers; a hinted or missed move earns no credit), disjoint curriculum levels with transitive unlock gating (>=90%), progress calculations, the opponent-branch chooser (`choose_opponent_branch`), castling input helpers, persistence via `simple-chess.progress.v1`.
    - `src/trainer_view.rs`: Learn cards on Setup screen, interactive Drill mode (auto-hint on a wrong move, Hint button only on the player's turn, keyboard-operable squares, level-complete banner at 90%+), and Study walkthrough mode. The home shows the note "One reply per position. If your opponent leaves the book (e.g. Grunfeld, Benko), the drill ends and shows what to do next in free practice." A hint or miss on a mastered move resets it (owner decision; note shown under the progress bars); the off-book messages point to the "Free practice" section.
    - **Lines to double-check on the Lichess explorer**:
      - *Not independently verified*: Modern Defense `4.Be3 a6 5.Qd2 Nd7 6.O-O-O b5` (150 Attack) and `4.Bc4 Nf6 5.Qe2 O-O` (vs 6.e5).
      - *Web-confirmed* (Wikipedia, Chess.com, 365chess): Albin Counter-Gambit `5.g3 Be6 6.Nbd2 Qd7 7.Bg2` and Pirc Classical `6...c6`.
  - Basic chess, opening trainer, performance, Explorer API, rating slider
  - 4 curated opening packs from `families.rs` (QG, MD, Pirc, KID; Italian Game and Caro-Kann were removed and are requestable), 3-state hint, ↩ Undo, generation counter
  - Double-move bug fixed (dual guards after each `await` in auto-play)
- **Guided tutorial** (`src/tutorial_view.rs`, see CLAUDE.md) auto-starts on first visit and re-opens from "How it works".
- **241 Playwright E2E tests pass** (214 + 27 in `tutorial.spec.ts`; built with a dummy `FORMSPREE_ENDPOINT`) (`cd e2e && npx playwright test`)
  - `trainer.spec.ts` (28 tests) — Learn home cards, drill with wrong move rejection + hint, Black flipped drill, level gating, transitive unlocking, percent rise + reload persistence, study mode, reset progress, castling in the drill (king target and rook click), Hint disabled on the opponent's turn, no credit after a hint or a miss, level-mastered banner + Next level, Study -> Drill level link, 44px squares at 390px, heading levels, keyboard play, the one-reply note, leaving the drill with a move pending (no page error), end-of-book message
  - `setup-screen.spec.ts` — priorities row, hierarchy sections, cards, selection, start per pack, slider, curated search, request UI, load failure, a11y, phone/desktop layout
  - `navigation.spec.ts` — transitions, headers, round-trips
  - `game-screen.spec.ts` — board, buttons, hint square highlights, drill/practice modes, after-book advice
  - `openings.spec.ts` — QG, MD, Pirc, KID move sequences, undo, deviation
  - `theory.spec.ts` — Why cards, opening ideas, after-book advice
- **134 Rust unit tests pass** (`PATH="$HOME/.cargo/bin:$PATH" cargo test`)
- **Python venv** at `venv/` (created with `--without-pip`; stdlib-only scripts)
- **App runs** at `localhost:8080` via `python3 serve.py`
- Build: `PATH="$PATH:$HOME/.cargo/bin" trunk build --release`

## What to Build Next

### PRD Section 11 — Training Modes
- **Drill mode**: check book move *before* applying to game state. Wrong move →
  board unchanged, correct squares highlighted, "Try again" message.
- **Practice mode**: any legal move accepted. Post-move feedback:
  "You played {move}. Book move was {book_move}."
- Toggle on game screen, switchable mid-game
- Signal: `training_mode: RwSignal<TrainingMode>` (Drill | Practice)

### Phase 6 criteria (from PRD)
- [ ] Drill/Practice toggle on game screen
- [ ] Drill: wrong move doesn't change board, shows correct move highlighted
- [ ] Practice: free play with post-move feedback ("You played X. Book move was Y.")
- [ ] Toggle switchable mid-game

## Key Architecture Notes

- **Lines loading still required**: `LocalResource::new(fetch_playable_entries)` (every visible dataset line of `lines.tsv`) populates
  `all_entries_sv` which `start_opening()` uses to pick random variation from any
  opening pack (QG, MD, Pirc, KID). The visible list was removed but
  data loading stays.
- **`SelectedEntry` enum**: `Group(GroupKey) | Request(String)`.
  `Single(OpeningEntry)` was removed in Phase 8.
- **Rate limit helpers** are cfg-gated: WASM uses `gloo_storage::LocalStorage` + `js_sys::Date::now()`;
  native builds return `MAX_REQUESTS_PER_WEEK` / no-op (so `cargo test` still compiles).
- **Formspree submit** is cfg-gated: WASM uses `gloo_net`; native returns `Ok(())`.
- **`GroupKey` enum** (in `src/families.rs`): `QueensGambit | ModernDefense | PircDefense | KingsIndian`.
  `random_index(n)`: WASM uses `js_sys::Math::random()`, native returns 0.
- **Explorer 3-tier cache**: localStorage → `assets/explorer_cache.json` → live API.
- **`HintState` enum**: `Off | Piece | Full`. Cycles on click. Reset on each human move.
- **Generation counter** (`RwSignal<u32>`): increment on Undo/New Game to cancel stale
  async computer-move tasks.

## Key Constants (Phase 8 — set after deploying)

```rust
// src/setup.rs — read at compile time from env var
const FORMSPREE_ENDPOINT: Option<&str> = option_env!("FORMSPREE_ENDPOINT");
const REQUESTS_OPEN: bool = true;       // flip to false + rebuild to close queue
const MAX_REQUESTS_PER_WEEK: usize = 2; // per-user rolling 7-day limit
```
Set the env var before building: `FORMSPREE_ENDPOINT=https://formspree.io/f/YOUR_ID trunk build --release`.
In GitHub Actions, it's read from `secrets.FORMSPREE_ENDPOINT`. When unset, the request form shows "closed".

## Build / Test / Verify

```bash
# Run Rust unit tests (native, fast)
~/.cargo/bin/cargo test

# Build WASM (source .env to set FORMSPREE_ENDPOINT)
source .env && PATH="$PATH:$HOME/.cargo/bin" trunk build --release

# Serve locally
python3 serve.py
# Then open http://localhost:8080

# Run Playwright E2E tests (requires server running)
cd e2e && npx playwright test
npx playwright show-report   # after failures
```

## Explorer Cache (background task, not urgent)

The bundled `assets/explorer_cache.json` has only ~30 entries. Run when Lichess
rate limit has reset (wait ~1 hour after last heavy use):
```bash
source venv/bin/activate
python3 scripts/fetch_explorer_cache.py
```
Script uses 1.5 s delay + exponential backoff (5 s → 10 s → 20 s → 40 s) on 429s.
Takes ~15–20 min for full 288 calls.
ponential backoff (5 s → 10 s → 20 s → 40 s) on 429s.
Takes ~15–20 min for full 288 calls.
