//! # board.rs — Game Board Component
//!
//! Renders the interactive 8×8 chess board and wires up all game interactivity:
//! - Board orientation (flipped for Black)
//! - Click-to-select / click-to-move with legal move highlights
//! - Computer auto-play through the opening line (with 500 ms delay)
//! - Training modes: Drill (wrong moves blocked) & Practice (free play with deviation feedback)
//! - Last-move highlight (warm gold)
//! - Move list in SAN notation with book line highlighted
//! - Captured pieces and material balance display
//! - Responsive layout with accessible tap targets and aria labels

use leptos::prelude::*;
use leptos::task::spawn_local;
use gloo_timers::future::TimeoutFuture;
use shakmaty::{Color, Role, Square};

use crate::game::{GameState, MoveRecord, Outcome, TrainingMode};
use crate::openings::{Opening, OpeningMove};

// ── Colour palette ─────────────────────────────────────────────────────────
const LIGHT_SQ:       &str = "#f0d9b5"; // cream — light squares
const DARK_SQ:        &str = "#b58863"; // warm brown — dark squares
const SELECTED:       &str = "#f6f669"; // yellow — selected piece
const CHECK_SQ:       &str = "#e63946"; // red — king in check
const HINT_FROM:      &str = "#7b61ff"; // violet — hint: piece to move
const HINT_TO:        &str = "#a599ff"; // light violet — hint: destination
const LAST_MOVE_FROM: &str = "#d9be8c"; // warm gold — last move origin
const LAST_MOVE_TO:   &str = "#e3caa1"; // warm gold — last move destination
const BORDER:         &str = "#6b3a2a";
const ACCENT:         &str = "#c9a96e";
const BG:             &str = "#1a0e0a";
const PANEL:          &str = "#2a1a12";
const BTN_BG:         &str = "#6b3a2a";
const TEXT:           &str = "#f0d9b5";

// ── Hint state ─────────────────────────────────────────────────────────────

/// Three-stage hint: Off → show piece to move → show full move.
#[derive(Clone, Copy, Debug, PartialEq)]
enum HintState {
    /// No hint active.
    Off,
    /// From-square highlighted only (which piece to move).
    Piece,
    /// Both from- and to-square highlighted (the full move).
    Full,
}

// ── Piece glyphs ───────────────────────────────────────────────────────────

fn piece_glyph(color: Color, role: Role) -> &'static str {
    match (color, role) {
        (Color::White, Role::King)   => "♔",
        (Color::White, Role::Queen)  => "♕",
        (Color::White, Role::Rook)   => "♖",
        (Color::White, Role::Bishop) => "♗",
        (Color::White, Role::Knight) => "♘",
        (Color::White, Role::Pawn)   => "♙",
        (Color::Black, Role::King)   => "♚",
        (Color::Black, Role::Queen)  => "♛",
        (Color::Black, Role::Rook)   => "♜",
        (Color::Black, Role::Bishop) => "♝",
        (Color::Black, Role::Knight) => "♞",
        (Color::Black, Role::Pawn)   => "♟",
    }
}

fn coords_to_sq(file: u8, rank: u8) -> Square {
    Square::from_coords(
        shakmaty::File::new(file.into()),
        shakmaty::Rank::new(rank.into()),
    )
}

fn sq_file_rank(sq: Square) -> (u8, u8) {
    let idx = sq as u8;
    (idx % 8, idx / 8)
}

// ── ChessBoard component ────────────────────────────────────────────────────

/// Main game board component.
///
/// ## Props
/// - `player_color`: which side the human controls. Determines board orientation
///   and which turns are auto-played.
/// - `opening`: if `Some`, the computer follows this line and hints/training modes are available.
///   If `None`, it's free play (no auto-play, no hints).
/// - `rating`: opponent rating level.
/// - `on_back`: called when the user clicks "Back to Setup."
/// - `on_new_game`: called when user clicks "New Game".
#[component]
pub fn ChessBoard(
    /// The human's color. White = standard orientation; Black = flipped board.
    player_color: Color,
    /// The selected opening line, or `None` for free play.
    opening: Option<Opening>,
    /// Opponent rating level (reserved for Explorer API use).
    #[allow(unused)]
    rating: u16,
    /// Callback fired when user wants to return to the setup screen.
    on_back: impl Fn() + 'static,
    /// Callback fired when user clicks "New Game" — app picks a new variation
    /// and re-mounts the board.
    on_new_game: impl Fn() + 'static,
) -> impl IntoView {

    // ── Signals ─────────────────────────────────────────────────────────────
    let game           = RwSignal::new(GameState::new());
    let selected       = RwSignal::new(Option::<Square>::None);
    let reachable      = RwSignal::new(Vec::<Square>::new());
    let status_msg     = RwSignal::new(initial_status(player_color, &opening, 0));

    // Training mode: Drill (default) or Practice.
    let training_mode  = RwSignal::new(TrainingMode::Drill);

    // How many opening moves have been applied so far (both sides combined).
    let op_move_idx    = RwSignal::new(0usize);

    // True once the human plays a move that isn't in the opening line.
    let deviated       = RwSignal::new(false);

    // "You left the book at move N: book was X" — shown (in both modes) for as
    // long as `deviated` is true. Cleared when undo restores a non-deviated state.
    let left_book      = RwSignal::new(Option::<String>::None);

    // Three-stage hint: Off → Piece (from-sq only) → Full (from+to).
    let hint_state     = RwSignal::new(HintState::Off);

    // Consecutive wrong-move attempts for the current book move in Drill mode.
    // 1st = silent reject, 2nd = highlight piece, 3rd+ = show full move.
    let wrong_attempts = RwSignal::new(0u32);

    // Moves played so far for move list and SAN display.
    let move_history   = RwSignal::new(Vec::<MoveRecord>::new());

    // Last move played (from, to) for highlight.
    let last_move      = RwSignal::new(Option::<(Square, Square)>::None);

    // History for undo: snapshots taken BEFORE each human move.
    // (GameState, op_move_idx, deviated, move_history, last_move, status_msg)
    let history = RwSignal::new(Vec::<(GameState, usize, bool, Vec<MoveRecord>, Option<(Square, Square)>, String)>::new());

    // Generation counter — incremented on undo/new-game to cancel stale
    // async computer-move tasks (avoids race when user undoes during 500ms delay).
    let generation = RwSignal::new(0u32);

    // Wrap the opening in a StoredValue so closures can access it without
    // fighting the borrow checker.
    let opening_sv = StoredValue::new(opening);

    // ── Board orientation ────────────────────────────────────────────────────
    // White perspective: rank 7 → rank 0 top-to-bottom, file 0 → file 7.
    // Black perspective: rank 0 → rank 7 top-to-bottom, file 7 → file 0.
    let ranks: Vec<u8> = if player_color == Color::White {
        (0u8..8).rev().collect()
    } else {
        (0u8..8).collect()
    };
    let files: Vec<u8> = if player_color == Color::White {
        (0u8..8).collect()
    } else {
        (0u8..8).rev().collect()
    };

    // ── Auto-play Effect ─────────────────────────────────────────────────────
    Effect::new(move |_| {
        let state = game.get();           // subscribe: re-run when game changes
        let idx   = op_move_idx.get();    // subscribe: re-run when idx changes
        let dev   = deviated.get();       // subscribe: stop watching after deviation

        // Guard: only auto-play when game is still going.
        if state.outcome() != Outcome::InProgress { return; }
        // Guard: don't auto-play on the human's turn.
        if state.turn() == player_color { return; }
        // Guard: stop auto-play after deviation (free play).
        if dev { return; }

        // Guard: only auto-play if we have an opening with moves remaining.
        let has_moves = opening_sv.with_value(|op| {
            op.as_ref().map(|o| idx < o.moves.len()).unwrap_or(false)
        });
        if !has_moves { return; }

        // Fetch the next book move before entering the async block.
        let next_mv: Option<OpeningMove> = opening_sv.with_value(|op| {
            op.as_ref().and_then(|o| o.moves.get(idx).cloned())
        });
        let Some(book_mv) = next_mv else { return; };

        // Snapshot the generation counter so we can detect if an undo fires
        // during the 500 ms delay and abort this task.
        let gen_snapshot = generation.get_untracked();

        // Clone signal handles for async task.
        let game_h        = game;
        let idx_h         = op_move_idx;
        let status_h      = status_msg;
        let opening_sv2   = opening_sv;
        let generation_h  = generation;
        let wrong_h       = wrong_attempts;
        let last_move_h   = last_move;
        let move_hist_h   = move_history;

        spawn_local(async move {
            TimeoutFuture::new(500).await;

            // Guard 1: Abort if undo or new-game was pressed during the delay.
            if generation_h.get_untracked() != gen_snapshot { return; }

            // Guard 2: Re-verify it's still the computer's turn and game in progress.
            let current = game_h.get_untracked();
            if current.turn() == player_color { return; }
            if current.outcome() != Outcome::InProgress { return; }

            // Get SAN for the computer move before applying.
            let san = current.move_to_san(book_mv.from, book_mv.to).unwrap_or_else(|| "??".into());

            // Apply computer move.
            game_h.update(|g| { g.apply_move(book_mv.from, book_mv.to); });
            idx_h.update(|i| *i += 1);
            last_move_h.set(Some((book_mv.from, book_mv.to)));
            move_hist_h.update(|h| {
                h.push(MoveRecord {
                    from: book_mv.from,
                    to: book_mv.to,
                    san,
                    is_book: true,
                });
            });

            // Update status message after the computer's move.
            let new_idx   = idx_h.get_untracked();
            let total     = opening_sv2.with_value(|op| op.as_ref().map(|o| o.moves.len()).unwrap_or(0));
            let new_state = game_h.get_untracked();
            status_h.set(compute_status(&new_state, player_color, new_idx, total, false));
            // Reset wrong-attempt counter for the human's next move.
            wrong_h.set(0);
        });
    });

    // ── Click handler ────────────────────────────────────────────────────────
    let on_square_click = move |clicked: Square| {
        let current = game.get_untracked();

        // Ignore clicks when it's not the human's turn (computer thinking).
        if current.turn() != player_color { return; }
        // Ignore clicks when the game is over.
        if current.outcome() != Outcome::InProgress { return; }

        // ── Branch: a piece is already selected ──────────────────────────
        if let Some(from) = selected.get_untracked() {
            let is_target = reachable.get_untracked().contains(&clicked);

            if is_target {
                let mode = training_mode.get_untracked();
                let idx = op_move_idx.get_untracked();
                let opening_has_moves = opening_sv.with_value(|op| {
                    op.as_ref().map(|o| idx < o.moves.len()).unwrap_or(false)
                });
                let is_opening_move = opening_sv.with_value(|op| {
                    op.as_ref().and_then(|o| o.moves.get(idx)).map(|expected| {
                        from == expected.from && clicked == expected.to
                    }).unwrap_or(false)
                });
                let is_deviated = deviated.get_untracked();

                // ── Drill mode: wrong move rejected ──────────────────
                if mode == TrainingMode::Drill && opening_has_moves && !is_opening_move && !is_deviated {
                    let attempt = wrong_attempts.get_untracked() + 1;
                    wrong_attempts.set(attempt);
                    selected.set(None);
                    reachable.set(vec![]);

                    if attempt == 1 {
                        status_msg.set("Not the book move — try again".into());
                    } else if attempt == 2 {
                        hint_state.set(HintState::Piece);
                        status_msg.set("Try the highlighted piece".into());
                    } else {
                        hint_state.set(HintState::Full);
                        status_msg.set("Play the highlighted move".into());
                    }
                    return;
                }

                // ── Move accepted (Practice mode, correct Drill move, or free play) ──
                let snap = (
                    game.get_untracked(),
                    op_move_idx.get_untracked(),
                    deviated.get_untracked(),
                    move_history.get_untracked(),
                    last_move.get_untracked(),
                    status_msg.get_untracked(),
                );
                history.update(|h| h.push(snap));

                let san = current.move_to_san(from, clicked).unwrap_or_else(|| "??".into());
                let mut is_book_move = false;
                let mut deviation_happened = false;
                let mut book_san = String::new();

                if opening_has_moves && !is_deviated {
                    if is_opening_move {
                        is_book_move = true;
                        op_move_idx.update(|i| *i += 1);
                    } else {
                        // Practice mode deviation
                        deviation_happened = true;
                        deviated.set(true);
                        if let Some(expected) = opening_sv.with_value(|op| op.as_ref().and_then(|o| o.moves.get(idx)).cloned()) {
                            book_san = current.move_to_san(expected.from, expected.to).unwrap_or_else(|| "??".into());
                        }
                    }
                }

                game.update(|g| { g.apply_move(from, clicked); });
                selected.set(None);
                reachable.set(vec![]);
                hint_state.set(HintState::Off);
                wrong_attempts.set(0);
                last_move.set(Some((from, clicked)));

                move_history.update(|h| {
                    h.push(MoveRecord {
                        from,
                        to: clicked,
                        san: san.clone(),
                        is_book: is_book_move,
                    });
                });

                let new_idx = op_move_idx.get_untracked();
                let total   = opening_sv.with_value(|op| op.as_ref().map(|o| o.moves.len()).unwrap_or(0));
                let state   = game.get_untracked();
                let dev     = deviated.get_untracked();

                if deviation_happened {
                    let move_num = (new_idx / 2) + 1;
                    left_book.set(Some(left_book_message(move_num, &book_san)));
                    status_msg.set(format!("You played {san}. Book move was {book_san}."));
                } else {
                    status_msg.set(compute_status(&state, player_color, new_idx, total, dev));
                }
                return;
            }

            // Re-select a different own piece.
            if let Some((c, _)) = current.piece_at(clicked) {
                if c == current.turn() {
                    selected.set(Some(clicked));
                    reachable.set(current.reachable_squares(clicked));
                    return;
                }
            }

            // Deselect.
            selected.set(None);
            reachable.set(vec![]);
            return;
        }

        // ── Branch: nothing selected — try to select ──────────────────────
        if let Some((c, _)) = current.piece_at(clicked) {
            if c == current.turn() {
                selected.set(Some(clicked));
                reachable.set(current.reachable_squares(clicked));
            }
        }
    };

    // ── Square grid renderer ─────────────────────────────────────────────────
    let ranks_sv = StoredValue::new(ranks.clone());
    let files_sv = StoredValue::new(files.clone());

    let squares_view = move || {
        let state   = game.get();
        let sel     = selected.get();
        let reach   = reachable.get();
        let hs      = hint_state.get();
        let idx     = op_move_idx.get();
        let lm      = last_move.get();

        // Find the king's square when in check (for red highlight).
        let check_sq: Option<Square> = if state.is_in_check() {
            state.all_pieces().find_map(|(sq, c, r)| {
                (c == state.turn() && r == Role::King).then_some(sq)
            })
        } else {
            None
        };

        // Determine hint squares based on hint stage:
        let (hint_from_sq, hint_to_sq): (Option<Square>, Option<Square>) = match hs {
            HintState::Off => (None, None),
            HintState::Piece | HintState::Full => {
                if state.turn() != player_color {
                    (None, None)
                } else {
                    opening_sv.with_value(|op| {
                        op.as_ref().and_then(|o| o.moves.get(idx)).map(|mv| {
                            let to_sq = if hs == HintState::Full { Some(mv.to) } else { None };
                            (Some(mv.from), to_sq)
                        }).unwrap_or((None, None))
                    })
                }
            }
        };

        let mut cells = Vec::with_capacity(64);

        ranks_sv.with_value(|rank_order| {
        files_sv.with_value(|file_order| {
        for &display_rank in rank_order {
            for &file in file_order {
                let sq = coords_to_sq(file, display_rank);
                let (_, rank) = sq_file_rank(sq);

                let is_light     = (file + rank) % 2 == 1;
                let is_selected  = sel == Some(sq);
                let is_reachable = reach.contains(&sq);
                let is_check     = check_sq == Some(sq);
                let is_hint_from = hint_from_sq == Some(sq);
                let is_hint_to   = hint_to_sq == Some(sq);
                let is_last_from = lm.map(|(f, _)| f == sq).unwrap_or(false);
                let is_last_to   = lm.map(|(_, t)| t == sq).unwrap_or(false);

                // Priority order for background colour:
                // selected > check > hint_from/to > last_move > normal square colour
                let bg = if is_selected {
                    SELECTED.to_string()
                } else if is_check {
                    CHECK_SQ.to_string()
                } else if is_hint_from {
                    HINT_FROM.to_string()
                } else if is_hint_to {
                    HINT_TO.to_string()
                } else if is_last_to {
                    LAST_MOVE_TO.to_string()
                } else if is_last_from {
                    LAST_MOVE_FROM.to_string()
                } else if is_light {
                    LIGHT_SQ.to_string()
                } else {
                    DARK_SQ.to_string()
                };

                let piece_info = state.piece_at(sq);
                let piece_html = piece_info.map(|(color, role)| {
                    let glyph = piece_glyph(color, role);
                    let text_color = if color == Color::White { "#fff" } else { "#1a1a1a" };
                    view! {
                        <span style=format!(
                            "font-size:clamp(1.5rem, 5vw, 2.4rem); color:{text_color}; \
                             text-shadow: 0 1px 3px rgba(0,0,0,0.6); \
                             user-select:none; pointer-events:none; line-height:1;"
                        )>
                            {glyph}
                        </span>
                    }
                });

                // Green dot on empty reachable squares.
                let dot_html = (is_reachable && piece_info.is_none()).then(|| {
                    view! {
                        <div style="position:absolute; width:33%; height:33%; \
                                    border-radius:50%; background:rgba(0,128,0,0.5); \
                                    pointer-events:none;" />
                    }
                });

                // Green ring on occupied reachable squares (capturable pieces).
                let ring_html = (is_reachable && piece_info.is_some()).then(|| {
                    view! {
                        <div style="position:absolute; inset:0; border-radius:50%; \
                                    box-shadow: inset 0 0 0 4px rgba(0,128,0,0.6); \
                                    pointer-events:none;" />
                    }
                });

                let sq_name = format!("{}{}", (b'a' + file) as char, rank + 1);
                let aria_label = if let Some((color, role)) = piece_info {
                    let c_str = if color == Color::White { "white" } else { "black" };
                    let r_str = format!("{role:?}").to_lowercase();
                    format!("{sq_name}: {c_str} {r_str}")
                } else {
                    sq_name
                };

                cells.push(view! {
                    <div
                        role="button"
                        tabindex="0"
                        aria-label=aria_label
                        style=format!(
                            "background:{bg}; position:relative; \
                             display:flex; align-items:center; justify-content:center; \
                             cursor:pointer; aspect-ratio:1; touch-action:manipulation;"
                        )
                        on:click=move |_| on_square_click(sq)
                        on:keydown=move |ev| {
                            let key = ev.key();
                            if key == "Enter" || key == " " {
                                ev.prevent_default();
                                on_square_click(sq);
                            }
                        }
                    >
                        {dot_html}
                        {ring_html}
                        {piece_html}
                    </div>
                });
            }
        }
        })});

        cells
    };

    // ── Rank / file labels (orientation-aware) ────────────────────────────
    let rank_labels: Vec<u8> = ranks.iter().map(|&r| r + 1).collect();
    let file_labels: Vec<char> = files.iter().map(|&f| (b'a' + f) as char).collect();

    // ── Opening header (only in opening mode) ─────────────────────────────
    let op_header = opening_sv.with_value(|op| {
        op.as_ref().map(|o| {
            let eco   = o.eco.clone();
            let name  = o.name.clone();
            let total = o.moves.len();
            view! {
                <div style=format!(
                    "color:{ACCENT}; font-size:0.8rem; letter-spacing:0.08em; \
                     padding:0.35rem 0.9rem; border:1px solid {BORDER}; background:{PANEL}; \
                     display:flex; align-items:center; justify-content:space-between; \
                     gap:0.75rem; width:100%; max-width:min(90vw, 540px); box-sizing:border-box;"
                )>
                    <div style="display:flex; align-items:center; gap:0.5rem; overflow:hidden;">
                        <span style="font-weight:bold; white-space:nowrap;">{eco}</span>
                        <span style="white-space:nowrap; overflow:hidden; text-overflow:ellipsis;">{name}</span>
                    </div>
                    <span style="opacity:0.75; white-space:nowrap; font-size:0.75rem;">
                        {move || {
                            let idx = op_move_idx.get();
                            format!("move {}/{}", idx.min(total), total)
                        }}
                    </span>
                </div>
            }.into_any()
        }).unwrap_or_else(|| view! { <div /> }.into_any())
    });

    // ── Hint button (only in opening mode, only on human's turn) ─────────
    let has_opening = opening_sv.with_value(|op| op.is_some());
    let hint_btn = if has_opening {
        view! {
            <button
                title="Get a hint for the next book move"
                style=move || {
                    let bg = match hint_state.get() {
                        HintState::Off   => BTN_BG,
                        HintState::Piece => "#2a1a6a",   // dark violet — piece selected
                        HintState::Full  => "#4a3a9a",   // bright violet — full move shown
                    };
                    format!(
                        "background:{bg}; color:{TEXT}; border:1px solid {ACCENT}; \
                         padding:0.45rem 0.9rem; font-family:'Courier New', monospace; \
                         font-size:0.85rem; cursor:pointer; letter-spacing:0.08em; \
                         min-height:40px; border-radius:3px;"
                    )
                }
                on:click=move |_| hint_state.update(|h| *h = match *h {
                    HintState::Off   => HintState::Piece,
                    HintState::Piece => HintState::Full,
                    HintState::Full  => HintState::Off,
                })
            >
                {move || match hint_state.get() {
                    HintState::Off   => "💡 Hint",
                    HintState::Piece => "💡 Piece",
                    HintState::Full  => "💡 Move",
                }}
            </button>
        }.into_any()
    } else {
        view! { <span /> }.into_any()
    };

    // ── Training mode toggle button (only in opening mode) ────────────────
    let mode_btn = if has_opening {
        view! {
            <button
                title="Toggle training mode between Drill and Practice"
                style=move || {
                    let mode = training_mode.get();
                    let border_color = if mode == TrainingMode::Drill { ACCENT } else { "#8bc34a" };
                    format!(
                        "background:{PANEL}; color:{TEXT}; border:1px solid {border_color}; \
                         padding:0.45rem 0.9rem; font-family:'Courier New', monospace; \
                         font-size:0.85rem; cursor:pointer; letter-spacing:0.08em; \
                         min-height:40px; border-radius:3px;"
                    )
                }
                on:click=move |_| {
                    training_mode.update(|m| *m = match *m {
                        TrainingMode::Drill => TrainingMode::Practice,
                        TrainingMode::Practice => TrainingMode::Drill,
                    });
                }
            >
                {move || match training_mode.get() {
                    TrainingMode::Drill => "🎯 Drill",
                    TrainingMode::Practice => "📖 Practice",
                }}
            </button>
        }.into_any()
    } else {
        view! { <span /> }.into_any()
    };

    // ── Move list renderer ────────────────────────────────────────────────
    let move_list_view = move || {
        let hist = move_history.get();
        if hist.is_empty() {
            return view! {
                <div style=format!(
                    "color:{TEXT}; opacity:0.5; font-size:0.75rem; font-style:italic;"
                )>
                    "Move history appears here"
                </div>
            }.into_any();
        }

        let mut move_pairs = Vec::new();
        let mut i = 0;
        while i < hist.len() {
            let move_num = (i / 2) + 1;
            let white_mv = hist[i].clone();
            let black_mv = if i + 1 < hist.len() {
                Some(hist[i + 1].clone())
            } else {
                None
            };
            move_pairs.push((move_num, white_mv, black_mv));
            i += 2;
        }

        view! {
            <div style="display:flex; flex-wrap:wrap; gap:0.25rem 0.6rem; align-items:center;">
                {move_pairs.into_iter().map(|(num, w, b)| {
                    let w_color = if w.is_book { ACCENT } else { TEXT };
                    let w_weight = if w.is_book { "bold" } else { "normal" };
                    let b_view = b.map(|bm| {
                        let b_color = if bm.is_book { ACCENT } else { TEXT };
                        let b_weight = if bm.is_book { "bold" } else { "normal" };
                        view! {
                            <span style=format!("color:{b_color}; font-weight:{b_weight}; margin-left:0.2rem;")>
                                {bm.san}
                            </span>
                        }
                    });
                    view! {
                        <span style=format!("font-size:0.8rem; color:{TEXT};")>
                            <span style="opacity:0.55; margin-right:0.15rem;">{format!("{num}.")}</span>
                            <span style=format!("color:{w_color}; font-weight:{w_weight};")>{w.san}</span>
                            {b_view}
                        </span>
                    }
                }).collect_view()}
            </div>
        }.into_any()
    };

    // ── Material & Captured pieces components ─────────────────────────────
    let opponent_color = player_color.other();

    let render_player_bar = move |bar_color: Color, is_opponent: bool| {
        let state = game.get();
        let name = if is_opponent {
            let c_name = if bar_color == Color::White { "White" } else { "Black" };
            format!("🤖 {c_name} (Computer)")
        } else {
            let c_name = if bar_color == Color::White { "White" } else { "Black" };
            format!("👤 {c_name} (You)")
        };

        // Captured pieces by this player (i.e. victim's pieces)
        let captured = state.captured_pieces(bar_color);
        let adv = state.material_advantage(bar_color);
        let adv_str = if adv > 0 { format!("+{adv}") } else { "".into() };

        let victim_color = bar_color.other();
        let pieces_markup = captured.into_iter().map(move |role| {
            let glyph = piece_glyph(victim_color, role);
            let text_color = if victim_color == Color::White { "#ffffff" } else { "#222222" };
            let shadow = if victim_color == Color::White { "0 0 2px rgba(0,0,0,0.9)" } else { "none" };
            view! {
                <span style=format!("color:{text_color}; text-shadow:{shadow}; font-size:1.15rem; line-height:1; user-select:none;")>
                    {glyph}
                </span>
            }
        }).collect_view();

        view! {
            <div style=format!(
                "display:flex; justify-content:space-between; align-items:center; \
                 width:100%; max-width:min(90vw, 540px); padding:0.25rem 0.5rem; \
                 font-size:0.8rem; color:{TEXT}; box-sizing:border-box;"
            )>
                <span style=format!("color:{ACCENT}; font-weight:bold;")>{name}</span>
                <div style="display:flex; align-items:center; gap:0.25rem;">
                    <div style="display:flex; align-items:center; gap:1px;">
                        {pieces_markup}
                    </div>
                    {if !adv_str.is_empty() {
                        view! {
                            <span style=format!("color:{ACCENT}; font-weight:bold; font-size:0.75rem; margin-left:0.25rem;")>
                                {adv_str}
                            </span>
                        }.into_any()
                    } else {
                        view! { <span /> }.into_any()
                    }}
                </div>
            </div>
        }
    };

    // ── Full view ─────────────────────────────────────────────────────────
    view! {
        <div style=format!(
            "display:flex; flex-direction:column; align-items:center; \
             font-family:'Courier New', monospace; background:{BG}; \
             min-height:100vh; padding:1rem 0.5rem; gap:0.55rem; \
             max-width:100vw; box-sizing:border-box;"
        )>
            // Title
            <h1 style=format!("color:{ACCENT}; letter-spacing:0.12em; font-size:1.3rem; \
                               text-transform:uppercase; margin:0;")>
                "♟ Simple Chess ♟"
            </h1>

            // Opening ECO + name + move counter (opening mode only)
            {op_header}

            // Status bar
            <div style=format!(
                "color:{TEXT}; font-size:0.85rem; letter-spacing:0.06em; \
                 padding:0.4rem 0.9rem; border:1px solid {BORDER}; background:{PANEL}; \
                 min-width:200px; max-width:min(90vw, 540px); text-align:center; box-sizing:border-box;"
            )>
                {move || status_msg.get()}
            </div>

            // Persistent "left the book" notice (both training modes)
            {move || left_book.get().filter(|_| deviated.get()).map(|msg| view! {
                <div style=format!(
                    "color:{TEXT}; font-size:0.8rem; padding:0.3rem 0.9rem; \
                     border:1px solid #8bc34a; background:{PANEL}; \
                     max-width:min(90vw, 540px); text-align:center; box-sizing:border-box;"
                )>
                    {msg}
                </div>
            })}

            // Opponent material bar (top)
            {move || render_player_bar(opponent_color, true)}

            // Board frame + labels
            <div style=format!(
                "border:4px solid {BORDER}; box-shadow: 0 0 20px rgba(0,0,0,0.8); \
                 max-width:100%; box-sizing:border-box;"
            )>
                // Rank labels + grid side by side
                <div style="display:grid; grid-template-columns:1.4rem 1fr; gap:0;">
                    // Rank labels (1–8 or 8–1 depending on orientation)
                    <div style="display:grid; grid-template-rows:repeat(8,min(10vw,56px));">
                        {rank_labels.iter().map(|&r| view! {
                            <div style=format!(
                                "display:flex; align-items:center; justify-content:center; \
                                 color:{ACCENT}; font-size:0.7rem; background:{BG};"
                            )>
                                {r}
                            </div>
                        }).collect_view()}
                    </div>

                    // 8×8 square grid
                    <div style="display:grid; \
                                grid-template-columns:repeat(8,min(10vw,56px)); \
                                grid-template-rows:repeat(8,min(10vw,56px));">
                        {squares_view}
                    </div>
                </div>

                // File labels (a–h or h–a depending on orientation)
                <div style=format!(
                    "display:grid; \
                     grid-template-columns:1.4rem repeat(8,min(10vw,56px)); \
                     background:{BG};"
                )>
                    <div /> // spacer
                    {file_labels.iter().map(|&f| view! {
                        <div style=format!(
                            "display:flex; align-items:center; justify-content:center; \
                             color:{ACCENT}; font-size:0.7rem; height:1.4rem;"
                        )>
                            {f.to_string()}
                        </div>
                    }).collect_view()}
                </div>
            </div>

            // Player material bar (bottom)
            {move || render_player_bar(player_color, false)}

            // Move list panel
            <div style=format!(
                "background:{PANEL}; border:1px solid {BORDER}; padding:0.4rem 0.8rem; \
                 width:100%; max-width:min(90vw, 540px); min-height:2.2rem; \
                 box-sizing:border-box; border-radius:3px;"
            )>
                {move_list_view}
            </div>

            // Control buttons row
            <div style="display:flex; gap:0.5rem; flex-wrap:wrap; justify-content:center; max-width:min(90vw, 540px);">
                {mode_btn}
                {hint_btn}

                <button
                    title="Start new game with different opening variation"
                    style=format!(
                        "background:{BTN_BG}; color:{TEXT}; border:1px solid {ACCENT}; \
                         padding:0.45rem 0.9rem; font-family:'Courier New', monospace; \
                         font-size:0.85rem; cursor:pointer; letter-spacing:0.08em; \
                         text-transform:uppercase; min-height:40px; border-radius:3px;"
                    )
                    on:click=move |_| on_new_game()
                >
                    "New Game"
                </button>

                <button
                    title="Undo last move"
                    style=move || {
                        let empty = history.get().is_empty();
                        let opacity = if empty { "opacity:0.4; cursor:default;" } else { "" };
                        format!(
                            "background:{BTN_BG}; color:{TEXT}; border:1px solid {ACCENT}; \
                             padding:0.45rem 0.9rem; font-family:'Courier New', monospace; \
                             font-size:0.85rem; cursor:pointer; letter-spacing:0.08em; \
                             text-transform:uppercase; min-height:40px; border-radius:3px; {opacity}"
                        )
                    }
                    on:click=move |_| {
                        let snap = history.get_untracked().last().cloned();
                        if let Some((g, idx, dev, hist, prev_last, prev_status)) = snap {
                            history.update(|h| { h.pop(); });
                            generation.update(|gen| *gen += 1);
                            game.set(g);
                            op_move_idx.set(idx);
                            deviated.set(dev);
                            if !dev { left_book.set(None); }
                            move_history.set(hist);
                            last_move.set(prev_last);
                            hint_state.set(HintState::Off);
                            wrong_attempts.set(0);
                            selected.set(None);
                            reachable.set(vec![]);
                            status_msg.set(prev_status);
                        }
                    }
                >
                    "↩ Undo"
                </button>

                <button
                    title="Back to setup screen"
                    style=format!(
                        "background:{PANEL}; color:{ACCENT}; border:1px solid {BORDER}; \
                         padding:0.45rem 0.9rem; font-family:'Courier New', monospace; \
                         font-size:0.85rem; cursor:pointer; letter-spacing:0.08em; \
                         text-transform:uppercase; min-height:40px; border-radius:3px;"
                    )
                    on:click=move |_| on_back()
                >
                    "← Setup"
                </button>
            </div>
        </div>
    }
}

// ── Helper functions ───────────────────────────────────────────────────────

/// Build the status message shown in the status bar.
fn compute_status(
    state: &GameState,
    player_color: Color,
    idx: usize,
    total: usize,
    deviated: bool,
) -> String {
    match state.outcome() {
        Outcome::Checkmate { winner } => {
            let who = if winner == Color::White { "White" } else { "Black" };
            return format!("Checkmate! {who} wins!");
        }
        Outcome::Stalemate => return "Stalemate — draw!".into(),
        Outcome::InProgress => {}
    }

    if deviated {
        return "Free play from here — no more book replies".into();
    }

    if total > 0 && idx >= total {
        return "Opening complete! Free play from here".into();
    }

    let side = if state.turn() == Color::White { "White" } else { "Black" };
    let check = if state.is_in_check() { " — CHECK!" } else { "" };

    if state.turn() == player_color {
        format!("Your turn ({side}){check}")
    } else {
        format!("Computer thinking ({side}){check}")
    }
}

/// Persistent notice shown once the human leaves the book line.
/// `move_num` is the full-move number (1-based); `book_san` is the book move that was expected.
fn left_book_message(move_num: usize, book_san: &str) -> String {
    format!("You left the book at move {move_num}: book was {book_san}")
}

/// Status message shown at the very start of a game.
fn initial_status(player_color: Color, opening: &Option<Opening>, _idx: usize) -> String {
    let side = if player_color == Color::White { "White" } else { "Black" };
    if opening.is_some() {
        if player_color == Color::White {
            format!("Your turn ({side}) — follow the opening!")
        } else {
            "Computer thinking (White)".into()
        }
    } else {
        "White to move".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_book_message_format() {
        assert_eq!(left_book_message(1, "d4"), "You left the book at move 1: book was d4");
        assert_eq!(left_book_message(3, "Nf3"), "You left the book at move 3: book was Nf3");
    }
}
