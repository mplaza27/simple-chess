//! # trainer_view.rs — Repertoire Trainer UI Components
//!
//! Provides the UI for:
//! 1. **Learn Home Cards**: Repertoire cards for Queen's Gambit (White) and Modern Defense (Black)
//!    with percentage progress bars, level labels, streak/star indicators, and action buttons.
//! 2. **Drill Screen**: Interactive drill board that auto-plays opponent moves, gives green feedback
//!    and thought process on correct moves, automatically snaps back and displays hints on wrong moves,
//!    tracks spaced-repetition streaks, and shows level completion celebrations.
//! 3. **Study Screen** ("Walk me through it"): Step-by-step interactive walkthrough of all repertoire
//!    lines with full thought-process explanations and opponent branch selection.
//!
//! Responsive retro brown styling, accessible tap targets (>= 44px), ARIA progressbars and labels.

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shakmaty::{Color, Role, Square};

use crate::game::{GameState, Outcome};
use crate::repertoire::{repertoire_for_color, RepertoireNode};
use crate::trainer::{
    current_active_level, extract_lines, is_level_unlocked, levels_for_color, load_progress,
    overall_percentage, reset_progress, save_progress, Progress,
};

// ── Palette constants ───────────────────────────────────────────────────────
const PANEL: &str = "#2a1a12";
const FEATURED_BG: &str = "#3a2216";
const BORDER: &str = "#6b3a2a";
const ACCENT: &str = "#c9a96e";
const TEXT: &str = "#f0d9b5";
const BTN_BG: &str = "#6b3a2a";
const MUTED: &str = "#b3a08a";
const LIGHT_SQ: &str = "#f0d9b5";
const DARK_SQ: &str = "#b58863";
const SELECTED: &str = "#f6f669";
const HINT_FROM: &str = "#7b61ff";
const HINT_TO: &str = "#a599ff";
const LAST_MOVE_FROM: &str = "#d9be8c";
const LAST_MOVE_TO: &str = "#e3caa1";
const FONT: &str = "'Courier New', monospace";

fn piece_glyph(color: Color, role: Role) -> &'static str {
    match (color, role) {
        (Color::White, Role::King) => "♔",
        (Color::White, Role::Queen) => "♕",
        (Color::White, Role::Rook) => "♖",
        (Color::White, Role::Bishop) => "♗",
        (Color::White, Role::Knight) => "♘",
        (Color::White, Role::Pawn) => "♙",
        (Color::Black, Role::King) => "♚",
        (Color::Black, Role::Queen) => "♛",
        (Color::Black, Role::Rook) => "♜",
        (Color::Black, Role::Bishop) => "♝",
        (Color::Black, Role::Knight) => "♞",
        (Color::Black, Role::Pawn) => "♟",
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

// ── 1. Learn Home Cards Component ──────────────────────────────────────────

/// Renders the prominent Repertoire Trainer cards for Queen's Gambit and Modern Defense.
#[component]
pub fn LearnHomeCards(
    progress: RwSignal<Progress>,
    on_start_drill: impl Fn(Color, usize) + 'static + Copy,
    on_start_study: impl Fn(Color, usize) + 'static + Copy,
) -> impl IntoView {
    let show_reset_confirm = RwSignal::new(false);

    let handle_reset = move || {
        reset_progress();
        progress.set(Progress::default());
        show_reset_confirm.set(false);
    };

    let drill_sv = StoredValue::new_local(on_start_drill);
    let study_sv = StoredValue::new_local(on_start_study);

    view! {
        <section
            aria-label="Repertoire Trainer"
            style=format!(
                "background:{PANEL};border:2px solid {ACCENT};border-radius:12px;padding:1.2rem;margin-bottom:1.5rem;"
            )
        >
            <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:0.8rem;margin-bottom:1rem;">
                <div>
                    <div style=format!("margin:0 0 0.2rem 0;color:{ACCENT};font-size:1.25rem;font-weight:bold;font-family:{FONT};")>
                        "★ Repertoire Trainer"
                    </div>
                    <p style=format!("margin:0;color:{TEXT};font-size:0.85rem;opacity:0.9;")>
                        "Master one opening for White and one for Black with spaced repetition & explanations."
                    </p>
                </div>
                <div>
                    {move || {
                        if show_reset_confirm.get() {
                            view! {
                                <div style="display:flex;align-items:center;gap:0.5rem;background:#3a1818;padding:0.4rem 0.8rem;border-radius:6px;border:1px solid #c92a2a;">
                                    <span style="color:#ff8a8a;font-size:0.85rem;">"Reset all progress?"</span>
                                    <button
                                        class="sc-btn"
                                        style="background:#c92a2a;color:#fff;border:none;padding:0.3rem 0.6rem;border-radius:4px;cursor:pointer;font-weight:bold;min-height:36px;"
                                        on:click=move |_| handle_reset()
                                    >
                                        "Yes, Reset"
                                    </button>
                                    <button
                                        class="sc-btn"
                                        style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.3rem 0.6rem;border-radius:4px;cursor:pointer;min-height:36px;")
                                        on:click=move |_| show_reset_confirm.set(false)
                                    >
                                        "Cancel"
                                    </button>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <button
                                    class="sc-btn"
                                    style=format!("background:transparent;color:{MUTED};border:1px solid {BORDER};padding:0.4rem 0.8rem;border-radius:6px;cursor:pointer;font-size:0.8rem;min-height:44px;")
                                    on:click=move |_| show_reset_confirm.set(true)
                                >
                                    "↺ Reset progress"
                                </button>
                            }.into_any()
                        }
                    }}
                </div>
            </div>

            <div style="display:grid;grid-template-columns:repeat(auto-fit, minmax(280px, 1fr));gap:1rem;">
                // Card 1: White Queen's Gambit
                {move || {
                    let p = progress.get();
                    let pct = overall_percentage(Color::White, &p);
                    let levels = levels_for_color(Color::White);
                    let active_idx = current_active_level(Color::White, &p);
                    let active_lvl = &levels[active_idx];
                    let lvl_pct = active_lvl.percentage(&p);

                    view! {
                        <div style=format!("background:{FEATURED_BG};border:2px solid {BORDER};border-radius:8px;padding:1.1rem;display:flex;flex-direction:column;gap:0.8rem;")>
                            <div style="display:flex;justify-content:space-between;align-items:flex-start;">
                                <div>
                                    <span style=format!("display:inline-block;background:{ACCENT};color:#1a0e0a;font-size:0.75rem;font-weight:bold;padding:0.2rem 0.5rem;border-radius:4px;text-transform:uppercase;margin-bottom:0.4rem;")>
                                        "White Repertoire"
                                    </span>
                                    <h3 style=format!("margin:0;color:{TEXT};font-size:1.15rem;font-family:{FONT};")>
                                        "Play White: Queen's Gambit"
                                    </h3>
                                </div>
                                <span style=format!("font-size:1.3rem;font-weight:bold;color:{ACCENT};font-family:{FONT};")>
                                    {format!("{pct}%")}
                                </span>
                            </div>

                            <p style=format!("margin:0;color:{MUTED};font-size:0.85rem;")>
                                "1.d4 and 2.c4 setup with reliable, low-theory answers against every Black defense."
                            </p>

                            // Progress Bar
                            <div>
                                <div style="display:flex;justify-content:space-between;font-size:0.8rem;margin-bottom:0.3rem;">
                                    <span style=format!("color:{TEXT};")>
                                        {format!("Level {} of 6: {}", active_idx + 1, active_lvl.title.replace("Level ", "Lvl "))}
                                    </span>
                                    <span style=format!("color:{ACCENT};font-weight:bold;")>
                                        {format!("{lvl_pct}%")}
                                    </span>
                                </div>
                                <div
                                    role="progressbar"
                                    aria-valuenow=pct
                                    aria-valuemin="0"
                                    aria-valuemax="100"
                                    aria-label="Queen's Gambit overall progress"
                                    style=format!("background:#1a0e0a;height:12px;border-radius:6px;overflow:hidden;border:1px solid {BORDER};")
                                >
                                    <div style=format!("background:{ACCENT};height:100%;width:{pct}%;transition:width 0.3s ease;") />
                                </div>
                            </div>

                            // Level star indicators
                            <div style="display:flex;gap:0.3rem;align-items:center;">
                                {levels.iter().enumerate().map(|(idx, lvl)| {
                                    let unlocked = is_level_unlocked(Color::White, idx, &p);
                                    let complete = lvl.is_complete(&p);
                                    let icon = if complete { "★" } else if unlocked { "☆" } else { "🔒" };
                                    let color = if complete { ACCENT } else if unlocked { TEXT } else { MUTED };
                                    view! {
                                        <span style=format!("color:{color};font-size:1rem;") title=lvl.title>
                                            {icon}
                                        </span>
                                    }
                                }).collect_view()}
                            </div>

                            // Buttons
                            <div style="display:flex;gap:0.6rem;margin-top:auto;flex-wrap:wrap;">
                                <button
                                    class="sc-btn"
                                    style=format!("background:{ACCENT};color:#1a0e0a;border:none;padding:0.6rem 1rem;border-radius:6px;font-weight:bold;cursor:pointer;flex:1;min-height:44px;font-size:0.95rem;")
                                    on:click=move |_| drill_sv.with_value(|cb| cb(Color::White, active_idx))
                                >
                                    "▶ Continue Drill"
                                </button>
                                <button
                                    class="sc-btn"
                                    style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.6rem 0.8rem;border-radius:6px;cursor:pointer;min-height:44px;font-size:0.85rem;")
                                    on:click=move |_| study_sv.with_value(|cb| cb(Color::White, 0))
                                >
                                    "📖 Study Lines"
                                </button>
                            </div>
                        </div>
                    }
                }}

                // Card 2: Black Modern Defense
                {move || {
                    let p = progress.get();
                    let pct = overall_percentage(Color::Black, &p);
                    let levels = levels_for_color(Color::Black);
                    let active_idx = current_active_level(Color::Black, &p);
                    let active_lvl = &levels[active_idx];
                    let lvl_pct = active_lvl.percentage(&p);

                    view! {
                        <div style=format!("background:{FEATURED_BG};border:2px solid {BORDER};border-radius:8px;padding:1.1rem;display:flex;flex-direction:column;gap:0.8rem;")>
                            <div style="display:flex;justify-content:space-between;align-items:flex-start;">
                                <div>
                                    <span style=format!("display:inline-block;background:{ACCENT};color:#1a0e0a;font-size:0.75rem;font-weight:bold;padding:0.2rem 0.5rem;border-radius:4px;text-transform:uppercase;margin-bottom:0.4rem;")>
                                        "Black Repertoire"
                                    </span>
                                    <h3 style=format!("margin:0;color:{TEXT};font-size:1.15rem;font-family:{FONT};")>
                                        "Play Black: Modern Defense"
                                    </h3>
                                </div>
                                <span style=format!("font-size:1.3rem;font-weight:bold;color:{ACCENT};font-family:{FONT};")>
                                    {format!("{pct}%")}
                                </span>
                            </div>

                            <p style=format!("margin:0;color:{MUTED};font-size:0.85rem;")>
                                "Universal ...g6, ...Bg7, ...d6 setup that works against 1.e4, 1.d4, 1.c4, and 1.Nf3."
                            </p>

                            // Progress Bar
                            <div>
                                <div style="display:flex;justify-content:space-between;font-size:0.8rem;margin-bottom:0.3rem;">
                                    <span style=format!("color:{TEXT};")>
                                        {format!("Level {} of 6: {}", active_idx + 1, active_lvl.title.replace("Level ", "Lvl "))}
                                    </span>
                                    <span style=format!("color:{ACCENT};font-weight:bold;")>
                                        {format!("{lvl_pct}%")}
                                    </span>
                                </div>
                                <div
                                    role="progressbar"
                                    aria-valuenow=pct
                                    aria-valuemin="0"
                                    aria-valuemax="100"
                                    aria-label="Modern Defense overall progress"
                                    style=format!("background:#1a0e0a;height:12px;border-radius:6px;overflow:hidden;border:1px solid {BORDER};")
                                >
                                    <div style=format!("background:{ACCENT};height:100%;width:{pct}%;transition:width 0.3s ease;") />
                                </div>
                            </div>

                            // Level star indicators
                            <div style="display:flex;gap:0.3rem;align-items:center;">
                                {levels.iter().enumerate().map(|(idx, lvl)| {
                                    let unlocked = is_level_unlocked(Color::Black, idx, &p);
                                    let complete = lvl.is_complete(&p);
                                    let icon = if complete { "★" } else if unlocked { "☆" } else { "🔒" };
                                    let color = if complete { ACCENT } else if unlocked { TEXT } else { MUTED };
                                    view! {
                                        <span style=format!("color:{color};font-size:1rem;") title=lvl.title>
                                            {icon}
                                        </span>
                                    }
                                }).collect_view()}
                            </div>

                            // Buttons
                            <div style="display:flex;gap:0.6rem;margin-top:auto;flex-wrap:wrap;">
                                <button
                                    class="sc-btn"
                                    style=format!("background:{ACCENT};color:#1a0e0a;border:none;padding:0.6rem 1rem;border-radius:6px;font-weight:bold;cursor:pointer;flex:1;min-height:44px;font-size:0.95rem;")
                                    on:click=move |_| drill_sv.with_value(|cb| cb(Color::Black, active_idx))
                                >
                                    "▶ Continue Drill"
                                </button>
                                <button
                                    class="sc-btn"
                                    style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.6rem 0.8rem;border-radius:6px;cursor:pointer;min-height:44px;font-size:0.85rem;")
                                    on:click=move |_| study_sv.with_value(|cb| cb(Color::Black, 0))
                                >
                                    "📖 Study Lines"
                                </button>
                            </div>
                        </div>
                    }
                }}
            </div>
        </section>
    }
}

// ── 2. Trainer Drill Screen Component ──────────────────────────────────────

/// The drilling screen where the user plays repertoire moves against automated opponent branches.
#[component]
pub fn TrainerDrillScreen(
    color: Color,
    level_idx: usize,
    on_back: impl Fn() + 'static + Copy,
) -> impl IntoView {
    let rep = StoredValue::new(repertoire_for_color(color));
    let levels = StoredValue::new(levels_for_color(color));
    let initial_lvl = level_idx.min(levels.with_value(|lvls| lvls.len().saturating_sub(1)));
    let active_lvl_idx = RwSignal::new(initial_lvl);
    let progress = RwSignal::new(load_progress());

    // Game state signals
    let game = RwSignal::new(GameState::new());
    let selected = RwSignal::new(Option::<Square>::None);
    let reachable = RwSignal::new(Vec::<Square>::new());
    let last_move = RwSignal::new(Option::<(Square, Square)>::None);
    let hint_active = RwSignal::new(false);
    let feedback_msg = RwSignal::new(Option::<(bool, String)>::None); // (is_success, text)
    let opponent_msg = RwSignal::new(Option::<String>::None);
    let line_complete = RwSignal::new(false);
    let level_celebration = RwSignal::new(Option::<String>::None);
    let generation = RwSignal::new(0u32);

    // Active path of nodes in the current drill line
    let current_node = RwSignal::new(Option::<RepertoireNode>::None);

    let ranks: Vec<u8> = if color == Color::White {
        (0u8..8).rev().collect()
    } else {
        (0u8..8).collect()
    };
    let files: Vec<u8> = if color == Color::White {
        (0u8..8).collect()
    } else {
        (0u8..8).rev().collect()
    };

    let ranks_sv = StoredValue::new(ranks);
    let files_sv = StoredValue::new(files);

    // Helper to start/reset the drill
    let reset_drill = move || {
        generation.update(|g| *g += 1);
        game.set(GameState::new());
        selected.set(None);
        reachable.set(Vec::new());
        last_move.set(None);
        hint_active.set(false);
        feedback_msg.set(None);
        opponent_msg.set(None);
        line_complete.set(false);
        level_celebration.set(None);
        current_node.set(None);
    };

    // Auto-play opponent moves
    Effect::new(move |_| {
        let state = game.get();
        let _gen = generation.get();
        let turn = state.turn();

        if state.outcome() != Outcome::InProgress {
            return;
        }

        // Only auto-play on opponent's turn
        if turn == color {
            return;
        }

        let gen_snap = generation.get_untracked();
        let curr = current_node.get_untracked();
        let lvl_i = active_lvl_idx.get_untracked();

        // Find candidate opponent moves
        let candidates: Vec<RepertoireNode> = match curr {
            None => rep.with_value(|r| r.roots.clone()),
            Some(node) => node.children.clone(),
        };

        if candidates.is_empty() {
            line_complete.set(true);
            return;
        }

        // Pick an opponent candidate move (preferring branches relevant to active level)
        let chosen = levels.with_value(|all_lvls| {
            let active_lvl = &all_lvls[lvl_i];
            candidates
                .iter()
                .find(|c| {
                    let mut ids = Vec::new();
                    c.collect_player_node_ids(color, &mut ids);
                    ids.iter().any(|id| active_lvl.node_ids.contains(id))
                })
                .cloned()
                .unwrap_or_else(|| candidates[0].clone())
        });

        spawn_local(async move {
            TimeoutFuture::new(450).await;
            if generation.get_untracked() != gen_snap {
                return;
            }
            let mut g = game.get_untracked();
            if g.turn() == color {
                return;
            }

            if g.apply_move(chosen.from, chosen.to) {
                game.set(g);
                last_move.set(Some((chosen.from, chosen.to)));
                opponent_msg.set(Some(format!(
                    "{} plays {}: {}",
                    if color == Color::White { "Black" } else { "White" },
                    chosen.san,
                    chosen.what_trying
                )));
                current_node.set(Some(chosen.clone()));

                if chosen.children.is_empty() {
                    line_complete.set(true);
                }
            }
        });
    });

    // Handle user square clicks
    let on_square_click = move |sq: Square| {
        let state = game.get_untracked();
        if state.turn() != color || state.outcome() != Outcome::InProgress {
            return;
        }

        let sel = selected.get_untracked();
        match sel {
            None => {
                if let Some((p_color, _role)) = state.piece_at(sq) {
                    if p_color == color {
                        selected.set(Some(sq));
                        let legals = state.reachable_squares(sq);
                        reachable.set(legals);
                    }
                }
            }
            Some(from_sq) => {
                if from_sq == sq {
                    selected.set(None);
                    reachable.set(Vec::new());
                    return;
                }

                // If user clicked another of their pieces, switch selection
                if let Some((p_color, _role)) = state.piece_at(sq) {
                    if p_color == color {
                        selected.set(Some(sq));
                        reachable.set(state.reachable_squares(sq));
                        return;
                    }
                }

                // Attempt to play move from_sq -> sq
                let legals = state.reachable_squares(from_sq);
                if !legals.contains(&sq) {
                    selected.set(None);
                    reachable.set(Vec::new());
                    return;
                }

                // Find expected player move from repertoire
                let curr = current_node.get_untracked();
                let expected: Option<RepertoireNode> = match curr {
                    None => {
                        if color == Color::White {
                            rep.with_value(|r| r.roots.first().cloned())
                        } else {
                            None
                        }
                    }
                    Some(node) => node.children.first().cloned(),
                };

                let Some(target) = expected else {
                    return;
                };

                // Check if the user's move matches the repertoire target
                let is_correct = target.from == from_sq && target.to == sq;

                if is_correct {
                    // Correct move played!
                    let mut g = state.clone();
                    g.apply_move(from_sq, sq);
                    game.set(g);
                    last_move.set(Some((from_sq, sq)));
                    selected.set(None);
                    reachable.set(Vec::new());
                    hint_active.set(false);

                    // Update progress streak
                    let mut p = progress.get_untracked();
                    let cur_lvl = active_lvl_idx.get_untracked();
                    let was_complete = levels.with_value(|lvls| lvls[cur_lvl].is_complete(&p));
                    p.record_success(&target.id);
                    save_progress(&p);
                    progress.set(p.clone());

                    feedback_msg.set(Some((true, format!("✓ Correct! {}", target.because))));
                    current_node.set(Some(target.clone()));

                    let is_complete_now = levels.with_value(|lvls| lvls[cur_lvl].is_complete(&p));
                    if !was_complete && is_complete_now {
                        level_celebration.set(Some(format!(
                            "🎉 Congratulations! Level {} Mastered! Next Level Unlocked!",
                            cur_lvl + 1
                        )));
                    }

                    if target.children.is_empty() {
                        line_complete.set(true);
                    }
                } else {
                    // Wrong move!
                    // Reject (snap back), auto-show hint, reset streak
                    selected.set(None);
                    reachable.set(Vec::new());
                    hint_active.set(true);

                    let mut p = progress.get_untracked();
                    p.record_failure(&target.id);
                    save_progress(&p);
                    progress.set(p);

                    feedback_msg.set(Some((
                        false,
                        format!(
                            "✗ Not the repertoire move. Play {}: {}",
                            target.san, target.because
                        ),
                    )));
                }
            }
        }
    };

    let on_square_click_sv = StoredValue::new_local(on_square_click);

    // Hint button handler
    let on_hint_click = move || {
        let curr = current_node.get_untracked();
        let expected: Option<RepertoireNode> = match curr {
            None => {
                if color == Color::White {
                    rep.with_value(|r| r.roots.first().cloned())
                } else {
                    None
                }
            }
            Some(node) => node.children.first().cloned(),
        };

        if let Some(target) = expected {
            hint_active.set(true);
            let mut p = progress.get_untracked();
            p.record_hint(&target.id);
            save_progress(&p);
            progress.set(p);
            feedback_msg.set(Some((
                false,
                format!("💡 Hint: Play {}. {}", target.san, target.because),
            )));
        }
    };

    let squares_view = move || {
        let state = game.get();
        let sel_opt = selected.get();
        let reach = reachable.get();
        let lm = last_move.get();
        let hint_on = hint_active.get();

        let curr = current_node.get();
        let expected_target: Option<RepertoireNode> = match curr {
            None => {
                if color == Color::White {
                    rep.with_value(|r| r.roots.first().cloned())
                } else {
                    None
                }
            }
            Some(node) => node.children.first().cloned(),
        };

        let hint_from = expected_target.as_ref().map(|t| t.from);
        let hint_to = expected_target.as_ref().map(|t| t.to);

        let mut cells = Vec::with_capacity(64);

        ranks_sv.with_value(|rank_order| {
            files_sv.with_value(|file_order| {
                for &display_rank in rank_order {
                    for &file in file_order {
                        let sq = coords_to_sq(file, display_rank);
                        let (_, rank) = sq_file_rank(sq);
                        let is_light = (file + rank) % 2 == 1;

                        let piece_opt = state.piece_at(sq);
                        let is_hint_from = hint_on && hint_from == Some(sq);
                        let is_hint_to = hint_on && hint_to == Some(sq);
                        let is_sel = sel_opt == Some(sq);
                        let is_reach = reach.contains(&sq);
                        let is_lm = lm.map_or(false, |(from, to)| from == sq || to == sq);

                        let bg = if is_hint_from {
                            HINT_FROM
                        } else if is_hint_to {
                            HINT_TO
                        } else if is_sel {
                            SELECTED
                        } else if is_lm {
                            if is_light { LAST_MOVE_TO } else { LAST_MOVE_FROM }
                        } else if is_light {
                            LIGHT_SQ
                        } else {
                            DARK_SQ
                        };

                        let glyph = piece_opt.map_or("", |(c, r)| piece_glyph(c, r));
                        let aria_label = format!("{}: {}", sq, piece_opt.map_or("empty".to_string(), |(c, r)| format!("{:?} {:?}", c, r)));

                        cells.push(view! {
                            <div
                                role="button"
                                tabindex="0"
                                aria-label=aria_label
                                style=format!(
                                    "background:{bg};width:100%;height:100%;display:flex;align-items:center;justify-content:center;font-size:clamp(1.5rem, 5vw, 2.4rem);cursor:pointer;user-select:none;position:relative;"
                                )
                                on:click=move |_| on_square_click_sv.with_value(|cb| cb(sq))
                            >
                                {if is_reach && piece_opt.is_none() {
                                    view! {
                                        <div style="width:12px;height:12px;border-radius:50%;background:rgba(0,0,0,0.25);" />
                                    }.into_any()
                                } else {
                                    view! {
                                        <span>{glyph}</span>
                                    }.into_any()
                                }}
                            </div>
                        });
                    }
                }
            });
        });

        cells
    };

    view! {
        <div style="max-width:800px;margin:0 auto;padding:1rem;">
            // Header bar
            <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:0.8rem;margin-bottom:1rem;">
                <button
                    class="sc-btn"
                    style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.5rem 1rem;border-radius:6px;cursor:pointer;font-weight:bold;min-height:44px;")
                    on:click=move |_| on_back()
                >
                    "← Back to Setup"
                </button>
                <div style="text-align:right;">
                    <h2 style=format!("margin:0;color:{ACCENT};font-size:1.2rem;font-family:{FONT};")>
                        {if color == Color::White { "White: Queen's Gambit" } else { "Black: Modern Defense" }}
                    </h2>
                    <span style=format!("color:{MUTED};font-size:0.85rem;")>
                        {move || {
                            let idx = active_lvl_idx.get();
                            levels.with_value(|lvls| lvls[idx].title)
                        }}
                    </span>
                </div>
            </div>

            // Level Progress Header
            {move || {
                let p = progress.get();
                let idx = active_lvl_idx.get();
                levels.with_value(|lvls| {
                    let lvl = &lvls[idx];
                    let lvl_pct = lvl.percentage(&p);
                    let mastered = lvl.mastered_count(&p);
                    let total = lvl.total_nodes();

                    view! {
                        <div style=format!("background:{PANEL};border:1px solid {BORDER};border-radius:8px;padding:0.8rem 1rem;margin-bottom:1rem;")>
                            <div style="display:flex;justify-content:space-between;font-size:0.85rem;margin-bottom:0.4rem;">
                                <span style=format!("color:{TEXT};font-weight:bold;")>
                                    {format!("{}: {}/{} moves mastered", lvl.title, mastered, total)}
                                </span>
                                <span style=format!("color:{ACCENT};font-weight:bold;")>
                                    {format!("{lvl_pct}%")}
                                </span>
                            </div>
                            <div
                                role="progressbar"
                                aria-valuenow=lvl_pct
                                aria-valuemin="0"
                                aria-valuemax="100"
                                aria-label="Level progress"
                                style=format!("background:#1a0e0a;height:10px;border-radius:5px;overflow:hidden;border:1px solid {BORDER};")
                            >
                                <div style=format!("background:{ACCENT};height:100%;width:{lvl_pct}%;transition:width 0.3s ease;") />
                            </div>
                        </div>
                    }
                })
            }}

            // Celebration Banner
            {move || {
                level_celebration.get().map(|msg| {
                    view! {
                        <div
                            role="status"
                            style="background:#1b4332;color:#d8f3dc;border:2px solid #52b788;padding:1rem;border-radius:8px;margin-bottom:1rem;text-align:center;font-weight:bold;font-size:1.05rem;"
                        >
                            {msg}
                        </div>
                    }
                })
            }}

            // Opponent Thought Banner
            {move || {
                opponent_msg.get().map(|msg| {
                    view! {
                        <div style=format!("background:#2a1f18;color:{MUTED};border-left:4px solid {ACCENT};padding:0.6rem 0.9rem;border-radius:4px;margin-bottom:0.8rem;font-size:0.85rem;")>
                            {msg}
                        </div>
                    }
                })
            }}

            // Feedback Message Banner
            {move || {
                feedback_msg.get().map(|(is_ok, msg)| {
                    let (bg, border, fg) = if is_ok {
                        ("#1b4332", "#52b788", "#d8f3dc")
                    } else {
                        ("#491111", "#e63946", "#ffccd5")
                    };
                    view! {
                        <div
                            role="alert"
                            style=format!("background:{bg};color:{fg};border:1px solid {border};padding:0.7rem 1rem;border-radius:6px;margin-bottom:0.8rem;font-size:0.9rem;line-height:1.4;")
                        >
                            {msg}
                        </div>
                    }
                })
            }}

            // 8x8 Board Grid
            <div style="display:flex;justify-content:center;margin-bottom:1rem;">
                <div style=format!("border:3px solid {BORDER};border-radius:4px;overflow:hidden;box-shadow:0 4px 12px rgba(0,0,0,0.5);")>
                    <div style="display:grid;grid-template-columns:repeat(8, minmax(36px, 56px));grid-template-rows:repeat(8, minmax(36px, 56px));">
                        {squares_view}
                    </div>
                </div>
            </div>

            // Action controls
            <div style="display:flex;gap:0.8rem;justify-content:center;flex-wrap:wrap;align-items:center;">
                <button
                    class="sc-btn"
                    style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.6rem 1.2rem;border-radius:6px;cursor:pointer;font-weight:bold;min-height:44px;")
                    on:click=move |_| on_hint_click()
                >
                    "💡 Hint"
                </button>
                <button
                    class="sc-btn"
                    style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.6rem 1.2rem;border-radius:6px;cursor:pointer;min-height:44px;")
                    on:click=move |_| reset_drill()
                >
                    "↺ Restart Line"
                </button>

                {move || {
                    if line_complete.get() {
                        view! {
                            <button
                                class="sc-btn"
                                style=format!("background:{ACCENT};color:#1a0e0a;border:none;padding:0.6rem 1.2rem;border-radius:6px;cursor:pointer;font-weight:bold;min-height:44px;")
                                on:click=move |_| reset_drill()
                            >
                                "▶ Next Drill Line"
                            </button>
                        }.into_any()
                    } else {
                        view! { <span /> }.into_any()
                    }
                }}
            </div>
        </div>
    }
}

// ── 3. Trainer Study Screen Component ──────────────────────────────────────

/// Step-by-step interactive walkthrough ("Walk me through it") of all repertoire lines.
#[component]
pub fn TrainerStudyScreen(
    color: Color,
    line_idx: usize,
    on_back: impl Fn() + 'static + Copy,
    on_drill: impl Fn(usize) + 'static + Copy,
) -> impl IntoView {
    let rep = StoredValue::new(repertoire_for_color(color));
    let lines_vec = rep.with_value(|r| extract_lines(r));
    let all_lines = StoredValue::new(lines_vec);
    let initial_idx = line_idx.min(all_lines.with_value(|l| l.len().saturating_sub(1)));
    let active_line_idx = RwSignal::new(initial_idx);
    let step = RwSignal::new(0usize);

    let ranks: Vec<u8> = if color == Color::White {
        (0u8..8).rev().collect()
    } else {
        (0u8..8).collect()
    };
    let files: Vec<u8> = if color == Color::White {
        (0u8..8).collect()
    } else {
        (0u8..8).rev().collect()
    };

    let ranks_sv = StoredValue::new(ranks);
    let files_sv = StoredValue::new(files);
    let on_drill_sv = StoredValue::new_local(on_drill);

    // Board renderer for study mode
    let study_squares_view = move || {
        let l_idx = active_line_idx.get();
        let cur_step = step.get();
        let (pos, lm) = all_lines.with_value(|lines| {
            let line = &lines[l_idx];
            let mut g = GameState::new();
            let mut last_mv = None;
            for i in 0..cur_step.min(line.nodes.len()) {
                let n = &line.nodes[i];
                g.apply_move(n.from, n.to);
                last_mv = Some((n.from, n.to));
            }
            (g, last_mv)
        });

        let mut cells = Vec::with_capacity(64);

        ranks_sv.with_value(|rank_order| {
            files_sv.with_value(|file_order| {
                for &display_rank in rank_order {
                    for &file in file_order {
                        let sq = coords_to_sq(file, display_rank);
                        let (_, rank) = sq_file_rank(sq);
                        let is_light = (file + rank) % 2 == 1;

                        let piece_opt = pos.piece_at(sq);
                        let is_lm = lm.map_or(false, |(from, to)| from == sq || to == sq);

                        let bg = if is_lm {
                            if is_light { LAST_MOVE_TO } else { LAST_MOVE_FROM }
                        } else if is_light {
                            LIGHT_SQ
                        } else {
                            DARK_SQ
                        };

                        let glyph = piece_opt.map_or("", |(c, r)| piece_glyph(c, r));

                        cells.push(view! {
                            <div
                                style=format!(
                                    "background:{bg};width:100%;height:100%;display:flex;align-items:center;justify-content:center;font-size:clamp(1.5rem, 5vw, 2.4rem);user-select:none;"
                                )
                            >
                                <span>{glyph}</span>
                            </div>
                        });
                    }
                }
            });
        });

        cells
    };

    view! {
        <div style="max-width:800px;margin:0 auto;padding:1rem;">
            // Header bar
            <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:0.8rem;margin-bottom:1rem;">
                <button
                    class="sc-btn"
                    style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.5rem 1rem;border-radius:6px;cursor:pointer;font-weight:bold;min-height:44px;")
                    on:click=move |_| on_back()
                >
                    "← Back to Setup"
                </button>
                <div>
                    <h2 style=format!("margin:0;color:{ACCENT};font-size:1.2rem;font-family:{FONT};")>
                        {format!("Study: {}", rep.with_value(|r| r.name))}
                    </h2>
                </div>
            </div>

            // Line Selector
            <div style=format!("background:{PANEL};border:1px solid {BORDER};border-radius:8px;padding:0.8rem 1rem;margin-bottom:1rem;")>
                <label style=format!("display:block;color:{TEXT};font-size:0.85rem;margin-bottom:0.4rem;font-weight:bold;")>
                    "Choose Repertoire Line / Variation:"
                </label>
                <select
                    style=format!("background:#1a0e0a;color:{TEXT};border:1px solid {BORDER};padding:0.5rem;border-radius:4px;width:100%;font-family:{FONT};font-size:0.9rem;")
                    on:change=move |ev| {
                        let val: usize = event_target_value(&ev).parse().unwrap_or(0);
                        active_line_idx.set(val);
                        step.set(0);
                    }
                >
                    {all_lines.with_value(|lines| {
                        lines.iter().enumerate().map(|(idx, l)| {
                            let selected = idx == active_line_idx.get_untracked();
                            view! {
                                <option value=idx selected=selected>
                                    {format!("{}. {}", idx + 1, l.title())}
                                </option>
                            }
                        }).collect_view()
                    })}
                </select>
            </div>

            // Step Explanation Card
            {move || {
                let l_idx = active_line_idx.get();
                let cur_step = step.get();

                all_lines.with_value(|lines| {
                    let line = &lines[l_idx];

                    if cur_step == 0 {
                        view! {
                            <div style=format!("background:{PANEL};border:1px solid {BORDER};border-radius:8px;padding:1rem;margin-bottom:1rem;")>
                                <h3 style=format!("margin:0 0 0.3rem 0;color:{ACCENT};font-size:1.05rem;")>
                                    "Starting Position"
                                </h3>
                                <p style=format!("margin:0;color:{TEXT};font-size:0.9rem;line-height:1.4;")>
                                    "Click 'Next ▶' to step through the moves and read the thought process behind each one."
                                </p>
                            </div>
                        }.into_any()
                    } else if cur_step <= line.nodes.len() {
                        let node = &line.nodes[cur_step - 1];
                        let is_player = node.color == color;
                        let ply = node.ply;
                        let move_num = (ply + 1) / 2;
                        let ply_label = if ply % 2 == 1 { format!("{move_num}. {}", node.san) } else { format!("{move_num}... {}", node.san) };

                        view! {
                            <div style=format!("background:{PANEL};border:1px solid {BORDER};border-radius:8px;padding:1rem;margin-bottom:1rem;")>
                                <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:0.4rem;">
                                    <span style=format!("color:{ACCENT};font-weight:bold;font-size:1.1rem;font-family:{FONT};")>
                                        {ply_label}
                                    </span>
                                    <span style=format!("font-size:0.8rem;background:{BORDER};color:{TEXT};padding:0.2rem 0.5rem;border-radius:4px;")>
                                        {if is_player { "Your Move" } else { "Opponent Reply" }}
                                    </span>
                                </div>
                                <p style=format!("margin:0;color:{TEXT};font-size:0.95rem;line-height:1.4;")>
                                    {if is_player {
                                        node.because
                                    } else {
                                        node.what_trying
                                    }}
                                </p>
                            </div>
                        }.into_any()
                    } else {
                        view! { <span /> }.into_any()
                    }
                })
            }}

            // 8x8 Board Grid
            <div style="display:flex;justify-content:center;margin-bottom:1rem;">
                <div style=format!("border:3px solid {BORDER};border-radius:4px;overflow:hidden;box-shadow:0 4px 12px rgba(0,0,0,0.5);")>
                    <div style="display:grid;grid-template-columns:repeat(8, minmax(36px, 56px));grid-template-rows:repeat(8, minmax(36px, 56px));">
                        {study_squares_view}
                    </div>
                </div>
            </div>

            // Navigation Controls
            <div style="display:flex;gap:0.8rem;justify-content:center;flex-wrap:wrap;align-items:center;">
                <button
                    class="sc-btn"
                    style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.6rem 1.2rem;border-radius:6px;cursor:pointer;font-weight:bold;min-height:44px;")
                    disabled=move || step.get() == 0
                    on:click=move |_| step.update(|s| *s = s.saturating_sub(1))
                >
                    "◀ Back"
                </button>

                <span style=format!("color:{TEXT};font-family:{FONT};padding:0 0.5rem;")>
                    {move || {
                        let l_idx = active_line_idx.get();
                        all_lines.with_value(|lines| {
                            let total = lines[l_idx].nodes.len();
                            format!("Move {} / {}", step.get(), total)
                        })
                    }}
                </span>

                <button
                    class="sc-btn"
                    style=format!("background:{BTN_BG};color:{TEXT};border:1px solid {BORDER};padding:0.6rem 1.2rem;border-radius:6px;cursor:pointer;font-weight:bold;min-height:44px;")
                    disabled=move || {
                        let l_idx = active_line_idx.get();
                        all_lines.with_value(|lines| {
                            step.get() >= lines[l_idx].nodes.len()
                        })
                    }
                    on:click=move |_| step.update(|s| *s += 1)
                >
                    "Next ▶"
                </button>

                <button
                    class="sc-btn"
                    style=format!("background:{ACCENT};color:#1a0e0a;border:none;padding:0.6rem 1.2rem;border-radius:6px;cursor:pointer;font-weight:bold;min-height:44px;")
                    on:click=move |_| on_drill_sv.with_value(|cb| cb(0))
                >
                    "▶ Start Drill"
                </button>
            </div>
        </div>
    }
}
