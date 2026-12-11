//! # simple-chess — library root
//!
//! Declares all modules. The compiler looks for each module in
//! `src/<module_name>.rs`.
//!
//! Making them `pub` lets `main.rs` reference them as
//! `simple_chess::app::App`, etc.

/// Chess rules engine — pure logic, no UI. Wraps shakmaty.
pub mod game;

/// The ONE lines table (`assets/lines/lines.tsv`): identity, hiding and eval of every line.
pub mod lines;

/// Opening library — loads the lichess TSV dataset and parses PGN.
pub mod openings;

/// Lichess Explorer API client — weighted-random opponent moves.
pub mod explorer;

/// Opening-family taxonomy.
pub mod families;

/// Setup screen — color picker and opening selector.
pub mod setup;

/// Game board — the interactive 8×8 grid component.
pub mod board;

/// Root component — phase management (Setup ↔ Game).
pub mod app;

/// Opening theory content and move annotations.
pub mod theory;

/// "General ideas" checklist (plan, king, bishops, knights, structure, watch-outs) for every free-play line.
pub mod ideas;

/// Opening theory in the game screen — Why card, Opening ideas, post-book advice.
pub mod theory_view;

/// The one spacing scale (4/8/12/16/24/32 px) and content widths shared by every screen.
pub mod layout;

/// Repertoire trainer data and opening trees.
pub mod repertoire;

/// Repertoire trainer engine: levels, streak-based mastery, opponent-branch chooser.
pub mod trainer;

/// Browser glue for Download / Restore progress (DOM-only, wasm-gated).
pub mod progress_io;

/// Repertoire trainer UI views: Learn cards, drill screen, study mode.
pub mod trainer_view;

/// Guided landing-page tour: a plain Back / Next click-through with a soft outline.
pub mod tutorial_view;

/// "Random pool" practice mode: pure logic (sample, 3-in-a-row removal, statistics).
pub mod pool;

/// "Random pool" practice mode: setup, quiz board and finish screen.
pub mod pool_view;

/// "Copy board": the plain-text + JSON export of a position (pure, native-tested).
pub mod export;

/// "Copy board" button shared by the game, drill, study and pool screens.
pub mod copy_view;

/// The expanded Learn lines merged into the repertoire trees.
pub mod repertoire_extra;
/// Texts for the expanded White lines.
pub mod repertoire_extra_data;
/// Texts for the expanded Black lines.
pub mod repertoire_extra_data_black;
