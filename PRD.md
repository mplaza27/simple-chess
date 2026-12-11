# Simple Chess — Product Requirements Document

## 1. Goal
Build a high-performance web-based chess app using Leptos 0.7 (Frontend) and
Shakmaty (Logic). The project is organized to separate "Game Rules" from "UI
Rendering."

The primary use-case is **adaptive opening training**: the user picks a side,
a named opening, and a difficulty level (800–2500), then plays through it move
by move. The computer uses real game data from the **Lichess Opening Explorer
API** to simulate realistic opponents — playing common alternatives at
frequencies matching actual games at the selected rating band. Below 1600,
extra randomness makes the opponent less predictable. The result is a training
tool that feels like practicing against a real player, not memorizing a fixed
line.

---

## 2. Tech Stack

| Concern       | Tool / Crate                                      |
|---------------|---------------------------------------------------|
| Language      | Rust (latest stable)                              |
| Frontend      | Leptos 0.7 — CSR (pure WASM, no server)           |
| Chess Logic   | shakmaty v0.30+ (move gen, check, SAN parsing)    |
| Opening Data  | lichess-org/chess-openings TSV dataset (runtime-fetched) |
| Async timers  | gloo-timers v0.3 (computer move delay)            |
| Build tool    | Trunk (WASM bundler)                              |
| Styling       | Inline CSS — retro warm brown palette             |
| Move frequency data | Lichess Opening Explorer API (runtime, free, no auth) |
| JSON parsing  | serde + serde_json (WASM-only, for API responses + cache) |
| Browser storage | gloo-storage (localStorage for explorer cache + bookmarks) |
| HTTP fetch    | gloo-net v0.6 (already present — reuse for Explorer API) |

---

## 3. Core Logic Requirements

- Maintain a reactive chess position using `RwSignal<GameState>`.
- Validate all moves via `shakmaty::Position` (self-checks auto-rejected).
- Support: piece movement, captures, castling, en passant, pawn promotion (auto-queen).
- Detect Checkmate and Stalemate reactively after every move.
- Parse chess openings from embedded lichess TSV data (eco, name, PGN columns).
- Convert PGN algebraic notation into concrete `(Square, Square)` move pairs using
  `shakmaty::san::San::to_move()`.
- Expose `GameState::to_fen()` for Explorer API queries (delegates to shakmaty's FEN support).
- Weighted random move selection given Explorer frequency data.

---

## 4. Application Phases

### Phase A — Setup Screen
Shown on first load and after "Back to Setup" is pressed.

1. **Side selector**: White | Black toggle buttons.
   - Determines which side the human controls and sets board orientation.
2. **Available Opening Packs**: four curated packs defined in `src/families.rs` (single source of truth with `Category` taxonomy: `VsE4`, `VsD4`, `Versatile`, `WhiteRepertoire`), shown as a hierarchy grouped by what the player faces:
   - Both lists sit under the section heading **Free practice** (opening picker; the Learn trainer is above it).
   - **Your priorities** row (`priority: true`): Queen's Gambit (White), Modern Defense (Black), Pirc Defense (Black), King's Indian Defense (Black).
   - **Browse by what you face**: four collapsible sections with counts, expanded when they hold a featured pack: Play as White (Queen's Gambit), Defend vs 1.e4 (Pirc Defense), Defend vs 1.d4 (King's Indian Defense), Versatile (Modern Defense).
   - Click a card to select; "▶ Start Opening" becomes enabled (a sticky bottom bar on phones).
   - Each pack randomly picks a variation from the matching dataset subset on game start.
3. **Action buttons**:
   - **▶ Start Opening** — begins a game with the selected pack/opening and side.
   - **Free Play** — begins a standard free game (no opening guidance, always enabled).
4. **Rating slider** (800–2500): configures opponent difficulty. Default 1600.
5. **Request an Opening** section (replaces the full dataset browser):
   - Search box: hidden until user types ≥ 1 character.
   - Autocomplete against a curated list of opening groups (6 playable packs from `families()` + 5 requestable openings).
   - Available packs show "★ Available" — clicking one selects the pack.
   - Unavailable openings show "Not yet available" — clicking shows a request panel.
   - "📩 Request something else" row → free-text request panel.
   - Rate-limited: max 2 requests per user per week (localStorage timestamps).
   - Global queue: developer manually closes requests by setting `REQUESTS_OPEN = false`.
   - Submissions POSTed to Formspree endpoint → email notification to developer.
   - No requester email required.

### Phase B — Game Screen
Shown after the user starts a game.

1. **Board**: 8×8 CSS grid with Unicode chess pieces.
   - White's perspective: rank 8 at top, file `a` on left.
   - Black's perspective: rank 1 at top, file `h` on left (board flipped).
2. **Opening header** (opening mode only): ECO code + opening name + move counter
   e.g. `"C60 Ruy Lopez — Move 2 of 5"`.
3. **Status bar**: current player, check warnings, game-over messages,
   deviation notice.
4. **Interactivity**: click-to-select → green-dot highlights → click-to-move.
5. **Hint button** (opening mode only): two-click progressive reveal — click 1 =
   piece to move (violet), click 2 = destination (light violet), click 3 = hide.
   Disabled after deviation.
6. **Back to Setup** button: returns to the setup screen.
7. **Training mode toggle**: Drill (must play book move, revert on wrong) /
   Practice (free play with post-move feedback).
8. **Rating display**: shows current difficulty setting in the opening header area.

---

## 5. Opening Training Logic

### Data source
`assets/lines/lines.tsv` — the ONE lines table: the lichess-org/chess-openings dataset plus the
Learn lines, fetched at runtime via one `gloo-net` HTTP request. 12 columns (`id`, `source`, `side`,
`eco`, `name`, `moves`, `pack`, `final_fen`, `eval_cp`, `is_hidden`, `hidden_reason`, `hash`),
documented in `assets/lines/README.md`.

### Parsing flow
1. At app start: `lines.tsv` is fetched asynchronously from `dist/lines/`.
   A loading screen is shown while fetching. The visible dataset rows become
   `OpeningEntry { eco, name, pgn }` (cheap string splitting, no chess logic).
2. At game start: the selected entry's PGN is parsed into
   `Vec<OpeningMove { from, to, promotion }>` by replaying moves through
   shakmaty's SAN parser. Fails gracefully (opening skipped) if PGN is invalid.

### Auto-play (computer's side)
- A reactive `Effect` watches `game` and `opening_move_idx`.
- When the game is in progress and it is the computer's turn with opening moves
  remaining, it schedules a 500 ms delayed move via `gloo_timers::TimeoutFuture`.
- After the delay the next opening move is applied and `opening_move_idx` incremented.

### Human's turn
- If the human's move matches `opening.moves[opening_move_idx]`, `opening_move_idx`
  is incremented. Play continues.
- If the human plays a different (but legal) move, `deviated = true`. The opening
  status shows "You deviated — free play from here." The computer stops auto-playing.
- If `opening_move_idx` reaches `opening.moves.len()`, the opening is complete.
  Status shows "Opening complete! Continue in free play."

### Hint
Pressing **Hint** sets `hint_active = true`. The board highlights:
- The piece to move: purple square.
- Its destination: lighter purple square.
Pressing Hint again hides the hint.

---

## 6. UI / Visual Requirements

- **Color palette**: retro warm-brown (LIGHT_SQ `#f0d9b5`, DARK_SQ `#b58863`,
  background `#1a0e0a`, accent `#c9a96e`).
- **Piece style**: Unicode glyphs — white outline (♔♕…), black filled (♚♛…).
- **Highlights**:
  - Selected piece square: yellow `#f6f669`
  - Reachable empty squares: green dot (rgba(0,128,0,0.5))
  - Reachable capture squares: green ring
  - King in check: red `#e63946`
  - Hint from-square: violet `#7b61ff`
  - Hint to-square: light violet `#a599ff`
- **Board labels**: rank numbers (1–8) on left, file letters (a–h) on bottom.
  Labels flip with board orientation.
- **Responsive**: squares sized `min(10vw, 64px)`.

---

## 9. Lichess Explorer API Integration

- **Endpoint**: `https://explorer.lichess.ovh/lichess?fen={FEN}&ratings={band}&speeds=rapid,classical`
- **Response**: `{ white, draws, black, moves: [{ uci, san, white, draws, black, averageRating }] }`
- **Rate limit**: sequential requests only, no auth, free
- **Hybrid seeded cache**:
  - Bundled JSON starter pack: top 50 openings, 6 ply deep (~200-400KB)
  - localStorage cache keyed by `"{FEN}|{rating_band}"`
  - Lookup order: localStorage → bundled → live API
  - API results written to localStorage on receipt (cache grows as user plays)
- **New module**: `explorer.rs`
- **New types**: `ExplorerMove`, `ExplorerResponse`, `ExplorerCache`

---

## 10. Rating Slider

- Range 800–2500 on setup screen, default 1600
- API band mapping: 800-1599 → 1600 band + randomness, 1600-1799 → 1600,
  1800-1999 → 1800, 2000-2199 → 2000, 2200-2499 → 2200, 2500 → 2500
- Sub-1600 randomness model: probability of picking a non-top move =
  `(1600 - selected) / 800`
- Passed from setup screen through app.rs to board.rs

---

## 11. Training Modes

- **Drill mode**: check book move *before* applying to game state. Wrong move →
  board unchanged, correct squares highlighted, "Try again" message.
- **Practice mode**: any legal move accepted. Post-move feedback:
  "You played {move}. Book move was {book_move}."
- Toggle on game screen, switchable mid-game
- Signal: `training_mode: RwSignal<TrainingMode>` (Drill | Practice)

---

## 12. Two-Click Hints

- Replace `hint_active: bool` with `hint_stage` enum:
  Hidden → SourceOnly → SourceAndTarget → Hidden
- SourceOnly: violet highlight on piece square only
- SourceAndTarget: also light violet on destination
- Disabled when deviated or opening complete
- Button label updates to reflect state

---

## 13. Opponent Variation

- Opponent uses Lichess Explorer frequency data for weighted random move selection
- Weight = total games (white + draws + black) for each candidate move
- May play common alternatives instead of exact book move
- Status: "Opponent played a common alternative: {SAN}. Free play from here."
- Falls back to deterministic book move if no Explorer data available

---

## 14. Black-Side Training

- Heuristic: openings with "Defense" in name, or where Black defines the system,
  tagged as Black-response
- When Black selected: sort Black-response openings to top of list
- Add "Black openings only" filter checkbox

---

## 16. Opening Pack Hierarchy + Curated Request System

### Available Packs (playable)
Four curated pack entries defined in `src/families.rs` (the single source of truth for names, colors, blurbs, `GroupKey`, `Category` taxonomy, and matching filters).

**Featured packs, shown in "Your priorities" (`priority: true`)**:
- **Queen's Gambit Pack** (White, `WhiteRepertoire`): matches `name.starts_with("Queen's Gambit")`, `name.starts_with("Slav Defense")`, or `name.starts_with("Semi-Slav Defense")`.
- **Modern Defense Pack** (Black, `Versatile`): matches `name.starts_with("Modern Defense")` only (covers lines vs 1.e4, 1.d4, 1.c4, 1.Nf3).
- **Pirc Defense Pack** (Black, `VsE4`): matches `name.starts_with("Pirc Defense")`.
- **King's Indian Defense Pack** (Black, `VsD4`): matches `name.starts_with("King's Indian Defense")`.

**Removed packs**: Italian Game (P5) and Caro-Kann Defense (P6) had no Learn lines and no transposition link to the Learn repertoires (audit: `cargo run --example pack_audit`), so they are requestable only. Their dataset rows stay in `lines.tsv`; their pack IDs are never reused.

**Hidden lines**: rows of `assets/lines/lines.tsv` with `is_hidden=1` and a `hidden_reason` are dataset lines free play never offers (Stockfish-evaluated: unsound, dubious, contradicting Learn, too short). See `.agents/eval-report.md` and CLAUDE.md.

### Curated Search / Request List
Shown as autocomplete dropdown when user types ≥ 1 character:
- Available packs (derived directly from `families()`): Queen's Gambit, Modern Defense, Pirc Defense, King's Indian Defense.
- Requestable openings: Sicilian Defense, Ruy Lopez, French Defense, Nimzo-Indian Defense, London System, Italian Game, Caro-Kann Defense (the last two were packs once).

### Request System
- `FORMSPREE_ENDPOINT: &str` — fill in after registering at formspree.io
- `REQUESTS_OPEN: bool` — set `false` and rebuild to close the queue
- `MAX_REQUESTS_PER_WEEK: usize = 2` — per-user localStorage rolling window limit
- `SelectedEntry` enum: `Group(GroupKey) | Request(String)` (removed `Single(OpeningEntry)`)
- Rate limit state stored in `localStorage["chess_opening_requests"]` as `Vec<f64>` (JS timestamps)
- Formspree POST: `gloo_net::http::Request` (already a WASM dep) — cfg-gated with native no-op fallback

---

## 7. Success Criteria

### Already met (Phase 1 — Basic Chess)
- [x] Board renders with all 32 pieces in correct starting squares.
- [x] Clicking a piece highlights its legal moves (validated by shakmaty).
- [x] Self-check moves are rejected automatically.
- [x] Checkmate and Stalemate are detected and displayed.
- [x] No `unwrap()` calls — all failure paths use `Option`/`Result`.

### Already met (Phase 2 — Opening Trainer)
- [x] Setup screen allows choosing White or Black.
- [x] Board orientation flips when playing as Black.
- [x] Opening list loads all entries from the lichess dataset and is searchable.
- [x] Starting with an opening auto-plays the computer's side at each turn.
- [x] Hint button highlights the human's correct next move in the opening.
- [x] Deviation from opening is detected and reported in the status bar.
- [x] Opening complete message shown when all opening moves are exhausted.
- [x] "Back to Setup" resets the game and returns to the setup screen.

### Already met (Phase 3 — Performance)
- [x] Setup screen renders in < 500 ms on first load (max 50 rows shown initially).
- [x] Searching with 2+ characters shows up to 100 filtered results.
- [x] TSV opening data is NOT embedded in the WASM binary (fetched at runtime).
- [x] A loading indicator is shown while the TSV files are being fetched.
- [x] WASM binary size is reduced by ~370 KB vs Phase 2.
- [x] `gloo-net` is added to `Cargo.toml` for HTTP fetching.
- [x] `index.html` uses `data-trunk rel="copy-dir"` to copy TSV files to `dist/`.

### Phase 4 criteria — Explorer API + Rating + Opponent Variation
- [x] `to_fen()` returns valid FEN for any position
- [x] `explorer.rs` fetches from Lichess Explorer API
- [x] Responses cached in localStorage by (FEN, rating_band)
- [x] Bundled starter pack provides instant data for top 50 openings
- [x] Rating slider (800-2500) on setup screen, default 1600
- [x] Sub-1600 injects randomness into 1600-band data
- [x] Opponent plays weighted-random moves from Explorer data
- [x] App works offline with cached/bundled data (no crash without network)
- [x] All API requests sequential

### Phase 5 criteria — Featured Packs + Two-Click Hints + Undo (COMPLETE)
- [x] Four featured opening packs in a "Your priorities" row at the top of the setup screen with ★
- [x] Queen's Gambit pack: randomly picks any QG variation (QGD, QGA, Slav, Semi-Slav, Exchange, Tarrasch) each game
- [x] Modern Defense pack: randomly picks from all Modern Defense lines (vs 1.e4/1.d4/1.c4/1.Nf3) with frequency weighting
- [x] Italian Game and Caro-Kann packs: removed (requestable only), see "Removed packs"
- [x] Hint cycles 3 states: Off → Piece (from-square, dark violet) → Move (from+to, bright violet) → Off
- [x] ↩ Undo button with history stack + generation counter (cancels stale async tasks)
- [x] Action buttons moved above opening list
- [x] Hint/double-move bugs fixed (dual guards after each await in auto-play)
- [x] 36 Rust unit tests + 52 Playwright E2E tests

### Phase 8 criteria — Curated Opening Packs + Request System
- [ ] Remove 3,600+ opening browser from setup screen
- [ ] Search box hidden until ≥ 1 character typed (no default browse list)
- [ ] Autocomplete against curated list of 10 opening groups
- [ ] Available groups (QG, MD, Pirc, KID): clicking selects the featured pack
- [ ] Unavailable groups: clicking shows request panel with rate limit info
- [ ] "📩 Request something else" opens free-text request panel
- [ ] localStorage rate limit: 2 requests per user per 7-day rolling window
- [ ] Global queue control: `REQUESTS_OPEN: bool` constant (rebuild to toggle)
- [ ] Formspree POST on submission → email notification to developer
- [ ] Success/error/rate-limit/queue-closed status messages shown in UI
- [ ] Playwright E2E tests updated for new request UI

### Phase 6 criteria — Training Modes (future)
- [ ] Drill/Practice toggle on game screen
- [ ] Drill: wrong move doesn't change board, shows correct move highlighted
- [ ] Practice: free play with post-move feedback ("You played X. Book move was Y.")
- [ ] Toggle switchable mid-game

---

## 8. File Structure

```
simple-chess/
├── Cargo.toml
├── index.html
├── README.md
├── PRD.md
├── CLAUDE.md         Project-specific coding notes and known gotchas
├── serve.py          Gzip-capable static file server (trunk lacks compression)
├── assets/
│   ├── lines/
│   │   ├── lines.tsv   (the ONE lines table — served at runtime, NOT embedded in WASM)
│   │   └── README.md   (column reference)
│   └── explorer_cache.json   Bundled starter-pack data
└── src/
    ├── main.rs       WASM entry point
    ├── lib.rs        Module declarations
    ├── game.rs       Chess rules (shakmaty wrapper)
    ├── openings.rs   Opening data — OpeningEntry view + PGN→moves (data: lines.rs)
    ├── setup.rs      Setup screen component
    ├── board.rs      Game board component
    ├── explorer.rs   Lichess Explorer API client + cache
    ├── repertoire.rs Repertoire trees (Queen's Gambit, Modern Defense)
    ├── trainer.rs    Levels, mastery, opponent-branch chooser, castling input
    ├── trainer_view.rs  Learn cards, drill screen, study screen
    └── app.rs        Root component + phase management
```

---

## 17. Repertoire Trainer ("Learn" Mode)

- Master ONE opening for White (Queen's Gambit) and ONE for Black (Modern Defense).
- **Levels**: six levels per repertoire. Levels are disjoint: a player move belongs to the first level that claims it. Unlocking is transitive: level `n` is unlocked only while EVERY earlier level (`1..n-1`) has >= 90% of its moves mastered. If an earlier level drops below 90% (a hint or miss resets a move), all later levels lock again. A locked level neither credits nor penalises: a correct move, a hint or a miss on one of its moves leaves its streak unchanged, and the drill does not offer its moves.
- **Mastery**: a move is mastered after 3 consecutive correct answers with no hint and no miss on that move. A wrong move or a hint resets the streak to 0, and the correct move played after a hint or a miss earns no credit. Repetition is streak-based only: there is no time-based scheduling.
- **Thought process**: every player move has a `because` explanation; every opponent move has a `what_trying` description.
- **Drill**: interactive board. The opponent's reply is chosen among the branches that hold unmastered moves of an unlocked level (the active level first, then weak moves left behind in earlier unlocked levels), weighted toward the lowest streaks with a random tie-break; no branch is starved, and a re-locked level's branches are never chosen over a drillable one. The drill stops before a move that belongs to a later level or to a level that is locked right now (it says so), so locked levels earn no credit and lose nothing. The "Level N complete" banner fires only for the level being drilled, on the move that completes it. If the browser refuses to store the progress, a small non-blocking note says so. Wrong moves snap back and show a hint. The Hint button works only on the player's turn. Castling is entered by clicking the king and then the g/c-file square or the rook. Squares work from the keyboard (Enter / Space). When a level is complete (90%+ of its moves mastered) a banner offers "Next level" (the last level says it completes the repertoire). When the book ends (no opponent move, or no reply to the opponent's move) the drill ends (it names the opponent move that has no reply); it tells the user to go back to Setup and pick the opening in Free practice to play past the book. If an opponent book move cannot be applied, the drill stops with a message and a "Back to Learn" button.
- **Study**: move-by-move walkthrough of every line of one repertoire, with thought annotations. "Study Lines" on the home card opens the first line of the active level. "Start Drill" opens the drill at the studied line's level, never a locked one.
- **Persistence**: progress is stored in localStorage under `simple-chess.progress.v1`. Missing or unknown fields load as defaults; corrupt JSON falls back to an empty progress.
- **One reply per position** (shown on the Learn home): "One reply per position. If your opponent leaves the book (e.g. Grunfeld, Benko), the drill ends and shows what to do next in free practice." The Learn home adds "Pick this opening in Free practice to play past the book." and the drill's off-book messages end with the same sentence.
- **A hint resets that move** (owner decision): a hint or a miss on an already mastered move sets its streak back to 0, so the percent and level unlocks can drop. Shown as a note under the progress bars ("A hint resets that move: its streak goes back to 0, so the percent and level unlocks can drop.").
- **Not built**: time-based review scheduling, mastery dots per move, lines for every Black defence (e.g. Grünfeld, Benko, 3...c5 and 3...d5 sidelines are follow-ups).
