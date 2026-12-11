//! # trainer_view.rs — Repertoire Trainer UI Components
//!
//! Provides the UI for:
//! 1. **Learn Home Cards**: Repertoire cards for Queen's Gambit (White) and Modern Defense (Black)
//!    with percentage progress bars, level labels, level stars, and action buttons.
//! 2. **Drill Screen**: Interactive drill board. The opponent's replies are auto-played (branch
//!    chosen by `choose_opponent_branch`), correct moves give green feedback and the thought
//!    process, wrong moves snap back and show the hint. A hinted or missed move never earns
//!    streak credit. The drill stops before moves that belong to a still-locked level.
//! 3. **Study Screen** ("Walk me through it"): Step-by-step walkthrough of every repertoire line
//!    with the thought process of each move.
//!
//! Responsive retro brown styling, tap targets >= 44px (board squares included), keyboard-operable
//! squares (Enter / Space), ARIA progressbars and labels.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shakmaty::{Color, Role, Square};

use crate::board::FONT;
use crate::copy_view::CopyBoard;
use crate::layout::{PAGE_MAX_WIDTH, SCREEN_PAD, SP2, SP3};
use crate::game::{GameState, Outcome};
use crate::repertoire::{repertoire_for_color, RepertoireNode};
use crate::setup::random_index;
use crate::trainer::{Level,
    choose_focused_branch, choose_opponent_branch, click_matches_node, level_counts_text, level_just_full,
    level_left_text, is_level_unlocked_in, DrillMode, LOCKED_LEVEL_NOTE, current_active_level, display_targets, display_to,
    drill_level_for_line, expected_player_node, extract_lines, first_line_for_level, line_badge_text, line_ids_through, settled_hash,
    is_level_unlocked, is_node_creditable_in, is_node_offered, level_just_completed,
    levels_for_color, load_progress, normalize_castle_target, off_book_after_player_move,
    off_book_message, overall_percentage, reset_progress, save_progress, storage_writable, unwrap_progress,
    wrap_progress, has_progress, Attempt, ImportError, Progress, EXPORT_FILE_NAME,
    FREE_PRACTICE_POINTER, HINT_RESETS_NOTE, ONE_REPLY_NOTE, no_player_move_message,
};

// ── Palette constants ───────────────────────────────────────────────────────
pub(crate) const PANEL: &str = "#2a1a12";
pub(crate) const BORDER: &str = "#6b3a2a";
pub(crate) const ACCENT: &str = "#c9a96e";
pub(crate) const TEXT: &str = "#f0d9b5";
const BTN_BG: &str = "#6b3a2a";
pub(crate) const MUTED: &str = "#b3a08a";
pub(crate) const LIGHT_SQ: &str = "#f0d9b5";
pub(crate) const DARK_SQ: &str = "#b58863";
pub(crate) const SELECTED: &str = "#f6f669";
pub(crate) const HINT_FROM: &str = "#7b61ff";
pub(crate) const HINT_TO: &str = "#a599ff";
pub(crate) const LAST_MOVE_FROM: &str = "#d9be8c";
pub(crate) const LAST_MOVE_TO: &str = "#e3caa1";

/// Focus rings and disabled look for the trainer's controls (rendered on every trainer screen).
pub(crate) const TRAINER_CSS: &str = "\
.sc-filebtn:focus-within{outline:3px solid #f6f669;outline-offset:2px;}\
.sc-btn:focus-visible,.sc-select:focus-visible{outline:3px solid #f6f669;outline-offset:2px;}\
.sc-sq:focus-visible{outline:3px solid #f6f669;outline-offset:-3px;}\
.sc-btn:disabled{opacity:0.45;cursor:not-allowed;}\
.sc-copy{box-sizing:border-box;min-height:32px;min-width:7.5rem;padding:0 12px;background:transparent;border:1px solid #6b3a2a;font-size:0.75rem;letter-spacing:0.08em;text-transform:uppercase;cursor:pointer;}\
.sc-line-id{box-sizing:border-box;display:inline-flex;align-items:center;min-height:32px;padding:0 12px;}\
@media (pointer:coarse){.sc-copy,.sc-line-id{min-height:44px;}}\
.sc-idrow{display:inline-flex;align-items:center;gap:8px;flex-wrap:wrap;}\
.sc-fade{opacity:1;transition:opacity 600ms ease;}\
.sc-fade[data-fading=\"true\"]{opacity:0;}\
@media (prefers-reduced-motion:reduce){.sc-fade{transition:none;}}";

/// The one button look of every trainer screen (same family as "Start Opening" on the setup
/// screen): primary = filled brown with a gold edge, otherwise a quiet outline.
/// The correct/wrong banner must stay readable for at least this long.
const FEEDBACK_HOLD_MS: u32 = 1000;
/// A correct-move explanation stays fully visible this long ...
pub(crate) const GOOD_FEEDBACK_HOLD_MS: u32 = 7500;
/// ... then fades out (opacity only) over this long and is removed from the DOM.
pub(crate) const FEEDBACK_FADE_MS: u32 = 600;

/// Where a correct-move explanation is, `elapsed_ms` after it was shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GoodPhase {
    Visible,
    Fading,
    Gone,
}

pub(crate) fn good_feedback_phase(elapsed_ms: u32) -> GoodPhase {
    if elapsed_ms < GOOD_FEEDBACK_HOLD_MS {
        GoodPhase::Visible
    } else if elapsed_ms < GOOD_FEEDBACK_HOLD_MS + FEEDBACK_FADE_MS {
        GoodPhase::Fading
    } else {
        GoodPhase::Gone
    }
}

/// Shows a correct-move explanation, then fades and clears it after the hold. A newer message
/// (any kind) or a restart wins: the timer re-checks a generation counter and that the text is
/// still the one it scheduled, so a stale timer never clears newer text. This task has its own
/// two awaits; it is separate from (and never delays) the opponent-move task.
pub(crate) fn show_good_feedback(
    feedback: RwSignal<Option<(bool, String)>>,
    fading: RwSignal<bool>,
    fb_gen: RwSignal<u32>,
    alive: Arc<AtomicBool>,
    text: String,
) {
    fb_gen.update(|g| *g += 1);
    let snap = fb_gen.get_untracked();
    fading.set(false);
    feedback.set(Some((true, text.clone())));
    spawn_local(async move {
        TimeoutFuture::new(GOOD_FEEDBACK_HOLD_MS).await;
        let still = |a: &Arc<AtomicBool>| {
            a.load(Ordering::SeqCst)
                && fb_gen.try_get_untracked() == Some(snap)
                && feedback.try_with_untracked(|f| f.as_ref().is_some_and(|(ok, t)| *ok && *t == text))
                    == Some(true)
        };
        if !still(&alive) {
            return;
        }
        fading.set(true);
        TimeoutFuture::new(FEEDBACK_FADE_MS).await;
        if !still(&alive) {
            return;
        }
        feedback.set(None);
        fading.set(false);
    });
}

/// Opponent reply delay with no banner to protect (the opening move, or after a restart).
const OPPONENT_DELAY_MS: u32 = 450;

/// Delay before the opponent replies. When feedback for the player's move is showing, the reply
/// (which clears it) waits `FEEDBACK_HOLD_MS` plus a small margin for timer jitter.
pub(crate) fn opponent_delay_ms(feedback_visible: bool) -> u32 {
    if feedback_visible {
        FEEDBACK_HOLD_MS + 50
    } else {
        OPPONENT_DELAY_MS
    }
}

/// "Line W07 · #K7Q2M" badge plus a "Copy ID" button. `label` is the line badge text, `hash` the
/// drill hash (empty while the line is not yet settled: then only the label shows, no button).
/// The button copies `#HASH` and says "Copied" for 1.5 s (or "Copy failed"); it never changes size.
#[component]
pub(crate) fn LineTag(
    label: Signal<String>,
    hash: Signal<String>,
    #[prop(optional)] testid: Option<&'static str>,
) -> impl IntoView {
    let state = RwSignal::new(0u8); // 0 idle, 1 copied, 2 failed
    let alive = Arc::new(AtomicBool::new(true));
    {
        let alive = Arc::clone(&alive);
        on_cleanup(move || alive.store(false, Ordering::SeqCst));
    }
    let copy = move |_| {
        let text = format!("#{}", hash.get_untracked());
        let alive = Arc::clone(&alive);
        leptos::task::spawn_local(async move {
            let ok = crate::progress_io::copy_text(&text).await;
            if !alive.load(Ordering::SeqCst) {
                return;
            }
            let _ = state.try_set(if ok { 1 } else { 2 });
            TimeoutFuture::new(1500).await;
            if alive.load(Ordering::SeqCst) {
                let _ = state.try_set(0);
            }
        });
    };
    let tid = testid.unwrap_or("line-id");
    view! {
        <span class="sc-idrow">
            <span
                class="sc-line-id"
                data-testid=tid
                style=format!("border:1px solid {BORDER};color:{ACCENT};font-size:0.8rem;font-weight:bold;")
            >
                {move || {
                    let h = hash.get();
                    if h.is_empty() { label.get() } else { format!("{} \u{b7} #{h}", label.get()) }
                }}
            </span>
            {move || (!hash.get().is_empty()).then(|| view! {
                <button
                    type="button"
                    class="sc-btn sc-copy"
                    data-testid="copy-id"
                    aria-label="Copy ID"
                    style=format!("color:{ACCENT};")
                    on:click=copy.clone()
                >
                    {move || match state.get() { 1 => "Copied", 2 => "Copy failed", _ => "Copy ID" }}
                </button>
            })}
        </span>
    }
}

pub(crate) fn btn_style(primary: bool) -> String {
    let (bg, fg, edge) = if primary { (BTN_BG, TEXT, ACCENT) } else { ("transparent", ACCENT, BORDER) };
    format!(
        "background:{bg};color:{fg};border:1px solid {edge};padding:0.4rem 1rem;min-height:44px;\
         font-size:0.85rem;letter-spacing:0.08em;text-transform:uppercase;cursor:pointer;"
    )
}

/// Each board square is at least 44px; below ~375px of viewport the board scrolls sideways
/// instead of shrinking the squares under the 44px tap-target minimum.
pub(crate) const GRID_STYLE: &str = "display:grid;grid-template-columns:repeat(8, clamp(44px, 11vw, 56px));grid-template-rows:repeat(8, clamp(44px, 11vw, 56px));";

pub(crate) fn piece_glyph(color: Color, role: Role) -> &'static str {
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

pub(crate) fn coords_to_sq(file: u8, rank: u8) -> Square {
    Square::from_coords(
        shakmaty::File::new(file.into()),
        shakmaty::Rank::new(rank.into()),
    )
}

/// Display order (file, rank) of the 64 squares, from the viewpoint of `color`.
pub(crate) fn display_order(color: Color) -> Vec<(u8, u8)> {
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
    ranks
        .iter()
        .flat_map(|&r| files.iter().map(move |&f| (f, r)))
        .collect()
}

pub(crate) fn is_light_square(file: u8, rank: u8) -> bool {
    (file + rank) % 2 == 1
}

// ── 1. Learn Home Cards Component ──────────────────────────────────────────

/// One level row (title, counts, Drill / Finish buttons). `testid` is `level-row` inside the
/// "All levels" list and `current-level` for the always-visible current level.
fn level_row<D>(
    color: Color,
    idx: usize,
    levels: &[Level],
    p: &Progress,
    drill_sv: StoredValue<D, LocalStorage>,
    testid: &'static str,
) -> AnyView
where
    D: Fn(Color, usize, DrillMode) + 'static,
{
    let lvl = &levels[idx];
    let unlocked = is_level_unlocked_in(levels, idx, p);
    let full = lvl.is_full(p);
    let title = lvl.title;
    let counts = level_counts_text(lvl, p);
    let left = level_left_text(lvl, p);
    let state = if !unlocked { "locked" } else if full { "full" } else { "open" };
    let note = (!unlocked).then_some(LOCKED_LEVEL_NOTE);
    let inner = view! {
        <div style="display:flex;justify-content:space-between;gap:12px;flex-wrap:wrap;font-size:0.8rem;">
            <span style=format!("color:{};", if unlocked { TEXT } else { MUTED })>
                {if unlocked { title.to_string() } else { format!("🔒 {title}") }}
            </span>
            <span data-testid="level-counts" style=format!("color:{MUTED};")>
                {format!("{counts} · {left}")}
            </span>
        </div>
        <div style=format!("display:flex;gap:{SP2};flex-wrap:wrap;")>
            <span title=note>
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    disabled=!unlocked
                    title=note
                    aria-label=format!("Drill this level: Level {}", idx + 1)
                    on:click=move |_| drill_sv.with_value(|cb| cb(color, idx, DrillMode::Level))
                >
                    "Drill this level"
                </button>
            </span>
            {(unlocked && !full).then(|| view! {
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    aria-label=format!("Finish this level: Level {}", idx + 1)
                    on:click=move |_| drill_sv.with_value(|cb| cb(color, idx, DrillMode::Finish))
                >
                    "Finish this level"
                </button>
            })}
        </div>
    };
    let style = format!("border-top:1px solid {BORDER};padding-top:{SP2};display:flex;flex-direction:column;gap:{SP2};");
    let level_attr = (idx + 1).to_string();
    if testid == "current-level" {
        view! { <div data-testid=testid data-level=level_attr data-state=state style=style>{inner}</div> }.into_any()
    } else {
        view! { <li data-testid=testid data-level=level_attr data-state=state style=style>{inner}</li> }.into_any()
    }
}

/// One repertoire card (shared by White and Black).
fn rep_card<D, S>(
    color: Color,
    progress: RwSignal<Progress>,
    drill_sv: StoredValue<D, LocalStorage>,
    study_sv: StoredValue<S, LocalStorage>,
) -> impl IntoView
where
    D: Fn(Color, usize, DrillMode) + 'static,
    S: Fn(Color, usize) + 'static,
{
    let (badge, heading, blurb, bar_label) = if color == Color::White {
        (
            "White Repertoire",
            "Play White: Queen's Gambit",
            "1.d4 and 2.c4, then one reliable answer to each of Black's main replies.",
            "Queen's Gambit overall progress",
        )
    } else {
        (
            "Black Repertoire",
            "Play Black: Modern Defense",
            "Universal ...g6, ...Bg7, ...d6 setup against 1.e4, 1.d4, 1.c4, and 1.Nf3.",
            "Modern Defense overall progress",
        )
    };

    // Kept outside the reactive closure so the choice survives progress updates.
    let all_open = RwSignal::new(false);
    let list_id = if color == Color::White { "sc-levels-white" } else { "sc-levels-black" };

    move || {
        let p = progress.get();
        let pct = overall_percentage(color, &p);
        let levels = levels_for_color(color);
        let total_levels = levels.len();
        let active_idx = current_active_level(color, &p);
        let current_idx = active_idx;
        let active_lvl = &levels[active_idx];
        let lvl_pct = active_lvl.percentage(&p);
        let short_title = active_lvl
            .title
            .split_once(": ")
            .map_or(active_lvl.title, |(_, t)| t);

        view! {
            <div
                data-tour=if color == Color::White { "learn-white" } else { "learn-black" }
                style=format!("background:{PANEL};border:1px solid {BORDER};padding:0.8rem 1rem;display:flex;flex-direction:column;gap:12px;")
            >
                <div style="display:flex;justify-content:space-between;align-items:flex-start;">
                    <div>
                        <span style=format!("display:block;color:{MUTED};font-size:0.7rem;letter-spacing:0.1em;text-transform:uppercase;margin-bottom:0.2rem;")>
                            {badge}
                        </span>
                        <h3 style=format!("margin:0;color:{ACCENT};font-size:0.95rem;font-weight:bold;font-family:{FONT};")>
                            {heading}
                        </h3>
                    </div>
                    <span style=format!("font-size:0.9rem;font-weight:bold;color:{TEXT};font-family:{FONT};white-space:nowrap;margin-left:0.6rem;")>
                        {format!("{pct}% overall")}
                    </span>
                </div>

                <p style=format!("margin:0;color:{TEXT};font-size:0.8rem;opacity:0.85;")>{blurb}</p>

                <div
                    data-tour=if color == Color::White { "progress-white" } else { "progress-black" }
                    style="display:flex;flex-direction:column;gap:12px;"
                >
                // Progress Bar
                <div>
                    <div style="display:flex;justify-content:space-between;gap:12px;font-size:0.8rem;margin-bottom:0.3rem;">
                        <span style=format!("color:{TEXT};")>
                            {format!("Level {} of {}: {}", active_idx + 1, total_levels, short_title)}
                        </span>
                        <span style=format!("color:{ACCENT};font-weight:bold;")>
                            {format!("this level {lvl_pct}%")}
                        </span>
                    </div>
                    <div
                        role="progressbar"
                        aria-valuenow=pct
                        aria-valuemin="0"
                        aria-valuemax="100"
                        aria-label=bar_label
                        style=format!("background:#1a0e0a;height:10px;overflow:hidden;border:1px solid {BORDER};")
                    >
                        <div style=format!("background:{ACCENT};height:100%;width:{pct}%;transition:width 0.3s ease;") />
                    </div>
                    <p
                        class="sc-hint-resets-note"
                        style=format!("margin:0.3rem 0 0 0;color:{MUTED};font-size:0.7rem;")
                    >
                        {HINT_RESETS_NOTE}
                    </p>
                </div>

                // Level star indicators
                <div style="display:flex;gap:0.3rem;align-items:center;">
                    {levels.iter().enumerate().map(|(idx, lvl)| {
                        let unlocked = is_level_unlocked(color, idx, &p);
                        let complete = lvl.is_complete(&p);
                        let (icon, state) = if complete {
                            ("★", "complete")
                        } else if unlocked {
                            ("☆", "unlocked")
                        } else {
                            ("🔒", "locked")
                        };
                        let tint = if complete { ACCENT } else if unlocked { TEXT } else { MUTED };
                        view! {
                            <span
                                role="img"
                                aria-label=format!("{}: {}", lvl.title, state)
                                style=format!("color:{tint};font-size:1rem;")
                                title=lvl.title
                            >
                                {icon}
                            </span>
                        }
                    }).collect_view()}
                </div>

                // Current level (always visible) plus a disclosure with every level.
                <div data-testid="current-level-wrap" style="display:flex;flex-direction:column;gap:12px;">
                    {level_row(color, current_idx, &levels, &p, drill_sv, "current-level")}
                    <button
                        class="sc-btn"
                        style=btn_style(false)
                        aria-expanded=move || if all_open.get() { "true" } else { "false" }
                        aria-controls=list_id
                        data-testid="all-levels-toggle"
                        on:click=move |_| all_open.update(|o| *o = !*o)
                    >
                        {move || format!("{} All levels ({})", if all_open.get() { "▾" } else { "▸" }, total_levels)}
                    </button>
                    <ul
                        id=list_id
                        aria-label=format!("{heading} levels")
                        style=format!("list-style:none;margin:0;padding:0;flex-direction:column;gap:{SP2};")
                        style:display=move || if all_open.get() { "flex" } else { "none" }
                    >
                        {(0..total_levels).map(|idx| level_row(color, idx, &levels, &p, drill_sv, "level-row")).collect_view()}
                    </ul>
                </div>
                </div>

                // Buttons
                <div style="display:flex;gap:12px;margin-top:auto;flex-wrap:wrap;">
                    <button
                        class="sc-btn"
                        style=format!("{}flex:1;", btn_style(true))
                        on:click=move |_| drill_sv.with_value(|cb| cb(color, active_idx, DrillMode::Continue))
                    >
                        "▶ Continue Drill"
                    </button>
                    <button
                        class="sc-btn"
                        style=btn_style(false)
                        on:click=move |_| study_sv.with_value(|cb| cb(color, first_line_for_level(color, active_idx)))
                    >
                        "📖 Study Lines"
                    </button>
                </div>
            </div>
        }
    }
}

/// Renders the prominent Repertoire Trainer cards for Queen's Gambit and Modern Defense.
#[component]
pub fn LearnHomeCards(
    progress: RwSignal<Progress>,
    on_start_drill: impl Fn(Color, usize, DrillMode) + 'static + Copy,
    on_start_study: impl Fn(Color, usize) + 'static + Copy,
    on_start_pool: impl Fn() + 'static + Copy,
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
        <style>{TRAINER_CSS}</style>
        <section
            aria-label="Repertoire Trainer"
            style=format!(
                "width:100%;"
            )
        >
            <div style="display:flex;justify-content:space-between;align-items:flex-start;flex-wrap:wrap;gap:0.4rem 0.8rem;margin-bottom:0.6rem;">
                <div>
                    <h2 style=format!("margin:0 0 0.3rem 0;color:{ACCENT};font-size:0.85rem;font-weight:bold;letter-spacing:0.1em;text-transform:uppercase;font-family:{FONT};")>
                        "★ Repertoire Trainer"
                    </h2>
                    <p style=format!("margin:0;color:{TEXT};font-size:0.8rem;opacity:0.9;")>
                        "Master one opening for White and one for Black with repeated practice & explanations."
                    </p>
                    <p
                        id="sc-one-reply-note"
                        style=format!("margin:0.2rem 0 0 0;color:{MUTED};font-size:0.72rem;")
                    >
                        {ONE_REPLY_NOTE}
                    </p>
                    <p
                        id="sc-free-practice-pointer"
                        style=format!("margin:0.2rem 0 0 0;color:{MUTED};font-size:0.72rem;")
                    >
                        {FREE_PRACTICE_POINTER}
                    </p>
                </div>
                <div>
                    {move || {
                        if show_reset_confirm.get() {
                            view! {
                                <div style="display:flex;align-items:center;flex-wrap:wrap;gap:0.5rem;">
                                    <span style="color:#ff8a8a;font-size:0.85rem;">"Reset all progress?"</span>
                                    <button
                                        class="sc-btn"
                                        style="background:#c92a2a;color:#fff;border:none;padding:0.3rem 0.8rem;cursor:pointer;font-weight:bold;min-height:44px;"
                                        on:click=move |_| handle_reset()
                                    >
                                        "Yes, Reset"
                                    </button>
                                    <button
                                        class="sc-btn"
                                        style=btn_style(false)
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
                                    style=format!("background:transparent;color:{MUTED};border:0;text-decoration:underline;padding:0.4rem 0.2rem;cursor:pointer;font-size:0.8rem;min-height:44px;")
                                    on:click=move |_| show_reset_confirm.set(true)
                                >
                                    "↺ Reset progress"
                                </button>
                            }.into_any()
                        }
                    }}
                </div>
            </div>

            <div style="display:grid;grid-template-columns:repeat(auto-fit, minmax(min(280px, 100%), 1fr));gap:0.75rem;">
                {rep_card(Color::White, progress, drill_sv, study_sv)}
                {rep_card(Color::Black, progress, drill_sv, study_sv)}
            </div>

            // Random pool: a free quiz over random repertoire lines (no Learn progress).
            <div style=format!("display:flex;align-items:center;gap:12px;flex-wrap:wrap;margin-top:0.75rem;border-top:1px solid {BORDER};padding-top:0.75rem;")>
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    on:click=move |_| on_start_pool()
                >
                    "🎲 Random pool"
                </button>
                <span style=format!("color:{MUTED};font-size:0.8rem;")>
                    "A random sample of whole opening lines. Three clean runs in a row remove one. Does not change your progress."
                </span>
            </div>

            <ProgressRow progress=progress />
        </section>
    }
}

/// "Your progress": where it is saved, plus Download and Restore. Plain style, one typeface.
///
/// - Status line: "Saved on this device" and the last-saved time (`Progress::saved_at`), or a
///   `role=alert` note when the browser refuses to store anything.
/// - Download: the `wrap_progress` JSON as `simple-chess-progress.json`.
/// - Restore: a file input; the file is validated by `unwrap_progress` first, and a bad file
///   shows a `role=alert` error and changes nothing. If progress already exists an inline
///   confirm row asks before it is replaced.
#[component]
fn ProgressRow(progress: RwSignal<Progress>) -> impl IntoView {
    let storage_ok = RwSignal::new(storage_writable());
    let error = RwSignal::new(Option::<String>::None);
    let done = RwSignal::new(Option::<String>::None);
    // A validated file waiting for the user's "Yes, replace".
    let pending = RwSignal::new(Option::<Progress>::None);

    // Stores `p` and shows it on the cards. Never leaves the old progress half-overwritten:
    // if the browser refuses, the cards still show the restored data and the alert says so.
    let apply = move |p: Progress| {
        let saved = save_progress(&p);
        progress.set(if saved { crate::trainer::load_progress() } else { p });
        storage_ok.set(saved);
        pending.set(None);
        error.set(None);
        done.set(Some(if saved {
            "Progress restored.".to_string()
        } else {
            "Progress restored for this visit only: the browser would not save it.".to_string()
        }));
    };

    let on_text = move |text: String| match unwrap_progress(&text) {
        Err(e) => {
            pending.set(None);
            done.set(None);
            error.set(Some(e.to_string()));
        }
        Ok(p) => {
            error.set(None);
            done.set(None);
            if has_progress(&progress.get_untracked()) {
                pending.set(Some(p));
            } else {
                apply(p);
            }
        }
    };

    let on_file = move |ev: leptos::ev::Event| {
        let Some(file) = crate::progress_io::take_selected_file(&ev) else { return };
        spawn_local(async move {
            match crate::progress_io::read_text(file).await {
                Ok(text) => on_text(text),
                Err(e) => {
                    pending.set(None);
                    done.set(None);
                    error.set(Some(ImportError::to_string(&e)));
                }
            }
        });
    };

    let link_btn = format!(
        "background:transparent;color:{ACCENT};border:1px solid {BORDER};padding:0.3rem 0.8rem;\
         min-height:44px;font-size:0.8rem;letter-spacing:0.06em;cursor:pointer;display:inline-flex;\
         align-items:center;position:relative;box-sizing:border-box;"
    );

    view! {
        <section
            aria-label="Your progress"
            style=format!("margin-top:0.9rem;padding-top:0.6rem;border-top:1px solid {BORDER};")
        >
            <h3 style=format!("margin:0 0 0.3rem 0;color:{ACCENT};font-size:0.8rem;letter-spacing:0.08em;text-transform:uppercase;")>
                "Your progress"
            </h3>
            <p
                role="status"
                data-testid="progress-status"
                style=format!("margin:0 0 0.5rem 0;color:{TEXT};font-size:0.8rem;")
            >
                {move || {
                    let at = progress.get().saved_at;
                    if !storage_ok.get() {
                        "Not saved on this device right now.".to_string()
                    } else if at > 0.0 {
                        format!("Saved on this device \u{b7} last saved {}", crate::progress_io::format_time(at))
                    } else {
                        "Saved on this device \u{b7} nothing saved yet".to_string()
                    }
                }}
            </p>
            {move || (!storage_ok.get()).then(|| view! {
                <p role="alert" style="margin:0 0 0.5rem 0;color:#ff8a8a;font-size:0.8rem;">
                    "\u{26a0} Your browser refused to save progress (storage is off or full). \
                     Use Download progress to keep a copy."
                </p>
            })}
            <div style="display:flex;gap:12px;flex-wrap:wrap;align-items:center;">
                <button
                    class="sc-btn"
                    style=link_btn.clone()
                    on:click=move |_| {
                        let p = progress.get_untracked();
                        crate::progress_io::download_text(EXPORT_FILE_NAME, &wrap_progress(&p));
                    }
                >
                    "Download progress"
                </button>
                <label class="sc-btn sc-filebtn" style=link_btn.clone()>
                    "Restore progress"
                    <input
                        type="file"
                        accept=".json,application/json"
                        aria-label="Restore progress"
                        style="position:absolute;inset:0;width:100%;height:100%;opacity:0;cursor:pointer;"
                        on:change=on_file
                    />
                </label>
            </div>
            {move || pending.get().map(|p| view! {
                <div style="display:flex;align-items:center;flex-wrap:wrap;gap:0.5rem;margin-top:0.5rem;">
                    <span style="color:#ff8a8a;font-size:0.85rem;">
                        "Replace your current progress with this file?"
                    </span>
                    <button
                        class="sc-btn"
                        style=btn_style(true)
                        on:click=move |_| apply(p.clone())
                    >
                        "Yes, replace"
                    </button>
                    <button
                        class="sc-btn"
                        style=btn_style(false)
                        on:click=move |_| pending.set(None)
                    >
                        "Cancel"
                    </button>
                </div>
            })}
            {move || error.get().map(|msg| view! {
                <p role="alert" data-testid="restore-error" style="margin:0.5rem 0 0 0;color:#ffccd5;background:#491111;border:1px solid #e63946;padding:0.5rem 0.8rem;font-size:0.85rem;">
                    {msg}
                </p>
            })}
            {move || done.get().map(|msg| view! {
                <p role="status" data-testid="restore-done" style=format!("margin:0.5rem 0 0 0;color:{TEXT};font-size:0.85rem;")>
                    {msg}
                </p>
            })}
        </section>
    }
}

// ── 2. Trainer Drill Screen Component ──────────────────────────────────────

/// The drilling screen where the user plays repertoire moves against automated opponent branches.
#[component]
pub fn TrainerDrillScreen(
    color: Color,
    level_idx: usize,
    mode: DrillMode,
    on_back: impl Fn() + 'static + Copy,
) -> impl IntoView {
    let rep = StoredValue::new(repertoire_for_color(color));
    let levels = StoredValue::new(levels_for_color(color));
    let level_count = levels.with_value(|lvls| lvls.len());
    let active_lvl_idx = RwSignal::new(level_idx.min(level_count.saturating_sub(1)));
    let progress = RwSignal::new(load_progress());

    // Game state signals
    let game = RwSignal::new(GameState::new());
    let selected = RwSignal::new(Option::<Square>::None);
    let reachable = RwSignal::new(Vec::<Square>::new());
    let last_move = RwSignal::new(Option::<(Square, Square)>::None);
    let hint_active = RwSignal::new(false);
    let feedback_msg = RwSignal::new(Option::<(bool, String)>::None); // (is_success, text)
    let feedback_fading = RwSignal::new(false);
    let feedback_gen = RwSignal::new(0u32);
    let opponent_msg = RwSignal::new(Option::<String>::None);
    let line_complete = RwSignal::new(false);
    // Set when a book move for the opponent cannot be applied (should not happen).
    let apply_failed = RwSignal::new(false);
    // Set when the browser refused to store the progress (shown as a small, non-blocking note).
    let save_failed = RwSignal::new(false);
    let back_sv = StoredValue::new_local(on_back);
    // (text, has_next_level)
    let level_celebration = RwSignal::new(Option::<(String, bool)>::None);
    let generation = RwSignal::new(0u32);
    // Cleared when the screen is left, so a pending opponent move never touches disposed signals.
    let alive = Arc::new(AtomicBool::new(true));
    {
        let alive = Arc::clone(&alive);
        on_cleanup(move || alive.store(false, Ordering::SeqCst));
    }
    let alive_sv = StoredValue::new(Arc::clone(&alive));
    // Whether a hint or a miss already happened on the move being played (no credit then).
    let attempt = RwSignal::new(Attempt::default());

    // Last repertoire node played in the current drill line (None = start position)
    let current_node = RwSignal::new(Option::<RepertoireNode>::None);

    // The player's next repertoire move after `cur`, or None when the line ends for this level
    // (no more moves, or the next move belongs to a later level or to a level that is locked
    // right now, e.g. re-locked by a hint on an earlier level).
    let target_for = move |cur: Option<RepertoireNode>| -> Option<RepertoireNode> {
        let node = rep.with_value(|r| expected_player_node(r, cur.as_ref()).cloned())?;
        let lvl = active_lvl_idx.get_untracked();
        let p = progress.get_untracked();
        if levels.with_value(|l| is_node_offered(l, &node.id, lvl, &p)) {
            Some(node)
        } else {
            None
        }
    };

    // Helper to start/reset the drill
    let reset_drill = move || {
        generation.update(|g| *g += 1);
        game.set(GameState::new());
        selected.set(None);
        reachable.set(Vec::new());
        last_move.set(None);
        hint_active.set(false);
        feedback_gen.update(|g| *g += 1);
        feedback_fading.set(false);
        feedback_msg.set(None);
        opponent_msg.set(None);
        line_complete.set(false);
        apply_failed.set(false);
        save_failed.set(false);
        level_celebration.set(None);
        attempt.set(Attempt::default());
        current_node.set(None);
    };

    // It is the player's turn but the book offers no move (the next move is in a locked or later
    // level): say so and complete the line instead of leaving a dead board.
    let end_line_without_move = move || {
        opponent_msg.set(Some(no_player_move_message()));
        line_complete.set(true);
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
            if !line_complete.get_untracked() && target_for(current_node.get_untracked()).is_none() {
                end_line_without_move();
            }
            return;
        }
        if line_complete.get_untracked() {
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
            opponent_msg.set(Some(off_book_after_player_move()));
            line_complete.set(true);
            return;
        }

        // Pick among the level's unmastered branches (weighted to the lowest streaks, random
        // tie-break; no branch is ever starved).
        let chosen = {
            let p = progress.get_untracked();
            let roll = random_index(1_000_000) as u32;
            // "Drill this level" / "Finish this level" stay on branches holding that level's moves.
            let idx = levels
                .with_value(|all| {
                    if mode.is_focused() {
                        choose_focused_branch(&candidates, color, all, lvl_i, &p, roll)
                    } else {
                        choose_opponent_branch(&candidates, color, all, lvl_i, &p, roll)
                    }
                })
                .unwrap_or(0);
            candidates[idx].clone()
        };

        // A banner for the player's move is on screen: keep it up for `FEEDBACK_HOLD_MS` first.
        let delay_ms = opponent_delay_ms(feedback_msg.get_untracked().is_some());
        let alive = Arc::clone(&alive);
        spawn_local(async move {
            TimeoutFuture::new(delay_ms).await;
            // Leaving the screen disposes the signals below: do nothing then.
            if !alive.load(Ordering::SeqCst) {
                return;
            }
            // Double-move guards: a restart or a second effect run must not play this move.
            if generation.try_get_untracked() != Some(gen_snap) {
                return;
            }
            let mut g = game.get_untracked();
            if g.turn() == color {
                return;
            }

            if g.apply_move(chosen.from, chosen.to) {
                let mut note = format!(
                    "{} plays {}: {}",
                    if color == Color::White { "Black" } else { "White" },
                    chosen.san,
                    chosen.what_trying
                );
                current_node.set(Some(chosen.clone()));
                if chosen.children.is_empty() {
                    note = off_book_message(
                        if color == Color::White { "Black" } else { "White" },
                        &chosen.san,
                    );
                    line_complete.set(true);
                } else if target_for(Some(chosen.clone())).is_none() {
                    note.push_str(
                        " — the rest of this line is in a level that is locked right now \
                         (it opens when the earlier levels are mastered).",
                    );
                    line_complete.set(true);
                }
                last_move.set(Some((chosen.from, display_to(&chosen))));
                // A correct-move explanation stays up for its own hold (it fades by itself);
                // an old wrong/hint banner belongs to the previous move: clear it.
                if feedback_msg.with_untracked(|f| f.as_ref().is_some_and(|(ok, _)| !*ok)) {
                    feedback_msg.set(None);
                }
                opponent_msg.set(Some(note));
                game.set(g);
            } else {
                opponent_msg.set(Some(format!(
                    "Something went wrong: the book move {} could not be played here, so the \
                     drill stopped. Go back to Learn and start again.",
                    chosen.san
                )));
                apply_failed.set(true);
                line_complete.set(true);
            }
        });
    });

    // Plays the repertoire move `target` for the player (a correct click).
    let play_correct = move |state: GameState, target: RepertoireNode| {
        let mut g = state;
        g.apply_move(target.from, target.to);

        let before = progress.get_untracked();
        let mut p = before.clone();
        let mut att = attempt.get_untracked();
        let assisted = att.is_assisted();
        let cur_lvl = active_lvl_idx.get_untracked();
        let creditable = levels.with_value(|l| is_node_creditable_in(l, &target.id, &p));

        // A locked level neither credits nor penalises (the drill does not offer such a
        // move; this is the safety net). `correct_gated` also resets the attempt.
        att.correct_gated(&mut p, &target.id, creditable);
        attempt.set(att);
        let completed = levels
            .with_value(|l| level_just_completed(l, cur_lvl, &target.id, &before, &p));
        // "Finish this level": announce the moment the level reaches 100%.
        let reached_full = mode == DrillMode::Finish
            && levels.with_value(|l| level_just_full(l, cur_lvl, &target.id, &before, &p));
        save_failed.set(!save_progress(&p));
        progress.set(p);

        selected.set(None);
        reachable.set(Vec::new());
        hint_active.set(false);
        last_move.set(Some((target.from, display_to(&target))));
        let good_text = if assisted {
                format!(
                    "✓ Correct! (No streak credit: you used a hint or missed this move.) {}",
                    target.because
                )
            } else if !creditable {
                format!(
                    "✓ Correct! (No streak credit: earlier levels are not yet mastered.) {}",
                    target.because
                )
            } else {
                format!("✓ Correct! {}", target.because)
            };
        show_good_feedback(feedback_msg, feedback_fading, feedback_gen, alive_sv.get_value(), good_text);
        current_node.set(Some(target.clone()));
        game.set(g);

        // The banner is for the level being drilled, and only for the move that completed it.
        if reached_full {
            level_celebration.set(Some(if cur_lvl + 1 < level_count {
                (
                    format!("★ Level {} is at 100%. Every move of it is mastered.", cur_lvl + 1),
                    true,
                )
            } else {
                (
                    format!("🏆 Level {} is at 100%. Every move of it is mastered.", cur_lvl + 1),
                    false,
                )
            }));
        } else if completed {
            level_celebration.set(Some(if cur_lvl + 1 < level_count {
                (
                    format!(
                        "🎉 Level {} complete (90%+)! Level {} unlocked.",
                        cur_lvl + 1,
                        cur_lvl + 2
                    ),
                    true,
                )
            } else {
                (
                    format!(
                        "🏆 Level {} complete (90%+)! That completes every level of this repertoire.",
                        cur_lvl + 1
                    ),
                    false,
                )
            }));
        }
    };

    // Handle user square clicks / key presses
    let on_square_click = move |sq: Square| {
        let state = game.get_untracked();
        if state.turn() != color
            || state.outcome() != Outcome::InProgress
            || line_complete.get_untracked()
        {
            return;
        }

        let is_own = |s: Square| matches!(state.piece_at(s), Some((c, _)) if c == color);
        let select = |s: Square| {
            selected.set(Some(s));
            reachable.set(display_targets(&state, s));
        };
        let deselect = || {
            selected.set(None);
            reachable.set(Vec::new());
        };

        let Some(from_sq) = selected.get_untracked() else {
            if is_own(sq) {
                select(sq);
            }
            return;
        };

        if from_sq == sq {
            deselect();
            return;
        }

        // Legality first: castling is king -> rook square internally, and the player may click
        // either the king's destination (g/c file) or the rook.
        let to_sq = normalize_castle_target(&state, from_sq, sq);
        if !state.reachable_squares(from_sq).contains(&to_sq) {
            if is_own(sq) {
                select(sq);
            } else {
                deselect();
            }
            return;
        }

        let Some(target) = target_for(current_node.get_untracked()) else {
            end_line_without_move();
            return;
        };

        if click_matches_node(&state, &target, from_sq, sq) {
            // Correct move played!
            play_correct(state.clone(), target);
        } else {
            // Wrong move: reject (snap back), auto-show hint, reset streak, no credit for the
            // correct move that follows.
            deselect();
            hint_active.set(true);

            let mut p = progress.get_untracked();
            let mut att = attempt.get_untracked();
            let creditable = levels.with_value(|l| is_node_creditable_in(l, &target.id, &p));
            att.wrong_gated(&mut p, &target.id, creditable);
            attempt.set(att);
            save_failed.set(!save_progress(&p));
            progress.set(p);

            feedback_msg.set(Some((
                false,
                format!(
                    "✗ Not the repertoire move. Play {}: {}",
                    target.san, target.because
                ),
            )));
        }
    };

    let on_square_click_sv = StoredValue::new_local(on_square_click);

    // Hint button handler (only meaningful on the player's turn)
    let on_hint_click = move || {
        let state = game.get_untracked();
        if state.turn() != color
            || state.outcome() != Outcome::InProgress
            || line_complete.get_untracked()
        {
            return;
        }
        if let Some(target) = target_for(current_node.get_untracked()) {
            hint_active.set(true);
            let mut att = attempt.get_untracked();
            let mut p = progress.get_untracked();
            let creditable = levels.with_value(|l| is_node_creditable_in(l, &target.id, &p));
            att.hint_gated(&mut p, &target.id, creditable);
            attempt.set(att);
            save_failed.set(!save_progress(&p));
            progress.set(p);
            feedback_msg.set(Some((
                false,
                format!(
                    "💡 Hint: Play {}. {} (No streak credit for this move.)",
                    target.san, target.because
                ),
            )));
        } else {
            end_line_without_move();
        }
    };

    // Hint squares (from, to): only on the player's turn.
    let hint_squares = Memo::new(move |_| {
        if game.with(|g| g.turn()) != color || line_complete.get() {
            return (None, None);
        }
        match target_for(current_node.get()) {
            Some(t) => (Some(t.from), Some(display_to(&t))),
            None => (None, None),
        }
    });

    // The 64 squares are created once and stay in the DOM (so keyboard focus survives a move);
    // each square's look is a reactive function of the game signals.
    let squares = display_order(color)
        .into_iter()
        .map(|(file, rank)| {
            let sq = coords_to_sq(file, rank);
            let light = is_light_square(file, rank);
            let piece = move || game.with(|g| g.piece_at(sq));

            let bg = move || {
                let (hint_from, hint_to) = hint_squares.get();
                let hint_on = hint_active.get();
                let is_lm = last_move.get().map_or(false, |(f, t)| f == sq || t == sq);
                if hint_on && hint_from == Some(sq) {
                    HINT_FROM
                } else if hint_on && hint_to == Some(sq) {
                    HINT_TO
                } else if selected.get() == Some(sq) {
                    SELECTED
                } else if is_lm {
                    if light { LAST_MOVE_TO } else { LAST_MOVE_FROM }
                } else if light {
                    LIGHT_SQ
                } else {
                    DARK_SQ
                }
            };

            view! {
                <div
                    class="sc-sq"
                    role="button"
                    tabindex="0"
                    aria-label=move || format!(
                        "{}: {}",
                        sq,
                        piece().map_or("empty".to_string(), |(c, r)| format!("{:?} {:?}", c, r))
                    )
                    aria-pressed=move || (selected.get() == Some(sq)).to_string()
                    style=move || format!(
                        "background:{};width:100%;height:100%;min-width:44px;min-height:44px;box-sizing:border-box;display:flex;align-items:center;justify-content:center;font-size:clamp(1.5rem, 5vw, 2.4rem);cursor:pointer;user-select:none;position:relative;",
                        bg()
                    )
                    on:click=move |_| on_square_click_sv.with_value(|cb| cb(sq))
                    on:keydown=move |ev| {
                        let key = ev.key();
                        if key == "Enter" || key == " " {
                            ev.prevent_default();
                            on_square_click_sv.with_value(|cb| cb(sq));
                        }
                    }
                >
                    {move || {
                        let p = piece();
                        if p.is_none() && reachable.with(|r| r.contains(&sq)) {
                            view! {
                                <div style="width:12px;height:12px;border-radius:50%;background:rgba(0,0,0,0.25);" />
                            }.into_any()
                        } else {
                            view! {
                                <span>{p.map_or("", |(c, r)| piece_glyph(c, r))}</span>
                            }.into_any()
                        }
                    }}
                </div>
            }
        })
        .collect_view();

    view! {
        <style>{TRAINER_CSS}</style>
        <div style=format!("max-width:{PAGE_MAX_WIDTH};margin:0 auto;padding:{SCREEN_PAD};box-sizing:border-box;font-family:{FONT};")>
            // Header bar
            <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;margin-bottom:16px;">
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    on:click=move |_| on_back()
                >
                    "← Back to Setup"
                </button>
                <div style="text-align:right;">
                    <h1 style=format!("margin:0;color:{ACCENT};font-size:1.1rem;letter-spacing:0.1em;text-transform:uppercase;font-family:{FONT};")>
                        {if color == Color::White { "White: Queen's Gambit" } else { "Black: Modern Defense" }}
                    </h1>
                    <div style=format!("display:flex;justify-content:flex-end;align-items:center;flex-wrap:wrap;gap:{SP2} {SP3};margin-top:{SP2};")>
                        <span style=format!("color:{MUTED};font-size:0.85rem;")>
                            {move || {
                                let idx = active_lvl_idx.get();
                                levels.with_value(|lvls| lvls[idx].title)
                            }}
                        </span>
                        <LineTag
                        label=Signal::derive(move || {
                            let node = current_node.get();
                            line_badge_text(&line_ids_through(color, node.as_ref().map(|n| n.id.as_str())))
                        })
                        hash=Signal::derive(move || {
                            let node = current_node.get();
                            settled_hash(color, node.as_ref().map(|n| n.id.as_str())).unwrap_or_default()
                        })
                    />
                    </div>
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
                        <div style="margin-bottom:12px;min-height:5.6rem;">
                            <div style="display:flex;justify-content:space-between;font-size:0.85rem;margin-bottom:8px;">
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
                                style=format!("background:#1a0e0a;height:10px;overflow:hidden;border:1px solid {BORDER};")
                            >
                                <div style=format!("background:{ACCENT};height:100%;width:{lvl_pct}%;transition:width 0.3s ease;") />
                            </div>
                            <p
                                class="sc-hint-resets-note"
                                style=format!("margin:0.3rem 0 0 0;color:{MUTED};font-size:0.75rem;")
                            >
                                {HINT_RESETS_NOTE}
                            </p>
                        </div>
                    }
                })
            }}

            // Reserved banner area: celebration, opponent note, errors, feedback and the save note
            // all appear here, so showing or hiding one never moves the board below.
            <div class="sc-banner-slot" style="height:12rem;overflow-y:auto;margin-bottom:12px;box-sizing:border-box;">
            // Celebration Banner
            {move || {
                level_celebration.get().map(|(msg, has_next)| {
                    view! {
                        <div
                            role="status"
                            style="background:#1b4332;color:#d8f3dc;border:1px solid #52b788;padding:0.8rem 1rem;margin-bottom:12px;text-align:center;font-weight:bold;font-size:0.95rem;"
                        >
                            <div>{msg}</div>
                            <div style="display:flex;gap:12px;justify-content:center;flex-wrap:wrap;margin-top:0.6rem;">
                                {has_next.then(|| view! {
                                    <button
                                        class="sc-btn"
                                        style=btn_style(true)
                                        on:click=move |_| {
                                            active_lvl_idx.update(|i| *i += 1);
                                            reset_drill();
                                        }
                                    >
                                        "Next level ▶"
                                    </button>
                                })}
                                <button
                                    class="sc-btn"
                                    style=btn_style(false)
                                    on:click=move |_| level_celebration.set(None)
                                >
                                    "Keep practising"
                                </button>
                            </div>
                        </div>
                    }
                })
            }}

            // Opponent Thought Banner
            {move || {
                opponent_msg.get().map(|msg| {
                    view! {
                        <div style=format!("background:#2a1f18;color:{MUTED};border-left:2px solid {ACCENT};padding:0.4rem 0.8rem;margin-bottom:12px;font-size:0.85rem;")>
                            {msg}
                        </div>
                    }
                })
            }}

            // Error branch: an opponent book move could not be applied
            {move || {
                apply_failed.get().then(|| view! {
                    <div
                        role="alert"
                        style="background:#491111;color:#ffccd5;border:1px solid #e63946;padding:12px 16px;margin-bottom:12px;font-size:0.9rem;display:flex;gap:12px;align-items:center;flex-wrap:wrap;"
                    >
                        <span>"⚠ The drill could not continue."</span>
                        <button
                            class="sc-btn"
                            style=btn_style(true)
                            on:click=move |_| back_sv.with_value(|cb| cb())
                        >
                            "Back to Learn"
                        </button>
                    </div>
                })
            }}

            // Feedback banners. Two persistent live regions (one polite `status`, one assertive
            // `alert`) that only swap their text, so a screen reader announces each message once
            // and never from inside another live region.
            <div role="status">
                {move || {
                    feedback_msg.get().filter(|(is_ok, _)| *is_ok).map(|(_, msg)| {
                        view! {
                            <div
                                class="sc-fade"
                                data-testid="good-feedback"
                                data-fading=move || if feedback_fading.get() { "true" } else { "false" }
                                style="background:#1b4332;color:#d8f3dc;border:1px solid #52b788;padding:12px 16px;margin-bottom:12px;font-size:0.9rem;line-height:1.4;"
                            >
                                {msg}
                            </div>
                        }
                    })
                }}
            </div>
            <div role="alert">
                {move || {
                    feedback_msg.get().filter(|(is_ok, _)| !*is_ok).map(|(_, msg)| {
                        view! {
                            <div style="background:#491111;color:#ffccd5;border:1px solid #e63946;padding:12px 16px;margin-bottom:12px;font-size:0.9rem;line-height:1.4;">
                                {msg}
                            </div>
                        }
                    })
                }}
            </div>

            // Non-blocking note when the progress could not be stored
            {move || {
                save_failed.get().then(|| view! {
                    <p
                        class="sc-save-failed"
                        style=format!("margin:0 0 0.8rem 0;color:{MUTED};font-size:0.8rem;")
                    >
                        "⚠ Could not save your progress (browser storage is off or full). You can keep practising, but it will be lost when you close this page."
                    </p>
                })
            }}

            </div>

            // 8x8 Board Grid (scrolls sideways on very narrow screens instead of shrinking squares)
            <div style="max-width:100%;overflow-x:auto;margin-bottom:16px;">
                <div style=format!("width:fit-content;margin:0 auto;border:3px solid {BORDER};border-radius:4px;overflow:hidden;box-shadow:0 4px 12px rgba(0,0,0,0.5);")>
                    <div style=GRID_STYLE>
                        {squares}
                    </div>
                </div>
            </div>

            // Action controls
            <div style="display:flex;gap:12px;justify-content:center;flex-wrap:wrap;align-items:center;">
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    disabled=move || {
                        game.with(|g| g.turn() != color || g.outcome() != Outcome::InProgress)
                            || line_complete.get()
                    }
                    on:click=move |_| on_hint_click()
                >
                    "💡 Hint"
                </button>
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    on:click=move |_| reset_drill()
                >
                    "↺ Restart Line"
                </button>

                {move || {
                    if line_complete.get() {
                        view! {
                            <LineTag
                                testid="line-done"
                                label=Signal::derive(move || {
                                    let node = current_node.get();
                                    format!("Finished {}", line_badge_text(&line_ids_through(color, node.as_ref().map(|n| n.id.as_str()))))
                                })
                                hash=Signal::derive(move || {
                                    let node = current_node.get();
                                    settled_hash(color, node.as_ref().map(|n| n.id.as_str())).unwrap_or_default()
                                })
                            />
                            <button
                                class="sc-btn"
                                style=btn_style(true)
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
            <CopyBoard ctx=move || {
                let node = current_node.get_untracked();
                crate::trainer::drill_export_ctx(color, node.as_ref().map(|n| n.id.as_str()))
            } />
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

    let order = StoredValue::new(display_order(color));
    let on_drill_sv = StoredValue::new_local(on_drill);

    // Board renderer for study mode
    let study_squares_view = move || {
        let l_idx = active_line_idx.get();
        let cur_step = step.get();
        let (pos, lm) = all_lines.with_value(|lines| {
            let line = &lines[l_idx];
            let mut g = GameState::new();
            let mut last_mv = None;
            for n in line.nodes.iter().take(cur_step) {
                g.apply_move(n.from, n.to);
                last_mv = Some((n.from, display_to(n)));
            }
            (g, last_mv)
        });

        order.with_value(|order| {
            order
                .iter()
                .map(|&(file, rank)| {
                    let sq = coords_to_sq(file, rank);
                    let light = is_light_square(file, rank);
                    let piece_opt = pos.piece_at(sq);
                    let is_lm = lm.map_or(false, |(from, to)| from == sq || to == sq);

                    let bg = if is_lm {
                        if light { LAST_MOVE_TO } else { LAST_MOVE_FROM }
                    } else if light {
                        LIGHT_SQ
                    } else {
                        DARK_SQ
                    };

                    let glyph = piece_opt.map_or("", |(c, r)| piece_glyph(c, r));

                    view! {
                        <div
                            style=format!(
                                "background:{bg};width:100%;height:100%;min-width:44px;min-height:44px;box-sizing:border-box;display:flex;align-items:center;justify-content:center;font-size:clamp(1.5rem, 5vw, 2.4rem);user-select:none;"
                            )
                        >
                            <span>{glyph}</span>
                        </div>
                    }
                })
                .collect_view()
        })
    };

    view! {
        <style>{TRAINER_CSS}</style>
        <div style=format!("max-width:{PAGE_MAX_WIDTH};margin:0 auto;padding:{SCREEN_PAD};box-sizing:border-box;font-family:{FONT};")>
            // Header bar
            <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;margin-bottom:16px;">
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    on:click=move |_| on_back()
                >
                    "← Back to Setup"
                </button>
                <div>
                    <h1 style=format!("margin:0;color:{ACCENT};font-size:1.1rem;letter-spacing:0.1em;text-transform:uppercase;font-family:{FONT};")>
                        {format!("Study: {}", rep.with_value(|r| r.name))}
                    </h1>
                    <LineTag
                        label=Signal::derive(move || all_lines.with_value(|lines| format!("Line {}", lines[active_line_idx.get()].id(color))))
                        hash=Signal::derive(move || all_lines.with_value(|lines| lines[active_line_idx.get()].hash(color)))
                    />
                </div>
            </div>

            // Line Selector
            <div style="margin-bottom:12px;">
                <label
                    for="study-line"
                    style=format!("display:block;color:{TEXT};font-size:0.85rem;margin-bottom:8px;font-weight:bold;")
                >
                    "Choose Repertoire Line / Variation:"
                </label>
                <select
                    id="study-line"
                    class="sc-select"
                    style=format!("background:#1a0e0a;color:{TEXT};border:1px solid {BORDER};padding:0.5rem;width:100%;min-height:44px;font-family:{FONT};font-size:0.9rem;")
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
                                    {format!("{} \u{b7} #{} \u{b7} {}", l.id(color), l.hash(color), l.title())}
                                </option>
                            }
                        }).collect_view()
                    })}
                </select>
            </div>

            // Step Explanation Card (fixed height: stepping through a line never moves the board)
            <div class="sc-step-slot" style="height:10rem;overflow-y:auto;margin-bottom:12px;box-sizing:border-box;">
            {move || {
                let l_idx = active_line_idx.get();
                let cur_step = step.get();

                all_lines.with_value(|lines| {
                    let line = &lines[l_idx];

                    if cur_step == 0 {
                        view! {
                            <div style=format!("border-top:1px solid {BORDER};padding:0.6rem 0 0 0;margin-bottom:12px;")>
                                <h2 style=format!("margin:0 0 0.3rem 0;color:{ACCENT};font-size:1.05rem;")>
                                    "Starting Position"
                                </h2>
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
                            <div style=format!("border-top:1px solid {BORDER};padding:0.6rem 0 0 0;margin-bottom:12px;")>
                                <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:8px;">
                                    <h2 style=format!("margin:0;color:{ACCENT};font-weight:bold;font-size:1.1rem;font-family:{FONT};")>
                                        {ply_label}
                                    </h2>
                                    <span style=format!("font-size:0.8rem;background:{BORDER};color:{TEXT};padding:0.2rem 0.5rem;")>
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

            </div>

            // 8x8 Board Grid (scrolls sideways on very narrow screens instead of shrinking squares)
            <div style="max-width:100%;overflow-x:auto;margin-bottom:16px;">
                <div style=format!("width:fit-content;margin:0 auto;border:3px solid {BORDER};border-radius:4px;overflow:hidden;box-shadow:0 4px 12px rgba(0,0,0,0.5);")>
                    <div style=GRID_STYLE>
                        {study_squares_view}
                    </div>
                </div>
            </div>

            // Navigation Controls
            <div style="display:flex;gap:12px;justify-content:center;flex-wrap:wrap;align-items:center;">
                <button
                    class="sc-btn"
                    style=btn_style(false)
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
                    style=btn_style(false)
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
                    style=btn_style(true)
                    on:click=move |_| {
                        // Carry the studied line's level (never a locked one) into the drill.
                        let p = load_progress();
                        let lvl = all_lines.with_value(|lines| {
                            drill_level_for_line(color, &lines[active_line_idx.get_untracked()], &p)
                        });
                        on_drill_sv.with_value(|cb| cb(lvl));
                    }
                >
                    "▶ Start Drill"
                </button>
            </div>
            <CopyBoard ctx=move || {
                all_lines.with_value(|lines| {
                    crate::trainer::study_export_ctx(color, &lines[active_line_idx.get_untracked()], step.get_untracked())
                })
            } />
        </div>
    }
}

#[cfg(test)]
mod feedback_hold_tests {
    use super::*;

    #[test]
    fn opponent_reply_waits_for_the_feedback_banner() {
        assert!(opponent_delay_ms(true) >= FEEDBACK_HOLD_MS);
        assert_eq!(opponent_delay_ms(false), OPPONENT_DELAY_MS);
    }

    #[test]
    fn opponent_never_waits_for_the_long_good_feedback_hold() {
        assert!(opponent_delay_ms(true) < 2000);
        assert!(opponent_delay_ms(true) < GOOD_FEEDBACK_HOLD_MS);
    }

    #[test]
    fn good_feedback_timing() {
        assert_eq!(GOOD_FEEDBACK_HOLD_MS, 7500);
        assert_eq!(FEEDBACK_FADE_MS, 600);
        assert_eq!(good_feedback_phase(0), GoodPhase::Visible);
        assert_eq!(good_feedback_phase(7499), GoodPhase::Visible);
        assert_eq!(good_feedback_phase(7500), GoodPhase::Fading);
        assert_eq!(good_feedback_phase(8099), GoodPhase::Fading);
        assert_eq!(good_feedback_phase(8100), GoodPhase::Gone);
    }
}
