//! # app.rs — Root Component & Phase Manager
//!
//! The `App` component acts as a state machine with two phases:
//!
//! ```text
//! Setup ──[Start Opening]──► Game
//!   ▲                                      │
//!   └────────────[← Setup button]──────────┘
//! ```
//!
//! It owns the phase signal and the "chosen game parameters" signals
//! (player color, selected opening). It renders either `SetupScreen`
//! or `ChessBoard` depending on the current phase.
//!
//! ## Re-roll on New Game
//! When "New Game" is clicked inside ChessBoard, app.rs picks a different
//! random variation from the stored entry pool, updates the opening signal,
//! and increments a `game_gen` counter. Because the Game view branch reads
//! `game_gen.get()`, Leptos re-runs the closure and fully re-mounts
//! ChessBoard with the new opening.

use leptos::prelude::*;
use shakmaty::Color;

use crate::board::ChessBoard;
use crate::families::GroupKey;
use crate::openings::{Opening, OpeningEntry, parse_opening};
use crate::setup::{random_index, SetupScreen};
use crate::trainer_view::{TrainerDrillScreen, TrainerStudyScreen};
use crate::tutorial_view::{
    tutorial_seen, Screen, TourEvent, TutorialCtl, TutorialOverlay, STEPS,
};

/// The phases the app can be in.
#[derive(Clone, Debug, PartialEq)]
enum AppPhase {
    Setup,
    Game,
    TrainerDrill { color: Color, level_idx: usize },
    TrainerStudy { color: Color, line_idx: usize },
}

/// Root application component.
///
/// Creates and owns the top-level signals, renders phase-appropriate UI.
#[component]
pub fn App() -> impl IntoView {

    // ── Top-level signals ──────────────────────────────────────────────────
    let phase        = RwSignal::new(AppPhase::Setup);
    let player_color = RwSignal::new(Color::White);
    // `Option<Opening>` — None means free play, Some means opening mode.
    let chosen_op    = RwSignal::new(Option::<Opening>::None);
    // Opponent rating for Explorer API move selection.
    let rating       = RwSignal::new(1600u16);
    // Matching entries from the selected pack — used for New Game re-roll.
    let game_entries = RwSignal::new(Vec::<OpeningEntry>::new());
    // Opening pack being played — selects the theory shown in the game screen.
    let game_group   = RwSignal::new(Option::<GroupKey>::None);
    // Index of the current entry within game_entries — used to avoid repeats.
    let game_entry_idx = RwSignal::new(0usize);
    // Generation counter — incremented on New Game to force ChessBoard re-mount.
    let game_gen     = RwSignal::new(0u32);

    // ── Guided tutorial (see tutorial_view.rs) ─────────────────────────────
    // Shared with SetupScreen (How it works button, request guard) and the sandbox drill.
    let tour = TutorialCtl::new();
    provide_context(tour);

    // First visit: start the tour (a stored "seen" value, or unavailable storage, skips it).
    Effect::new(move |_| {
        if !tutorial_seen() {
            tour.start();
        }
    });

    // Follow the tour between screens: a drill step opens the sandbox drill, a landing-page
    // step leaves it. Re-entering the drill from a drill step never happens (see back_target).
    Effect::new(move |_| {
        if !tour.active.get() {
            return;
        }
        match STEPS[tour.step.get().min(STEPS.len() - 1)].screen {
            Screen::Drill => {
                if !matches!(phase.get_untracked(), AppPhase::TrainerDrill { .. }) {
                    tour.sandbox_drill.set(true);
                    phase.set(AppPhase::TrainerDrill { color: Color::White, level_idx: 0 });
                }
            }
            Screen::Setup => {
                if tour.sandbox_drill.get_untracked() {
                    tour.sandbox_drill.set(false);
                    phase.set(AppPhase::Setup);
                }
            }
        }
    });

    // Skipping or finishing while the sandbox drill is open returns to the landing page.
    Effect::new(move |_| {
        if !tour.active.get() && tour.sandbox_drill.get_untracked() {
            tour.sandbox_drill.set(false);
            phase.set(AppPhase::Setup);
        }
    });

    // ── Phase-switching callbacks ──────────────────────────────────────────

    // Called by SetupScreen when user clicks "Start Opening".
    let on_start = move |color: Color, opening: Opening, r: u16, entries: Vec<OpeningEntry>, idx: usize, group: GroupKey| {
        // The tour only walks through the White drill; everything else waits until it is closed.
        if tour.is_active() {
            return;
        }
        player_color.set(color);
        chosen_op.set(Some(opening));
        rating.set(r);
        game_group.set(Some(group));
        game_entries.set(entries);
        game_entry_idx.set(idx);
        game_gen.set(0);
        phase.set(AppPhase::Game);
    };

    // Called by ChessBoard or Trainer when user clicks "← Setup" / "← Back".
    let on_back = move || {
        // The tour decides when to leave its sandbox drill (Back / Skip in the tour card).
        if tour.is_active() {
            return;
        }
        phase.set(AppPhase::Setup);
    };

    // Called when user clicks "Continue Drill" on a repertoire card.
    let on_start_drill = move |color: Color, level_idx: usize| {
        if tour.is_active() {
            // During the tour this press only moves the tour on (the tour opens its own sandbox
            // drill). On the last step it also ends the tour and starts the real drill below.
            tour.notify(TourEvent::DrillOpened);
            if tour.is_active() {
                return;
            }
        }
        phase.set(AppPhase::TrainerDrill { color, level_idx });
    };

    // Called when user clicks "Study Lines" on a repertoire card.
    let on_start_study = move |color: Color, line_idx: usize| {
        if tour.is_active() {
            return;
        }
        phase.set(AppPhase::TrainerStudy { color, line_idx });
    };

    // Called by ChessBoard when user clicks "New Game" — picks a different
    // random variation from the same pack and re-mounts the board.
    let on_new_game = move || {
        let entries = game_entries.get_untracked();
        // Only one variation in the pack: restart the same line (re-mount) rather
        // than doing nothing, so "Try another variation" never looks dead.
        if entries.len() <= 1 {
            game_gen.update(|g| *g += 1);
            return;
        }
        let old_idx = game_entry_idx.get_untracked();
        let mut idx = random_index(entries.len());
        while idx == old_idx {
            idx = random_index(entries.len());
        }
        if let Some(opening) = parse_opening(&entries[idx]) {
            game_entry_idx.set(idx);
            chosen_op.set(Some(opening));
            game_gen.update(|g| *g += 1);
        }
    };

    // ── Conditional rendering ──────────────────────────────────────────────
    view! {
        <TutorialOverlay ctl=tour />
        {move || {
            match phase.get() {
                AppPhase::Setup => view! {
                    <SetupScreen
                        on_start=on_start
                        on_start_drill=on_start_drill
                        on_start_study=on_start_study
                    />
                }.into_any(),

                AppPhase::Game => {
                    // Reading game_gen subscribes this closure so it re-runs
                    // (and fully re-mounts ChessBoard) on each New Game click.
                    let _gen = game_gen.get();
                    view! {
                        <ChessBoard
                            player_color=player_color.get()
                            opening=chosen_op.get()
                            rating=rating.get()
                            group=game_group.get_untracked()
                            on_back=on_back
                            on_new_game=on_new_game
                        />
                    }.into_any()
                },

                AppPhase::TrainerDrill { color, level_idx } => {
                    let sandbox = tour.sandbox_drill.get_untracked();
                    view! {
                        <TrainerDrillScreen
                            color=color
                            level_idx=level_idx
                            on_back=on_back
                            sandbox=sandbox
                        />
                    }.into_any()
                },

                AppPhase::TrainerStudy { color, line_idx } => {
                    view! {
                        <TrainerStudyScreen
                            color=color
                            line_idx=line_idx
                            on_back=on_back
                            on_drill=move |lvl| on_start_drill(color, lvl)
                        />
                    }.into_any()
                },
            }
        }}
    }
}
