//! # trainer.rs — Repertoire Trainer Engine & Streak-Based Mastery
//!
//! Pure business logic for repertoire training:
//! - Level chunking and gating
//! - Streak-based mastery tracking (3 consecutive correct answers, no hint and no miss on that
//!   move = mastered; there is no time-based scheduling)
//! - Progress calculations (per-node, per-level, overall)
//! - Opponent-branch chooser (`choose_opponent_branch`): among the branches that still hold
//!   unmastered nodes of an unlocked level (the active level first), weighted toward the lowest
//!   streaks; a re-locked level's branches are never chosen over a drillable one
//! - Castling input helpers (shakmaty reports castling as king -> rook square)
//! - Persistence wrapper around `'simple-chess.progress.v1'` in localStorage
//!
//! No UI imports. Unit-tested natively.

use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};
use shakmaty::{Color, File, Role, Square};

use crate::game::GameState;
use crate::repertoire::{
    line_id_for, modern_defense_repertoire, queens_gambit_repertoire, repertoire_for_color, Repertoire, RepertoireNode,
};

/// Visible note on the Learn home and in the docs: the repertoire has one reply per position.
pub const ONE_REPLY_NOTE: &str = "One reply per position. If your opponent leaves the book (e.g. Grunfeld, Benko), the drill ends and shows what to do next in free practice.";

/// Points the user at the Setup section ("Free practice") where a pack can be played past the book.
pub const FREE_PRACTICE_POINTER: &str = "Pick this opening in Free practice to play past the book.";

/// Shown near the progress bars: a hint (or a miss) on a mastered move sets its streak back to 0.
pub const HINT_RESETS_NOTE: &str =
    "A hint resets that move: its streak goes back to 0, so the percent and level unlocks can drop.";

/// Drill message when the opponent's move `san` has no reply in the repertoire.
pub fn off_book_message(opponent: &str, san: &str) -> String {
    format!(
        "Off the book: {opponent} played {san}, and this repertoire has no reply to it. \
         The drill ends here. Next: go back to Setup. {FREE_PRACTICE_POINTER}"
    )
}

/// Drill message when the repertoire has no opponent move after the player's last move.
pub fn off_book_after_player_move() -> String {
    format!(
        "End of the book: the repertoire stops here, so whatever the opponent plays next is off \
         the book. The drill ends here. Next: go back to Setup. {FREE_PRACTICE_POINTER}"
    )
}

/// Drill message when it is the player's turn but the repertoire offers no move to play
/// (the next move is in a locked or later level). The line is completed instead of a dead board.
pub fn no_player_move_message() -> String {
    format!(
        "No repertoire move is available here right now, so this line ends. \
         Next: restart the line or go back to Setup. {FREE_PRACTICE_POINTER}"
    )
}

/// Number of consecutive correct answers without hints required to master a move.
pub const MASTERY_STREAK: u32 = 3;

/// Percentage of mastered nodes required to unlock the next level (90%).
pub const LEVEL_UNLOCK_PERCENT: u32 = 90;

/// LocalStorage key for progress persistence.
pub const PROGRESS_STORAGE_KEY: &str = "simple-chess.progress.v1";

/// Mastery and attempt statistics for a single player-move node.
///
/// `#[serde(default)]`: a field added later in v1 must not make older saves fail to parse
/// (a parse failure would silently reset all progress).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct NodeStats {
    /// Consecutive correct moves without hints.
    pub streak: u32,
    /// Every try at this node: each clean or assisted correct move, wrong move and hint.
    pub total_attempts: u32,
    /// Correct moves at this node, clean or assisted (so `correct_attempts <= total_attempts`).
    pub correct_attempts: u32,
    /// Number of times a hint was requested.
    pub hint_count: u32,
    /// Whether the last attempt was a mistake or used a hint.
    pub last_missed: bool,
}

/// The player's overall training progress across all repertoires.
///
/// Older saves may still contain `active_level_white` / `active_level_black`; unknown keys are
/// ignored on load (the active level is always derived from the mastery data).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Progress {
    /// Stats keyed by `RepertoireNode::id`.
    pub nodes: HashMap<String, NodeStats>,
    /// When this was last saved on this device (JS `Date.now()` milliseconds; 0 = never).
    /// Old saves lack it and load as 0.
    pub saved_at: f64,
}

impl Progress {
    /// Returns the current streak for a given node.
    pub fn streak(&self, node_id: &str) -> u32 {
        self.nodes.get(node_id).map_or(0, |s| s.streak)
    }

    /// Returns true if the node has reached mastery threshold.
    pub fn is_mastered(&self, node_id: &str) -> bool {
        self.streak(node_id) >= MASTERY_STREAK
    }

    /// Records a correct move played without a hint. Increments streak.
    pub fn record_success(&mut self, node_id: &str) {
        let stats = self.nodes.entry(node_id.to_string()).or_default();
        stats.streak += 1;
        stats.total_attempts += 1;
        stats.correct_attempts += 1;
        stats.last_missed = false;
    }

    /// Records a wrong move attempt. Resets streak to 0.
    pub fn record_failure(&mut self, node_id: &str) {
        let stats = self.nodes.entry(node_id.to_string()).or_default();
        stats.streak = 0;
        stats.total_attempts += 1;
        stats.last_missed = true;
    }

    /// Records that a hint was used. Resets streak to 0.
    pub fn record_hint(&mut self, node_id: &str) {
        let stats = self.nodes.entry(node_id.to_string()).or_default();
        stats.streak = 0;
        stats.total_attempts += 1;
        stats.hint_count += 1;
        stats.last_missed = true;
    }

    /// Records a correct move that was played AFTER a miss or a hint on the same attempt.
    /// It never earns mastery credit: the streak stays at 0 and the node stays flagged as missed.
    /// It still counts as one try and one correct move in the accuracy counters.
    pub fn record_assisted_correct(&mut self, node_id: &str) {
        let stats = self.nodes.entry(node_id.to_string()).or_default();
        stats.streak = 0;
        stats.total_attempts += 1;
        stats.correct_attempts += 1;
        stats.last_missed = true;
    }

    /// Records a correct move on a node whose level is currently locked. A locked level neither
    /// credits nor penalises: only the accuracy counters move, the streak and the missed flag
    /// stay exactly as they were.
    pub fn record_uncredited_correct(&mut self, node_id: &str) {
        let stats = self.nodes.entry(node_id.to_string()).or_default();
        stats.total_attempts += 1;
        stats.correct_attempts += 1;
    }

    /// Test-only: serializes to a JSON string. The app stores `Progress` through gloo-storage
    /// (`save_progress`), so these two helpers exist only to pin the on-disk format in tests.
    #[cfg(test)]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Test-only: deserializes from a JSON string, returning default on corrupt data.
    #[cfg(test)]
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }
}

/// Tracks one attempt at one player-move node, so a hinted or missed move can never earn credit.
///
/// Any hint or wrong move marks the attempt as assisted; the correct move that finally follows
/// is then recorded with `record_assisted_correct` (no streak credit). The tracker resets after
/// the correct move, so the next node starts clean.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attempt {
    assisted: bool,
}

impl Attempt {
    /// True once a hint was shown or a wrong move was tried on this node.
    pub fn is_assisted(&self) -> bool {
        self.assisted
    }

    /// The user asked for a hint (button) on this node.
    pub fn hint(&mut self, progress: &mut Progress, node_id: &str) {
        self.hint_gated(progress, node_id, true);
    }

    /// Like `hint`, but when the node's level is locked (`creditable == false`) the stored
    /// progress is left untouched. Only the first assist (hint or miss) of an attempt is
    /// recorded: pressing Hint again, or after a miss that already showed the hint, changes
    /// nothing, so the accuracy counters are not inflated.
    pub fn hint_gated(&mut self, progress: &mut Progress, node_id: &str, creditable: bool) {
        let first_assist = !self.is_assisted();
        self.assisted = true;
        if creditable && first_assist {
            progress.record_hint(node_id);
        }
    }

    /// The user played a wrong move on this node (the hint is then shown automatically).
    pub fn wrong(&mut self, progress: &mut Progress, node_id: &str) {
        self.wrong_gated(progress, node_id, true);
    }

    /// Like `wrong`, but a locked level (`creditable == false`) is not penalised. Only the first
    /// assist (hint or miss) of an attempt is recorded: a miss after a hint, or a repeated miss,
    /// changes nothing, so one attempt adds one try.
    pub fn wrong_gated(&mut self, progress: &mut Progress, node_id: &str, creditable: bool) {
        let first_assist = !self.is_assisted();
        self.assisted = true;
        if creditable && first_assist {
            progress.record_failure(node_id);
        }
    }

    /// The user played the repertoire move. Credits the streak only for an unassisted attempt.
    pub fn correct(&mut self, progress: &mut Progress, node_id: &str) {
        self.correct_gated(progress, node_id, true);
    }

    /// Like `correct`, but a locked level (`creditable == false`) neither credits nor penalises:
    /// the streak and the missed flag of the node stay as they were.
    pub fn correct_gated(&mut self, progress: &mut Progress, node_id: &str, creditable: bool) {
        if !creditable {
            progress.record_uncredited_correct(node_id);
        } else if self.assisted {
            progress.record_assisted_correct(node_id);
        } else {
            progress.record_success(node_id);
        }
        *self = Attempt::default();
    }
}

// ── Levels & Curriculum ─────────────────────────────────────────────────────

/// A pedagogical chunk of opening lines to learn together.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    /// 0-based index of this level.
    pub index: usize,
    /// Level title (e.g. "Level 1: QGD Main Line Core").
    pub title: &'static str,
    /// Brief description of what is covered.
    pub description: &'static str,
    /// Player-move node IDs that must be mastered in this level.
    pub node_ids: Vec<String>,
}

impl Level {
    /// Number of player moves in this level.
    pub fn total_nodes(&self) -> usize {
        self.node_ids.len()
    }

    /// Number of mastered player moves in this level.
    pub fn mastered_count(&self, progress: &Progress) -> usize {
        self.node_ids.iter().filter(|id| progress.is_mastered(id)).count()
    }

    /// Percentage (0..=100) of mastered nodes in this level.
    pub fn percentage(&self, progress: &Progress) -> u32 {
        let total = self.total_nodes();
        if total == 0 {
            return 100;
        }
        let mastered = self.mastered_count(progress);
        ((mastered * 100) / total) as u32
    }

    /// Returns true if >= 90% of nodes in this level are mastered.
    pub fn is_complete(&self, progress: &Progress) -> bool {
        self.percentage(progress) >= LEVEL_UNLOCK_PERCENT
    }

    /// Moves still missing to reach 100% (0 when every move is mastered).
    pub fn left_to_full(&self, progress: &Progress) -> usize {
        self.total_nodes() - self.mastered_count(progress)
    }

    /// True when every move of the level is mastered (a level with no moves counts as full).
    pub fn is_full(&self, progress: &Progress) -> bool {
        self.left_to_full(progress) == 0
    }
}

/// How a drill was started from the Learn card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrillMode {
    /// "Continue Drill" and the Study links: the drill follows the active level (today's behaviour).
    Continue,
    /// "Drill this level": the opponent-branch chooser prefers branches holding moves of THAT
    /// level (also as review when the level is fully mastered).
    Level,
    /// "Finish this level": like `Level`, and a banner announces when the level reaches 100%.
    Finish,
}

impl DrillMode {
    /// True when the drill is restricted to one chosen level.
    pub fn is_focused(self) -> bool {
        self != DrillMode::Continue
    }
}

/// "N of M moves mastered" for a level.
pub fn level_counts_text(level: &Level, progress: &Progress) -> String {
    format!("{} of {} moves mastered", level.mastered_count(progress), level.total_nodes())
}

/// "K left to 100%" for a level ("100% mastered" when nothing is left).
pub fn level_left_text(level: &Level, progress: &Progress) -> String {
    match level.left_to_full(progress) {
        0 => "100% mastered".to_string(),
        k => format!("{k} left to 100%"),
    }
}

/// Tooltip of a locked level's buttons.
pub const LOCKED_LEVEL_NOTE: &str =
    "Locked until the earlier levels are 90% mastered. For a free quiz of every line, use Random pool.";

/// True when the move `node_id` of level `level_idx` just took that level to 100%: the move
/// belongs to the level, and the level was not full before it and is full after it.
pub fn level_just_full(
    levels: &[Level],
    level_idx: usize,
    node_id: &str,
    before: &Progress,
    after: &Progress,
) -> bool {
    level_of_node(levels, node_id) == Some(level_idx)
        && levels[level_idx].is_full(after)
        && !levels[level_idx].is_full(before)
}

/// Returns the levels defined for Queen's Gambit (White).
pub fn queens_gambit_levels() -> Vec<Level> {
    let rep = queens_gambit_repertoire();
    let all_ids = rep.player_node_ids();

    // 1. QGD Core (1.d4, 2.c4, 3.Nc3, 4.cxd5, 5.Bg5)
    // Side lines of the QGD (3...c5, 3...c6, 3...Be7) belong to Level 5, not to the core.
    let side_qgd = |id: &str| {
        id.starts_with("w:d4_d5_c4_e6_Nc3_c5")
            || id.starts_with("w:d4_d5_c4_e6_Nc3_c6")
            || id.starts_with("w:d4_d5_c4_e6_Nc3_Be7")
    };
    let lvl1_ids = all_ids
        .iter()
        .filter(|id| {
            id == &"w:d4"
                || id == &"w:d4_d5_c4"
                || (id.starts_with("w:d4_d5_c4_e6")
                    && !side_qgd(id)
                    && !id.contains("_Be7_e3"))
        })
        .cloned()
        .collect();

    // 2. QGD Deep (6.e3, 7.Bd3, 8.Qc2, 9.Nge2, 10.O-O)
    let lvl2_ids = all_ids
        .iter()
        .filter(|id| {
            id.starts_with("w:d4_d5_c4_e6")
                && !side_qgd(id)
                && (id.contains("_Be7_e3")
                    || id.contains("_c6_Bd3")
                    || id.contains("_O-O_Qc2")
                    || id.contains("_Nbd7_Nge2")
                    || id.contains("_Re8_O-O"))
        })
        .cloned()
        .collect();

    // 3. QGA (Queen's Gambit Accepted vs 2...dxc4)
    let lvl3_ids = all_ids
        .iter()
        .filter(|id| id.starts_with("w:d4_d5_c4_dxc4"))
        .cloned()
        .collect();

    // 4. Slav Defense (vs 2...c6)
    let lvl4_ids = all_ids
        .iter()
        .filter(|id| id.starts_with("w:d4_d5_c4_c6"))
        .cloned()
        .collect();

    // 5. Countergambits & Early Deviations on move 2 (Albin, Symmetrical, Baltic, Chigorin)
    let lvl5_ids = all_ids
        .iter()
        .filter(|id| {
            id.starts_with("w:d4_d5_c4_e5")
                || id.starts_with("w:d4_d5_c4_c5")
                || id.starts_with("w:d4_d5_c4_Bf5")
                || id.starts_with("w:d4_d5_c4_Nc6")
                || id.starts_with("w:d4_d5_c4_Nf6")
                || side_qgd(id)
        })
        .cloned()
        .collect();

    // 6. Move 1 Deviations (Indian, Dutch, Benoni, Modern, 1...e6)
    let lvl6_ids = all_ids
        .iter()
        .filter(|id| id.starts_with("w:d4_") && !id.starts_with("w:d4_d5"))
        .cloned()
        .collect();

    first_level_wins(vec![
        Level {
            index: 0,
            title: "Level 1: QGD Core Fundamentals",
            description: "Learn the core Queen's Gambit opening structure: 1.d4, 2.c4, Nc3, cxd5, and Bg5 against 1...d5.",
            node_ids: lvl1_ids,
        },
        Level {
            index: 1,
            title: "Level 2: QGD Main Line Depth",
            description: "Deepen your QGD understanding: e3, Bd3, Qc2, Nge2, and castling in the Exchange QGD structure.",
            node_ids: lvl2_ids,
        },
        Level {
            index: 2,
            title: "Level 3: Queen's Gambit Accepted",
            description: "How to smoothly regain the c4 pawn and control the centre when Black accepts the gambit.",
            node_ids: lvl3_ids,
        },
        Level {
            index: 3,
            title: "Level 4: Slav Defense",
            description: "A solid plan against 2...c6: Nf3, Nc3, a4 preventing ...b5, e3 and Bxc4. Also the Semi-Slav 4...e6 with e3 and Bd3, which can lead to the heavily analysed Meran (...dxc4 Bxc4 b5).",
            node_ids: lvl4_ids,
        },
        Level {
            index: 4,
            title: "Level 5: Countergambits & Side Lines",
            description: "Direct answers to the Albin Countergambit (2...e5), Symmetrical (2...c5), Baltic (2...Bf5), Chigorin (2...Nc6) and 2...Nf6, plus the QGD side lines 3...c5, 3...c6 and 3...Be7.",
            node_ids: lvl5_ids,
        },
        Level {
            index: 5,
            title: "Level 6: Move 1 Deviations",
            description: "Queen's Pawn setups against every first reply except 1...d5: 1...Nf6 (Indian, Budapest, Grunfeld, Benko, King's Indian), 1...f5 and 1...e6 (Dutch), 1...c5 (Benoni), 1...g6, 1...e5 (Englund), 1...d6, 1...c6 and 1...b6.",
            node_ids: lvl6_ids,
        },
    ])
}

/// Returns the levels defined for Modern Defense (Black).
pub fn modern_defense_levels() -> Vec<Level> {
    let rep = modern_defense_repertoire();
    let all_ids = rep.player_node_ids();

    // 1. Core vs 1.e4 (1...g6, 2...Bg7, 3...d6, 4...Nf6, 5...O-O against 1.e4)
    let lvl1_ids = all_ids
        .iter()
        .filter(|id| {
            id.starts_with("w:e4_g6")
                && (id == &"w:e4_g6"
                    || id == &"w:e4_g6_d4_Bg7"
                    || id == &"w:e4_g6_d4_Bg7_Nc3_d6"
                    || id == &"w:e4_g6_d4_Bg7_Nc3_d6_f4_Nf6"
                    || id == &"w:e4_g6_d4_Bg7_Nc3_d6_f4_Nf6_Nf3_O-O")
        })
        .cloned()
        .collect();

    // 2. Austrian & Classical vs 1.e4 (6...Na6 vs Austrian; 4...Nf6, 5...O-O, 6...c6 vs Classical)
    let lvl2_ids = all_ids
        .iter()
        .filter(|id| {
            id.starts_with("w:e4_g6_d4_Bg7_Nc3_d6_f4_Nf6_Nf3_O-O_Bd3_Na6")
                || id.starts_with("w:e4_g6_d4_Bg7_Nc3_d6_Nf3")
        })
        .cloned()
        .collect();

    // 3. 150 Attack & Alternatives vs 1.e4 (4.Be3 a6, 4.Bc4, 4.g3)
    let lvl3_ids = all_ids
        .iter()
        .filter(|id| id.starts_with("w:e4_g6_d4_Bg7_Nc3_d6_"))
        .cloned()
        .collect();

    // 4. Everything else vs 1.e4: 3.Nf3, 3.c4, 3.c3, 3.f4, 3.e5, 3.d5, 3.h4, 3.Bc4 and the 2nd-move
    //    deviations (2.c4, 2.Nf3, 2.Bc4, 2.Nc3, 2.f4, 2.h4, 2.c3, 2.d3). Levels 1-3 claim their nodes first.
    let lvl4_ids = all_ids
        .iter()
        .filter(|id| id.starts_with("w:e4_g6"))
        .cloned()
        .collect();

    // 5. Modern vs 1.d4
    let lvl5_ids = all_ids
        .iter()
        .filter(|id| id.starts_with("w:d4_g6"))
        .cloned()
        .collect();

    // 6. Modern vs 1.c4 and 1.Nf3
    let lvl6_ids = all_ids
        .iter()
        .filter(|id| !id.starts_with("w:e4") && !id.starts_with("w:d4"))
        .cloned()
        .collect();

    first_level_wins(vec![
        Level {
            index: 0,
            title: "Level 1: Modern vs 1.e4 Core",
            description: "Master the fundamental ...g6, ...Bg7, and ...d6 setup and kingside castling against White's center.",
            node_ids: lvl1_ids,
        },
        Level {
            index: 1,
            title: "Level 2: Austrian & Classical Attacks",
            description: "Handle White's sharp 4.f4 Austrian Attack with ...Na6, and the Classical 4.Nf3 with the Pirc setup ...Nf6, ...O-O and ...c6.",
            node_ids: lvl2_ids,
        },
        Level {
            index: 2,
            title: "Level 3: 150 Attack & Aggressive Setups",
            description: "Counter White's 4.Be3 150 Attack with ...a6 and ...b5 queenside storm; handle 4.Bc4, 4.g3, 4.f3 (Samisch), 4.Bg5, 4.Bf4, 4.h4 and 4.e5.",
            node_ids: lvl3_ids,
        },
        Level {
            index: 3,
            title: "Level 4: Positional White Lines",
            description: "Counterplay against 3.c4, solid c3 systems, 3.e5, 3.d5, 3.h4 and 2nd move deviations (2.Nc3, 2.f4, 2.h4, 2.c3, 2.d3): develop, castle, then strike with ...e5.",
            node_ids: lvl4_ids,
        },
        Level {
            index: 4,
            title: "Level 5: Modern Defense vs 1.d4",
            description: "Defend against 1.d4 with ...g6, ...Bg7, ...Nf6 and ...O-O before the central ...e5 counter-strike; handle London System setups.",
            node_ids: lvl5_ids,
        },
        Level {
            index: 5,
            title: "Level 6: Flank Openings",
            description: "Universal Modern Defense setups against the English (1.c4), Réti (1.Nf3), 1.b3, Bird (1.f4) and 1.g3.",
            node_ids: lvl6_ids,
        },
    ])
}

/// Makes the levels pairwise disjoint: a node that matches several level filters belongs only to
/// the earliest level, so level percentages and unlock gating never count a node twice.
fn first_level_wins(mut levels: Vec<Level>) -> Vec<Level> {
    let mut seen: HashSet<String> = HashSet::new();
    for lvl in &mut levels {
        lvl.node_ids.retain(|id| seen.insert(id.clone()));
    }
    levels
}

/// Returns the levels for the given colour.
pub fn levels_for_color(color: Color) -> Vec<Level> {
    match color {
        Color::White => queens_gambit_levels(),
        Color::Black => modern_defense_levels(),
    }
}

/// Checks whether level `level_idx` is unlocked under the current progress.
///
/// Level unlocking is transitive: level `n` is unlocked only if EVERY previous level
/// (0..n) is currently complete (>=90% mastered). If an earlier level drops below 90%
/// (e.g. after a hint or miss on a trunk move), all subsequent levels re-lock.
pub fn is_level_unlocked(color: Color, level_idx: usize, progress: &Progress) -> bool {
    is_level_unlocked_in(&levels_for_color(color), level_idx, progress)
}

/// `is_level_unlocked` on an already built level list (the drill caches its levels).
pub fn is_level_unlocked_in(levels: &[Level], level_idx: usize, progress: &Progress) -> bool {
    if level_idx == 0 {
        return true;
    }
    if level_idx >= levels.len() {
        return false;
    }
    (0..level_idx).all(|idx| levels[idx].is_complete(progress))
}

/// Checks whether a node is creditable under the current progress.
/// A node can only earn streak credit if its owning level is currently unlocked.
pub fn is_node_creditable(color: Color, node_id: &str, progress: &Progress) -> bool {
    is_node_creditable_in(&levels_for_color(color), node_id, progress)
}

/// `is_node_creditable` on an already built level list.
pub fn is_node_creditable_in(levels: &[Level], node_id: &str, progress: &Progress) -> bool {
    level_of_node(levels, node_id).map_or(false, |lvl_idx| is_level_unlocked_in(levels, lvl_idx, progress))
}

/// True when the move of level `level_idx` that was just played completed that level: the level
/// is unlocked, complete after the move, and was not complete before it. Only a move that belongs
/// to the level can fire it, so re-mastering an earlier level's move never celebrates a later
/// level that was already complete.
pub fn level_just_completed(
    levels: &[Level],
    level_idx: usize,
    node_id: &str,
    before: &Progress,
    after: &Progress,
) -> bool {
    level_of_node(levels, node_id) == Some(level_idx)
        && is_level_unlocked_in(levels, level_idx, after)
        && levels[level_idx].is_complete(after)
        && !levels[level_idx].is_complete(before)
}

/// Computes the overall mastery percentage (0..=100) across all nodes for a colour.
pub fn overall_percentage(color: Color, progress: &Progress) -> u32 {
    let rep = match color {
        Color::White => queens_gambit_repertoire(),
        Color::Black => modern_defense_repertoire(),
    };
    let all_ids = rep.player_node_ids();
    if all_ids.is_empty() {
        return 0;
    }
    let mastered = all_ids.iter().filter(|id| progress.is_mastered(id)).count();
    ((mastered * 100) / all_ids.len()) as u32
}

/// Returns the highest unlocked level index that is not yet completed, or the last level.
pub fn current_active_level(color: Color, progress: &Progress) -> usize {
    let levels = levels_for_color(color);
    for (i, lvl) in levels.iter().enumerate() {
        if !lvl.is_complete(progress) {
            return i;
        }
    }
    levels.len().saturating_sub(1)
}

// ── Opponent branch selection ───────────────────────────────────────────────

/// What a branch (the subtree under one opponent reply) holds for the drill: how many drillable
/// player nodes it has, and the repetitions still missing on the active level and on the other
/// drillable levels.
#[derive(Default, Clone, Copy)]
struct BranchStats {
    drillable: usize,
    active_nodes: usize,
    active_deficit: u32,
    other_deficit: u32,
}

/// Only nodes of an unlocked level up to `active` count: a re-locked level is never drilled.
fn branch_stats(
    node: &RepertoireNode,
    color: Color,
    levels: &[Level],
    active: usize,
    progress: &Progress,
) -> BranchStats {
    let mut ids = Vec::new();
    node.collect_player_node_ids(color, &mut ids);
    let mut s = BranchStats::default();
    for id in &ids {
        let Some(l) = level_of_node(levels, id) else { continue };
        if l > active || !is_level_unlocked_in(levels, l, progress) {
            continue;
        }
        s.drillable += 1;
        let missing = MASTERY_STREAK.saturating_sub(progress.streak(id));
        if l == active {
            s.active_nodes += 1;
            s.active_deficit += missing;
        } else {
            s.other_deficit += missing;
        }
    }
    s
}

/// True when the player's move `node_id` may be drilled now: its level is not beyond `active`
/// and is currently unlocked (an earlier level that dropped below 90% re-locks it). The drill
/// stops before any other move, so a locked level is never offered, credited or penalised.
pub fn is_node_offered(levels: &[Level], node_id: &str, active: usize, progress: &Progress) -> bool {
    level_of_node(levels, node_id)
        .map_or(false, |l| l <= active && is_level_unlocked_in(levels, l, progress))
}

/// Chooses which opponent reply the drill plays next. Returns an index into `candidates`.
///
/// Only nodes of currently unlocked levels up to `active` count; a branch that only leads into a
/// re-locked or later level is chosen only when no candidate has any drillable node.
/// - Branches that still hold unmastered nodes of the active level are chosen first, weighted by
///   the repetitions they still need (lowest streaks weigh most). Every such branch has weight
///   >= 1, so none is ever starved, and `roll` breaks ties randomly.
/// - Else branches that hold unmastered nodes of an earlier (unlocked) level are weighted the
///   same way, so a weak move left behind at 90% still comes back.
/// - When everything drillable is mastered (keep-practising), one of the branches holding active
///   level nodes is chosen uniformly (any drillable branch if the active level has none here).
///
/// `roll` is any random number; the function itself is deterministic.
pub fn choose_opponent_branch(
    candidates: &[RepertoireNode],
    color: Color,
    levels: &[Level],
    active: usize,
    progress: &Progress,
    roll: u32,
) -> Option<usize> {
    if candidates.is_empty() {
        return None;
    }
    let stats: Vec<BranchStats> = candidates
        .iter()
        .map(|c| branch_stats(c, color, levels, active, progress))
        .collect();

    let any_active = stats.iter().any(|s| s.active_deficit > 0);
    let any_other = stats.iter().any(|s| s.other_deficit > 0);
    let any_active_nodes = stats.iter().any(|s| s.active_nodes > 0);
    let any_drillable = stats.iter().any(|s| s.drillable > 0);
    let weights: Vec<u32> = stats
        .iter()
        .map(|s| {
            if any_active {
                s.active_deficit
            } else if any_other {
                s.other_deficit
            } else if any_active_nodes {
                u32::from(s.active_nodes > 0)
            } else if any_drillable {
                u32::from(s.drillable > 0)
            } else {
                1
            }
        })
        .collect();

    let total: u32 = weights.iter().sum();
    let mut pick = roll % total.max(1);
    for (i, w) in weights.iter().enumerate() {
        if pick < *w {
            return Some(i);
        }
        pick -= *w;
    }
    Some(0)
}

/// Opponent reply for a drill restricted to the level `level` ("Drill this level").
///
/// - A branch holding unmastered moves of `level` is chosen first, weighted by the repetitions it
///   still needs. A branch that only holds moves of other levels is never chosen while such a
///   branch exists, even if those other moves are weak.
/// - When `level` is fully mastered here (review), one of the branches that holds moves of
///   `level` is chosen uniformly.
/// - A branch set with no move of `level` at all falls back to `choose_opponent_branch`.
///
/// Only moves of unlocked levels count, as in `choose_opponent_branch`.
pub fn choose_focused_branch(
    candidates: &[RepertoireNode],
    color: Color,
    levels: &[Level],
    level: usize,
    progress: &Progress,
    roll: u32,
) -> Option<usize> {
    if candidates.is_empty() {
        return None;
    }
    let stats: Vec<BranchStats> = candidates
        .iter()
        .map(|c| branch_stats(c, color, levels, level, progress))
        .collect();
    let weights: Vec<u32> = if stats.iter().any(|s| s.active_deficit > 0) {
        stats.iter().map(|s| s.active_deficit).collect()
    } else if stats.iter().any(|s| s.active_nodes > 0) {
        stats.iter().map(|s| u32::from(s.active_nodes > 0)).collect()
    } else {
        return choose_opponent_branch(candidates, color, levels, level, progress, roll);
    };
    let total: u32 = weights.iter().sum();
    let mut pick = roll % total.max(1);
    for (i, w) in weights.iter().enumerate() {
        if pick < *w {
            return Some(i);
        }
        pick -= *w;
    }
    Some(0)
}

// ── Castling input ──────────────────────────────────────────────────────────

/// shakmaty reports a castling move as king square -> rook square, but a player clicks the king's
/// destination (g1/c1/g8/c8). This converts a clicked king-destination into the rook square when
/// that castling move is legal; every other click is returned unchanged.
pub fn normalize_castle_target(game: &GameState, from: Square, clicked: Square) -> Square {
    if let Some((_, Role::King)) = game.piece_at(from) {
        if from.rank() == clicked.rank()
            && (clicked.file() as i32 - from.file() as i32).abs() == 2
        {
            let rook_file = if clicked.file() > from.file() { File::H } else { File::A };
            let rook = Square::from_coords(rook_file, from.rank());
            if game.reachable_squares(from).contains(&rook) {
                return rook;
            }
        }
    }
    clicked
}

/// Squares to mark as destinations for the piece on `from`: the legal squares, plus the king's
/// own destination (g/c file) for a legal castling move.
pub fn display_targets(game: &GameState, from: Square) -> Vec<Square> {
    let mut targets = game.reachable_squares(from);
    if let Some((color, Role::King)) = game.piece_at(from) {
        for sq in game.reachable_squares(from) {
            if let Some((c, Role::Rook)) = game.piece_at(sq) {
                if c == color {
                    let file = if sq.file() > from.file() { File::G } else { File::C };
                    targets.push(Square::from_coords(file, from.rank()));
                }
            }
        }
    }
    targets
}

/// True when the player's `from` -> `clicked` input is the repertoire move of `node`
/// (castling accepted either as king -> g/c file or king -> rook).
pub fn click_matches_node(game: &GameState, node: &RepertoireNode, from: Square, clicked: Square) -> bool {
    from == node.from && normalize_castle_target(game, from, clicked) == node.to
}

/// The square to highlight as the destination of `node`'s move (castling shows the king's square).
pub fn display_to(node: &RepertoireNode) -> Square {
    if node.san.starts_with("O-O-O") {
        Square::from_coords(File::C, node.from.rank())
    } else if node.san.starts_with("O-O") {
        Square::from_coords(File::G, node.from.rank())
    } else {
        node.to
    }
}

// ── Lines & Study Traversal ─────────────────────────────────────────────────

/// A full linear variation from start position to leaf node.
#[derive(Clone, Debug, PartialEq)]
pub struct RepertoireLine {
    /// Repertoire nodes along this line, in sequential order.
    pub nodes: Vec<RepertoireNode>,
}

impl RepertoireLine {
    /// Fixed speakable ID of this line (`W01`.., `B01`..), from the const tables in `repertoire.rs`.
    pub fn id(&self, color: Color) -> &'static str {
        crate::repertoire::line_id_for(color, &self.title()).unwrap_or("?")
    }

    /// Stable drill hash of this line (see `drill_hash`).
    pub fn hash(&self, color: Color) -> String {
        nodes_hash(color, &self.nodes)
    }

    /// Friendly display title for this line (e.g. "Main QGD: 1.d4 d5 2.c4 e6 3.Nc3...").
    pub fn title(&self) -> String {
        if self.nodes.is_empty() {
            return "Empty Line".to_string();
        }
        let moves: Vec<&str> = self.nodes.iter().map(|n| n.san).collect();
        let mut parts = Vec::new();
        for (i, m) in moves.iter().enumerate() {
            let ply = i + 1;
            let move_num = (ply + 1) / 2;
            if ply % 2 == 1 {
                parts.push(format!("{move_num}.{m}"));
            } else {
                parts.push(m.to_string());
            }
        }
        parts.join(" ")
    }
}

// ── Drill hash ──────────────────────────────────────────────────────────────

/// Crockford base32 (no I, L, O, U): speakable and hard to misread.
const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Characters in a drill hash. NEVER change: every published `#XXXXX` would change.
pub const DRILL_HASH_LEN: usize = 5;

/// UCI text of the move a node plays (castling as king -> g/c file, e.g. `e1g1`).
pub fn node_uci(node: &RepertoireNode) -> String {
    format!("{}{}", node.from, display_to(node))
}

/// Stable, speakable hash of a drill: FNV-1a 64 over `"W:"`/`"B:"` plus the UCI moves joined by
/// spaces, rendered as the top 25 bits in 5 Crockford base32 characters (`K7Q2M`, shown `#K7Q2M`).
/// Deterministic, no randomness. NEVER change the algorithm, the alphabet or the length: the
/// hashes already shared with the owner would change (`test_drill_hash_pinned` guards this).
pub fn drill_hash(color: Color, ucis: &[String]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |b: u8| {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    feed(if color == Color::White { b'W' } else { b'B' });
    feed(b':');
    for (i, m) in ucis.iter().enumerate() {
        if i > 0 {
            feed(b' ');
        }
        m.bytes().for_each(&mut feed);
    }
    let bits = h >> (64 - 5 * DRILL_HASH_LEN as u32);
    (0..DRILL_HASH_LEN)
        .map(|i| CROCKFORD[((bits >> (5 * (DRILL_HASH_LEN - 1 - i))) & 31) as usize] as char)
        .collect()
}

/// Hash of the moves from the start up to and including `nodes`' last node. For a whole line this
/// is the line's drill hash; for a prefix it names that position's drill path (Random pool).
pub fn nodes_hash(color: Color, nodes: &[RepertoireNode]) -> String {
    drill_hash(color, &nodes.iter().map(node_uci).collect::<Vec<_>>())
}

/// Drill hash of the path that ends at `node_id` (`None` if the node is unknown).
pub fn node_path_hash(color: Color, node_id: &str) -> Option<String> {
    let mut path = Vec::new();
    for root in &repertoire_for_color(color).roots {
        if find_path(root, node_id, &mut path) {
            return Some(nodes_hash(color, &path));
        }
    }
    None
}

fn find_path(node: &RepertoireNode, id: &str, path: &mut Vec<RepertoireNode>) -> bool {
    path.push(node.clone());
    if node.id == id || node.children.iter().any(|c| find_path(c, id, path)) {
        return true;
    }
    path.pop();
    false
}

/// The hash shown next to the line ID once the drill has settled on exactly one line
/// (`None` while several lines are still possible).
pub fn settled_hash(color: Color, node_id: Option<&str>) -> Option<String> {
    let lines = extract_lines(&repertoire_for_color(color));
    let mut hits = lines
        .iter()
        .filter(|l| node_id.map_or(true, |id| l.nodes.iter().any(|n| n.id == id)));
    let first = hits.next()?;
    hits.next().is_none().then(|| first.hash(color))
}

// ── "Copy board" export contexts ────────────────────────────────────────────

fn export_ctx_for(
    color: Color,
    name: String,
    line_id: Option<String>,
    drill_hash: Option<String>,
    nodes: &[RepertoireNode],
    book_moves: Option<Vec<String>>,
) -> crate::export::ExportCtx {
    crate::export::ExportCtx {
        opening: name,
        line_id,
        drill_hash,
        player: color,
        opponent: crate::export::Opponent::Book,
        moves: nodes.iter().map(node_uci).collect(),
        book_moves,
    }
}

/// Export for the drill after `node_id` was played (`None` = start position). It NEVER carries
/// the book answer: no `bookMoves`, no `because` text. The line ID lists the candidates until
/// the walk has settled on one line; the hash appears only then.
pub fn drill_export_ctx(color: Color, node_id: Option<&str>) -> crate::export::ExportCtx {
    let rep = repertoire_for_color(color);
    let mut path = Vec::new();
    if let Some(id) = node_id {
        for root in &rep.roots {
            if find_path(root, id, &mut path) {
                break;
            }
            path.clear();
        }
    }
    let ids = line_ids_through(color, node_id);
    let badge = line_badge_text(&ids);
    let line_id = badge.strip_prefix("Line ").map(str::to_string);
    export_ctx_for(color, rep.name.to_string(), line_id, settled_hash(color, node_id).map(|h| format!("#{h}")), &path, None)
}

/// Export for Study at `step` moves into `line`. Study may show the book move(s) of the
/// current position: the next move of the line.
pub fn study_export_ctx(color: Color, line: &RepertoireLine, step: usize) -> crate::export::ExportCtx {
    let rep = repertoire_for_color(color);
    let step = step.min(line.nodes.len());
    let book = line.nodes.get(step).map(|n| vec![node_uci(n)]).unwrap_or_default();
    export_ctx_for(
        color,
        format!("{}: {}", rep.name, line.title()),
        Some(line.id(color).to_string()),
        Some(format!("#{}", line.hash(color))),
        &line.nodes[..step],
        Some(book),
    )
}

/// Export for a Random-pool run `pos` moves into `line`. The run is a quiz, so no book move.
pub fn pool_export_ctx(color: Color, nodes: &[RepertoireNode], pos: usize) -> crate::export::ExportCtx {
    let rep = repertoire_for_color(color);
    let line = RepertoireLine { nodes: nodes.to_vec() };
    let pos = pos.min(line.nodes.len());
    export_ctx_for(
        color,
        format!("{}: {}", rep.name, line.title()),
        Some(line.id(color).to_string()),
        Some(format!("#{}", line.hash(color))),
        &line.nodes[..pos],
        None,
    )
}

/// IDs of every line that passes through the node `node_id` (`None` = the start position, so
/// every line). The drill walks a tree, so the line is only unique once it reaches a leaf.
pub fn line_ids_through(color: Color, node_id: Option<&str>) -> Vec<&'static str> {
    extract_lines(&repertoire_for_color(color))
        .iter()
        .filter(|l| node_id.map_or(true, |id| l.nodes.iter().any(|n| n.id == id)))
        .map(|l| l.id(color))
        .collect()
}

/// Text for the drill header badge: "Line W07" when the line is settled, otherwise the few
/// candidate IDs ("Line W05 / W06 / +2 more").
pub fn line_badge_text(ids: &[&str]) -> String {
    match ids {
        [] => "Line ?".to_string(),
        [one] => format!("Line {one}"),
        [a, b] => format!("Line {a} / {b}"),
        [a, b, rest @ ..] => format!("Line {a} / {b} / +{} more", rest.len()),
    }
}

/// Recursively extracts all linear variations from a repertoire tree.
///
/// A line is a root-to-leaf path. A path that stops at an inner node is ALSO a line when it has
/// a fixed ID (`W12` stops at 6.Be2 while `W40` goes on with ...e5): the owner's list names it,
/// so it stays a line (listed before the longer lines that extend it).
pub fn extract_lines(rep: &Repertoire) -> Vec<RepertoireLine> {
    let mut lines = Vec::new();
    for root in &rep.roots {
        let mut current_path = Vec::new();
        collect_lines_recursive(root, rep.color, &mut current_path, &mut lines);
    }
    lines
}

fn collect_lines_recursive(
    node: &RepertoireNode,
    color: Color,
    current_path: &mut Vec<RepertoireNode>,
    lines: &mut Vec<RepertoireLine>,
) {
    current_path.push(node.clone());
    if node.children.is_empty() {
        lines.push(RepertoireLine {
            nodes: current_path.clone(),
        });
    } else {
        let here = RepertoireLine { nodes: current_path.clone() };
        if line_id_for(color, &here.title()).is_some() {
            lines.push(here);
        }
        for child in &node.children {
            collect_lines_recursive(child, color, current_path, lines);
        }
    }
    current_path.pop();
}

// ── Study <-> Drill links ───────────────────────────────────────────────────

/// Index of the level a node belongs to, if any.
pub fn level_of_node(levels: &[Level], node_id: &str) -> Option<usize> {
    levels.iter().position(|l| l.node_ids.iter().any(|id| id == node_id))
}

/// The deepest level among the player's moves in a line (a line belongs to the level that
/// introduces its last new moves).
pub fn level_for_line(levels: &[Level], line: &RepertoireLine, color: Color) -> usize {
    line.nodes
        .iter()
        .filter(|n| n.color == color)
        .filter_map(|n| level_of_node(levels, &n.id))
        .max()
        .unwrap_or(0)
}

/// The level a drill should start on after studying `line`: the line's own level, but never a
/// locked one (clamped to the current active level).
pub fn drill_level_for_line(color: Color, line: &RepertoireLine, progress: &Progress) -> usize {
    let levels = levels_for_color(color);
    level_for_line(&levels, line, color).min(current_active_level(color, progress))
}

/// Index of the first study line that contains a move of `level_idx` (0 when none does).
pub fn first_line_for_level(color: Color, level_idx: usize) -> usize {
    let levels = levels_for_color(color);
    let lines = extract_lines(&repertoire_for_color(color));
    lines
        .iter()
        .position(|l| {
            l.nodes
                .iter()
                .any(|n| n.color == color && level_of_node(&levels, &n.id) == Some(level_idx))
        })
        .unwrap_or(0)
}

// ── Drill scope ─────────────────────────────────────────────────────────────

/// The player's next repertoire move after `cur` (`None` = the start position).
/// Only meaningful when it is the player's turn: on the opponent's turn it is the opponent's move.
pub fn expected_player_node<'a>(rep: &'a Repertoire, cur: Option<&'a RepertoireNode>) -> Option<&'a RepertoireNode> {
    match cur {
        None if rep.color == Color::White => rep.roots.first(),
        None => None,
        Some(n) => n.children.first(),
    }
}

// ── Export / import (Download / Restore progress) ───────────────────────────

/// `"app"` value of an exported progress file.
pub const EXPORT_APP: &str = "simple-chess";
/// `"version"` of the export wrapper. Bump only with a migration for older files.
pub const EXPORT_VERSION: u32 = 1;
/// Largest progress file Restore accepts, in bytes (a real one is a few KB).
pub const MAX_IMPORT_BYTES: usize = 512 * 1024;
/// Most nodes a progress file may hold (the repertoires have well under 500).
const MAX_IMPORT_NODES: usize = 5000;
/// File name offered by "Download progress".
pub const EXPORT_FILE_NAME: &str = "simple-chess-progress.json";

/// Why a progress file was refused. `Display` is the text shown to the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    TooLarge,
    NotJson,
    WrongApp,
    WrongVersion,
    Invalid,
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ImportError::TooLarge => "That file is too large to be a Simple Chess progress file. Nothing was changed.",
            ImportError::NotJson => "That file is not a readable progress file (it is not valid JSON). Nothing was changed.",
            ImportError::WrongApp => "That file is not from Simple Chess. Nothing was changed.",
            ImportError::WrongVersion => "That progress file has a version this app does not understand. Nothing was changed.",
            ImportError::Invalid => "That progress file is damaged or has unexpected contents. Nothing was changed.",
        })
    }
}

/// The text of a downloadable progress file: the progress inside an `app`/`version` wrapper.
pub fn wrap_progress(p: &Progress) -> String {
    let wrapped = serde_json::json!({
        "app": EXPORT_APP,
        "version": EXPORT_VERSION,
        "progress": p,
    });
    serde_json::to_string_pretty(&wrapped).unwrap_or_else(|_| "{}".to_string())
}

/// Parses and validates a progress file. The wrapped format is the normal one; a bare
/// `Progress` object (the raw localStorage value, i.e. the old unwrapped format) is accepted too.
/// Anything else is an `ImportError` and the caller must not touch the saved progress.
pub fn unwrap_progress(text: &str) -> Result<Progress, ImportError> {
    if text.len() > MAX_IMPORT_BYTES {
        return Err(ImportError::TooLarge);
    }
    let value: serde_json::Value = serde_json::from_str(text).map_err(|_| ImportError::NotJson)?;
    let obj = value.as_object().ok_or(ImportError::Invalid)?;
    let inner = if obj.contains_key("app") || obj.contains_key("version") {
        if obj.get("app").and_then(|v| v.as_str()) != Some(EXPORT_APP) {
            return Err(ImportError::WrongApp);
        }
        if obj.get("version").and_then(|v| v.as_u64()) != Some(EXPORT_VERSION as u64) {
            return Err(ImportError::WrongVersion);
        }
        obj.get("progress").ok_or(ImportError::Invalid)?.clone()
    } else if obj.contains_key("nodes") {
        value.clone()
    } else {
        return Err(ImportError::Invalid);
    };
    if !inner.get("nodes").map_or(false, |n| n.is_object()) {
        return Err(ImportError::Invalid);
    }
    let p: Progress = serde_json::from_value(inner).map_err(|_| ImportError::Invalid)?;
    if p.nodes.len() > MAX_IMPORT_NODES || p.nodes.keys().any(|k| k.is_empty() || k.len() > 200) {
        return Err(ImportError::Invalid);
    }
    if !p.saved_at.is_finite() || p.saved_at < 0.0 {
        return Err(ImportError::Invalid);
    }
    Ok(p)
}

/// Whether there is any progress that a restore would overwrite.
pub fn has_progress(p: &Progress) -> bool {
    !p.nodes.is_empty()
}

// ── Persistence Wrappers ────────────────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
pub fn load_progress() -> Progress {
    use gloo_storage::{LocalStorage, Storage};
    LocalStorage::get(PROGRESS_STORAGE_KEY).unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_progress() -> Progress {
    Progress::default()
}

/// Saves the progress; returns false when the browser refuses (storage disabled or full).
#[cfg(target_arch = "wasm32")]
pub fn save_progress(p: &Progress) -> bool {
    use gloo_storage::{LocalStorage, Storage};
    let mut stamped = p.clone();
    stamped.saved_at = js_sys::Date::now();
    LocalStorage::set(PROGRESS_STORAGE_KEY, &stamped).is_ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_progress(_p: &Progress) -> bool {
    true
}

/// Whether the browser lets us write to localStorage right now (private mode / quota / disabled
/// storage say no). Probes with a throwaway key.
#[cfg(target_arch = "wasm32")]
pub fn storage_writable() -> bool {
    use gloo_storage::{LocalStorage, Storage};
    let ok = LocalStorage::set("simple-chess.probe", "1").is_ok();
    LocalStorage::delete("simple-chess.probe");
    ok
}

#[cfg(not(target_arch = "wasm32"))]
pub fn storage_writable() -> bool {
    true
}

#[cfg(target_arch = "wasm32")]
pub fn reset_progress() {
    use gloo_storage::{LocalStorage, Storage};
    let _ = LocalStorage::delete(PROGRESS_STORAGE_KEY);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn reset_progress() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mastery_streak_and_progress_tracking() {
        let mut p = Progress::default();
        let node_id = "w:d4";

        assert_eq!(p.streak(node_id), 0);
        assert!(!p.is_mastered(node_id));

        p.record_success(node_id);
        assert_eq!(p.streak(node_id), 1);
        assert!(!p.is_mastered(node_id));

        p.record_success(node_id);
        assert_eq!(p.streak(node_id), 2);
        assert!(!p.is_mastered(node_id));

        p.record_success(node_id);
        assert_eq!(p.streak(node_id), 3);
        assert!(p.is_mastered(node_id));

        // Wrong move resets streak to 0
        p.record_failure(node_id);
        assert_eq!(p.streak(node_id), 0);
        assert!(!p.is_mastered(node_id));

        // Hint resets streak to 0
        p.record_success(node_id);
        p.record_hint(node_id);
        assert_eq!(p.streak(node_id), 0);
    }

    #[test]
    fn test_progress_json_serialization_roundtrip() {
        let mut p = Progress::default();
        p.record_success("w:d4");
        p.record_success("w:d4");
        p.record_success("w:d4");

        let json = p.to_json();
        let restored = Progress::from_json(&json);
        assert_eq!(p, restored);

        // Corrupt json safely returns default
        let corrupt = Progress::from_json("not valid json");
        assert_eq!(corrupt, Progress::default());
    }

    #[test]
    fn test_progress_json_tolerates_missing_and_unknown_fields() {
        // An empty object, a save from before a field was added, and a save that still carries
        // the removed active_level_* keys must all load without wiping the stored stats.
        assert_eq!(Progress::from_json("{}"), Progress::default());

        let partial = Progress::from_json(r#"{"nodes":{"w:d4":{"streak":2}}}"#);
        assert_eq!(partial.streak("w:d4"), 2);
        assert_eq!(partial.nodes["w:d4"].hint_count, 0);

        let old = Progress::from_json(
            r#"{"nodes":{"w:d4":{"streak":3,"total_attempts":3,"correct_attempts":3,"hint_count":0,"last_missed":false}},"active_level_white":1,"active_level_black":0}"#,
        );
        assert!(old.is_mastered("w:d4"));
    }

    #[test]
    fn test_level_unlock_gating() {
        let mut p = Progress::default();
        let levels = queens_gambit_levels();
        assert!(!levels.is_empty());

        // Level 1 is always unlocked
        assert!(is_level_unlocked(Color::White, 0, &p));
        // Level 2 is locked initially
        assert!(!is_level_unlocked(Color::White, 1, &p));

        // Master all Level 1 nodes
        for id in &levels[0].node_ids {
            for _ in 0..MASTERY_STREAK {
                p.record_success(id);
            }
        }

        assert!(levels[0].is_complete(&p));
        assert_eq!(levels[0].percentage(&p), 100);
        // Now Level 2 unlocks
        assert!(is_level_unlocked(Color::White, 1, &p));
    }

    #[test]
    fn test_every_repertoire_node_assigned_to_a_level() {
        let qg = queens_gambit_repertoire();
        let qg_all_ids = qg.player_node_ids();
        let qg_levels = queens_gambit_levels();
        let mut covered_qg = std::collections::HashSet::new();
        for lvl in &qg_levels {
            assert!(!lvl.node_ids.is_empty(), "Level {} has no nodes!", lvl.title);
            for id in &lvl.node_ids {
                assert!(qg_all_ids.contains(id), "Level has unknown node id {}", id);
                covered_qg.insert(id.clone());
            }
        }
        assert_eq!(
            covered_qg.len(),
            qg_all_ids.len(),
            "All QG player nodes must be covered by levels"
        );

        let md = modern_defense_repertoire();
        let md_all_ids = md.player_node_ids();
        let md_levels = modern_defense_levels();
        let mut covered_md = std::collections::HashSet::new();
        for lvl in &md_levels {
            assert!(!lvl.node_ids.is_empty(), "Level {} has no nodes!", lvl.title);
            for id in &lvl.node_ids {
                assert!(md_all_ids.contains(id), "Level has unknown node id {}", id);
                covered_md.insert(id.clone());
            }
        }
        assert_eq!(
            covered_md.len(),
            md_all_ids.len(),
            "All MD player nodes must be covered by levels"
        );
    }

    fn sample_progress() -> Progress {
        let mut p = Progress::default();
        p.record_success("w:d4");
        p.record_success("w:d4");
        p.record_hint("w:d4_d5");
        p.saved_at = 1_700_000_000_000.0;
        p
    }

    #[test]
    fn test_export_round_trip() {
        let p = sample_progress();
        let text = wrap_progress(&p);
        assert!(text.contains("\"app\": \"simple-chess\"") && text.contains("\"version\": 1"));
        assert_eq!(unwrap_progress(&text), Ok(p));
        // Empty progress round-trips too.
        let empty = Progress::default();
        assert_eq!(unwrap_progress(&wrap_progress(&empty)), Ok(empty));
    }

    #[test]
    fn test_import_accepts_the_old_unwrapped_format() {
        let p = sample_progress();
        let raw = serde_json::to_string(&p).unwrap();
        assert_eq!(unwrap_progress(&raw), Ok(p));
        // An even older save without saved_at still loads (saved_at = 0).
        let old = unwrap_progress(r#"{"nodes":{"w:d4":{"streak":2}},"active_level_white":1}"#).unwrap();
        assert_eq!(old.saved_at, 0.0);
        assert_eq!(old.streak("w:d4"), 2);
    }

    #[test]
    fn test_import_rejects_corrupt_wrong_app_wrong_version_and_oversized() {
        assert_eq!(unwrap_progress("not json {"), Err(ImportError::NotJson));
        assert_eq!(unwrap_progress(""), Err(ImportError::NotJson));
        assert_eq!(unwrap_progress("[1,2]"), Err(ImportError::Invalid));
        assert_eq!(unwrap_progress("{}"), Err(ImportError::Invalid));
        assert_eq!(
            unwrap_progress(r#"{"app":"other","version":1,"progress":{"nodes":{}}}"#),
            Err(ImportError::WrongApp)
        );
        assert_eq!(
            unwrap_progress(r#"{"app":"simple-chess","version":2,"progress":{"nodes":{}}}"#),
            Err(ImportError::WrongVersion)
        );
        assert_eq!(
            unwrap_progress(r#"{"app":"simple-chess","version":1}"#),
            Err(ImportError::Invalid)
        );
        assert_eq!(
            unwrap_progress(r#"{"app":"simple-chess","version":1,"progress":{"nodes":{"a":{"streak":"x"}}}}"#),
            Err(ImportError::Invalid)
        );
        assert_eq!(
            unwrap_progress(r#"{"app":"simple-chess","version":1,"progress":{"nodes":[]}}"#),
            Err(ImportError::Invalid)
        );
        let big = format!("{{\"nodes\":{{}},\"pad\":\"{}\"}}", "x".repeat(MAX_IMPORT_BYTES));
        assert_eq!(unwrap_progress(&big), Err(ImportError::TooLarge));
        for e in [ImportError::TooLarge, ImportError::NotJson, ImportError::WrongApp, ImportError::WrongVersion, ImportError::Invalid] {
            assert!(e.to_string().contains("Nothing was changed"));
        }
    }

    #[test]
    fn test_has_progress() {
        assert!(!has_progress(&Progress::default()));
        assert!(has_progress(&sample_progress()));
    }

    #[test]
    fn test_line_ids_unique_stable_format_and_complete() {
        use std::collections::HashSet;
        for (color, prefix) in [(Color::White, 'W'), (Color::Black, 'B')] {
            let lines = extract_lines(&repertoire_for_color(color));
            let mut seen = HashSet::new();
            for line in &lines {
                let id = line.id(color);
                let b = id.as_bytes();
                assert!(
                    b.len() == 3 && b[0] as char == prefix && b[1].is_ascii_digit() && b[2].is_ascii_digit(),
                    "bad id {id:?} for {}", line.title()
                );
                assert!(seen.insert(id), "duplicate id {id}");
            }
            assert_eq!(seen.len(), lines.len());
            // The table has no stale rows either.
            let table = if color == Color::White { crate::repertoire::WHITE_LINE_IDS } else { crate::repertoire::BLACK_LINE_IDS };
            assert_eq!(table.len(), lines.len());
        }
        assert_eq!(line_badge_text(&["W07"]), "Line W07");
        assert_eq!(line_badge_text(&["W01", "W02", "W03", "W04"]), "Line W01 / W02 / +2 more");
        assert_eq!(line_ids_through(Color::White, None).len(), extract_lines(&repertoire_for_color(Color::White)).len());
        // Spot-pin: the first lines never get renumbered.
        let w = extract_lines(&repertoire_for_color(Color::White));
        assert_eq!(w[0].id(Color::White), "W01");
    }

    #[test]
    fn test_drill_hash_unique_stable_and_pinned() {
        use std::collections::HashMap;
        // Pinned: changing the algorithm changes every hash already shared.
        assert_eq!(drill_hash(Color::White, &[]), drill_hash(Color::White, &[]));
        assert_ne!(drill_hash(Color::White, &["d2d4".into()]), drill_hash(Color::Black, &["d2d4".into()]));
        let w = extract_lines(&repertoire_for_color(Color::White));
        assert_eq!(w[0].hash(Color::White), "P5KEC");
        // No collisions over every line AND every move path (the Random pool names positions).
        for color in [Color::White, Color::Black] {
            let mut by_hash: HashMap<String, Vec<String>> = HashMap::new();
            let mut paths = std::collections::HashSet::new();
            for line in extract_lines(&repertoire_for_color(color)) {
                for end in 1..=line.nodes.len() {
                    let key: Vec<String> = line.nodes[..end].iter().map(node_uci).collect();
                    if paths.insert(key.clone()) {
                        by_hash.entry(drill_hash(color, &key)).or_default().push(key.join(" "));
                    }
                }
            }
            for (h, v) in &by_hash {
                assert_eq!(v.len(), 1, "hash {h} collides: {v:?}");
                assert_eq!(h.len(), DRILL_HASH_LEN);
                assert!(h.bytes().all(|b| CROCKFORD.contains(&b)));
            }
            // A line's hash equals the path hash of its leaf, and its settled hash.
            for line in extract_lines(&repertoire_for_color(color)) {
                let leaf = line.nodes.last().unwrap();
                assert_eq!(node_path_hash(color, &leaf.id), Some(line.hash(color)));
                if leaf.children.is_empty() {
                    assert_eq!(settled_hash(color, Some(&leaf.id)), Some(line.hash(color)));
                } else {
                    // A line that ends on an inner node (W12, W15, B15, B20) is not settled there:
                    // longer lines still pass through the node.
                    assert_eq!(settled_hash(color, Some(&leaf.id)), None);
                }
            }
        }
        assert_eq!(settled_hash(Color::White, None), None);
    }

    #[test]
    fn test_extract_lines() {
        let qg = queens_gambit_repertoire();
        let lines = extract_lines(&qg);
        assert!(!lines.is_empty());
        for line in &lines {
            assert!(!line.nodes.is_empty());
            assert!(!line.title().is_empty());
        }
    }
}

// ── Drill simulation tests ──────────────────────────────────────────────────

#[cfg(test)]
mod drill_tests {
    use super::*;

    /// Tiny deterministic generator so the simulations are reproducible.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 33) as u32
        }
    }

    /// How the simulated user treats each of his own moves.
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Mode {
        /// Plays the repertoire move straight away.
        Clean,
        /// Presses the Hint button first, then plays the move.
        Hint,
        /// Plays a wrong move first (auto-hint), then the repertoire move.
        Wrong,
        /// Hint, then a wrong move, then the repertoire move.
        HintAndWrong,
    }

    #[derive(Default)]
    struct CastleCounts {
        king_to_target: usize,
        king_to_rook: usize,
    }

    /// Plays one drill line from the start position exactly like the drill screen does: the user
    /// moves through `click_matches_node`, the opponent through `choose_opponent_branch`.
    /// Returns the number of the user's moves played.
    fn drill_one_line(
        rep: &Repertoire,
        level: &Level,
        progress: &mut Progress,
        rng: &mut Lcg,
        mode: Mode,
        castles: &mut CastleCounts,
    ) -> usize {
        let color = rep.color;
        let all_levels = levels_for_color(color);
        let mut game = GameState::new();
        let mut cur: Option<&RepertoireNode> = None;
        let mut attempt = Attempt::default();
        let mut played = 0;
        loop {
            if game.turn() == color {
                let Some(target) = expected_player_node(rep, cur) else { break };
                assert_eq!(target.color, color);
                if !is_node_offered(&all_levels, &target.id, level.index, progress) {
                    break; // the drill stops before a move of a later or re-locked level
                }

                // A wrong move: any legal move that is not the repertoire move.
                if matches!(mode, Mode::Hint | Mode::HintAndWrong) {
                    attempt.hint(progress, &target.id);
                }
                if matches!(mode, Mode::Wrong | Mode::HintAndWrong) {
                    let wrong = game
                        .legal_moves()
                        .into_iter()
                        .find(|m| m.from() != Some(target.from) || m.to() != target.to)
                        .expect("a legal alternative exists");
                    let (wf, wt) = (wrong.from().unwrap(), wrong.to());
                    assert!(!click_matches_node(&game, target, wf, wt), "wrong move accepted at {}", target.id);
                    attempt.wrong(progress, &target.id);
                }

                // Castling alternates between clicking the king's destination and the rook.
                let clicked = if target.san.starts_with("O-O") {
                    if (castles.king_to_target + castles.king_to_rook) % 2 == 0 {
                        castles.king_to_target += 1;
                        display_to(target)
                    } else {
                        castles.king_to_rook += 1;
                        target.to
                    }
                } else {
                    target.to
                };
                assert!(
                    click_matches_node(&game, target, target.from, clicked),
                    "correct move {} not accepted (clicked {})",
                    target.id,
                    clicked
                );
                attempt.correct(progress, &target.id);
                let mv_to = normalize_castle_target(&game, target.from, clicked);
                assert!(game.apply_move(target.from, mv_to), "could not play {}", target.id);
                cur = Some(target);
                played += 1;
            } else {
                let cands: &[RepertoireNode] = match cur {
                    None => &rep.roots,
                    Some(n) => &n.children,
                };
                let Some(idx) = choose_opponent_branch(cands, color, &all_levels, level.index, progress, rng.next()) else {
                    break;
                };
                let chosen = &cands[idx];
                assert!(game.apply_move(chosen.from, chosen.to), "could not play opponent {}", chosen.id);
                cur = Some(chosen);
            }
        }
        played
    }

    fn all_nodes<'a>(node: &'a RepertoireNode, out: &mut Vec<&'a RepertoireNode>) {
        out.push(node);
        for c in &node.children {
            all_nodes(c, out);
        }
    }

    fn nodes_of(rep: &Repertoire) -> Vec<&RepertoireNode> {
        let mut out = Vec::new();
        for r in &rep.roots {
            all_nodes(r, &mut out);
        }
        out
    }

    /// A perfect, deterministic user drills every level of both repertoires to 100%, level by
    /// level: the level must be locked before it is earned, complete after, and unlock the next.
    #[test]
    fn test_simulated_perfect_user_masters_every_level_and_unlocks_the_next() {
        for color in [Color::White, Color::Black] {
            let rep = repertoire_for_color(color);
            let levels = levels_for_color(color);
            let mut progress = Progress::default();
            let mut rng = Lcg(0x5eed);
            let mut castles = CastleCounts::default();
            let mut total_lines = 0;

            for (i, lvl) in levels.iter().enumerate() {
                assert!(is_level_unlocked(color, i, &progress), "{:?} level {} should be unlocked", color, i + 1);
                if i + 1 < levels.len() {
                    assert!(
                        !is_level_unlocked(color, i + 1, &progress),
                        "{:?} level {} must stay locked until level {} is done",
                        color, i + 2, i + 1
                    );
                }
                let mut lines = 0;
                while lvl.percentage(&progress) < 100 {
                    lines += 1;
                    assert!(
                        lines <= 2000,
                        "{:?} {} not reaching 100% after {} lines (at {}%)",
                        color, lvl.title, lines, lvl.percentage(&progress)
                    );
                    drill_one_line(&rep, lvl, &mut progress, &mut rng, Mode::Clean, &mut castles);
                }
                assert!(lvl.is_complete(&progress), "{:?} {} complete", color, lvl.title);
                if i + 1 < levels.len() {
                    assert!(is_level_unlocked(color, i + 1, &progress), "{:?} level {} should unlock", color, i + 2);
                }
                println!("{:?} {}: {} nodes, {} lines to 100%", color, lvl.title, lvl.total_nodes(), lines);
                total_lines += lines;
            }

            assert_eq!(overall_percentage(color, &progress), 100, "{:?} overall", color);
            println!("{:?}: {} drill lines to master the whole repertoire", color, total_lines);
            assert!(castles.king_to_target > 0, "{:?}: no castling by king destination exercised", color);
            assert!(castles.king_to_rook > 0, "{:?}: no castling by rook square exercised", color);
        }
    }

    /// Every hint / miss path: a node can never become mastered without three clean answers.
    #[test]
    fn test_hint_and_miss_paths_never_earn_mastery() {
        let id = "w:d4";

        // Unit paths on one node.
        let mut p = Progress::default();
        let mut a = Attempt::default();
        for _ in 0..10 {
            a.hint(&mut p, id);
            a.correct(&mut p, id);
        }
        assert_eq!(p.streak(id), 0, "hint then correct, repeated");
        for _ in 0..10 {
            a.wrong(&mut p, id);
            a.correct(&mut p, id);
        }
        assert_eq!(p.streak(id), 0, "miss then correct, repeated");
        for _ in 0..10 {
            a.hint(&mut p, id);
            a.wrong(&mut p, id);
            a.wrong(&mut p, id);
            a.correct(&mut p, id);
        }
        assert_eq!(p.streak(id), 0, "hint + two misses then correct, repeated");
        assert!(!p.is_mastered(id));

        // Two clean answers, then a miss: back to zero, and three clean answers are needed again.
        a.correct(&mut p, id);
        a.correct(&mut p, id);
        assert_eq!(p.streak(id), 2);
        a.wrong(&mut p, id);
        a.correct(&mut p, id);
        assert_eq!(p.streak(id), 0);
        for n in 1..=3 {
            a.correct(&mut p, id);
            assert_eq!(p.streak(id), n);
        }
        assert!(p.is_mastered(id));

        // A mastered node that needs a hint loses its mastery, and the assisted correct move does
        // not give it back.
        a.hint(&mut p, id);
        assert!(!p.is_mastered(id));
        a.correct(&mut p, id);
        assert!(!p.is_mastered(id));
        assert!(p.nodes[id].last_missed);

        // The attempt tracker resets after the correct move: the next answer is clean again.
        assert!(!a.is_assisted());
        a.correct(&mut p, id);
        assert_eq!(p.streak(id), 1);
    }

    /// Whole-level simulation: a user who is assisted on every move (hint, miss, or both) never
    /// masters a single node and never unlocks anything, however often he drills.
    #[test]
    fn test_assisted_drilling_never_masters_or_unlocks() {
        for color in [Color::White, Color::Black] {
            let rep = repertoire_for_color(color);
            let levels = levels_for_color(color);
            for mode in [Mode::Hint, Mode::Wrong, Mode::HintAndWrong] {
                let mut progress = Progress::default();
                let mut rng = Lcg(7);
                let mut castles = CastleCounts::default();
                for _ in 0..60 {
                    drill_one_line(&rep, &levels[0], &mut progress, &mut rng, mode, &mut castles);
                }
                assert!(
                    progress.nodes.values().all(|s| s.streak == 0),
                    "{:?} {:?}: some node got a streak",
                    color, mode
                );
                assert_eq!(levels[0].percentage(&progress), 0, "{:?} {:?}", color, mode);
                assert_eq!(overall_percentage(color, &progress), 0);
                assert!(!is_level_unlocked(color, 1, &progress), "{:?} {:?}: level 2 unlocked", color, mode);
            }
        }
    }

    /// A mix: clean on some lines, assisted on others. Mastery only ever comes from clean runs.
    #[test]
    fn test_mixed_clean_and_assisted_lines_need_clean_runs() {
        let color = Color::White;
        let rep = repertoire_for_color(color);
        let levels = levels_for_color(color);
        let mut progress = Progress::default();
        let mut rng = Lcg(99);
        let mut castles = CastleCounts::default();
        // 1.d4 is on every line. Two clean lines, one hinted line, then two clean lines:
        // the hint resets the streak, so 1.d4 is mastered only after the final three clean ones.
        for mode in [Mode::Clean, Mode::Clean, Mode::Hint] {
            drill_one_line(&rep, &levels[0], &mut progress, &mut rng, mode, &mut castles);
        }
        assert_eq!(progress.streak("w:d4"), 0);
        for expected in 1..=3 {
            drill_one_line(&rep, &levels[0], &mut progress, &mut rng, Mode::Clean, &mut castles);
            assert_eq!(progress.streak("w:d4"), expected);
        }
        assert!(progress.is_mastered("w:d4"));
    }

    #[test]
    fn test_levels_are_disjoint_and_cover_every_node() {
        for color in [Color::White, Color::Black] {
            let all = repertoire_for_color(color).player_node_ids();
            let levels = levels_for_color(color);
            let total: usize = levels.iter().map(|l| l.node_ids.len()).sum();
            let unique: HashSet<&String> = levels.iter().flat_map(|l| l.node_ids.iter()).collect();
            assert_eq!(total, unique.len(), "{:?}: a node sits in two levels", color);
            assert_eq!(unique.len(), all.len(), "{:?}: levels do not cover every node", color);
            for lvl in &levels {
                assert!(!lvl.node_ids.is_empty(), "{:?} {} is empty", color, lvl.title);
            }
        }
    }

    /// The drill stops before a move of a later level, so the level that is not unlocked yet never
    /// collects mastery as a side effect of drilling an earlier one.
    #[test]
    fn test_levels_are_monotone_along_every_line() {
        for color in [Color::White, Color::Black] {
            let levels = levels_for_color(color);
            let rep = repertoire_for_color(color);
            for line in extract_lines(&rep) {
                let mut prev = 0;
                for n in line.nodes.iter().filter(|n| n.color == color) {
                    let l = level_of_node(&levels, &n.id).expect("every player node has a level");
                    assert!(l >= prev, "{:?} {}: level {} node after a level {} node", color, n.id, l + 1, prev + 1);
                    prev = l;
                }
            }
        }
    }

    #[test]
    fn test_drilling_a_level_gives_no_credit_to_later_levels() {
        for color in [Color::White, Color::Black] {
            let rep = repertoire_for_color(color);
            let levels = levels_for_color(color);
            let mut progress = Progress::default();
            let mut rng = Lcg(3);
            let mut castles = CastleCounts::default();
            for _ in 0..200 {
                drill_one_line(&rep, &levels[0], &mut progress, &mut rng, Mode::Clean, &mut castles);
            }
            for lvl in levels.iter().skip(1) {
                assert_eq!(lvl.mastered_count(&progress), 0, "{:?} {} got credit while locked", color, lvl.title);
            }
            assert!(levels[0].is_complete(&progress));
        }
    }

    #[test]
    fn test_first_level_wins_removes_overlap() {
        let mk = |index, ids: &[&str]| Level {
            index,
            title: "t",
            description: "d",
            node_ids: ids.iter().map(|s| s.to_string()).collect(),
        };
        let out = first_level_wins(vec![mk(0, &["a", "b"]), mk(1, &["b", "c"])]);
        assert_eq!(out[0].node_ids, vec!["a", "b"]);
        assert_eq!(out[1].node_ids, vec!["c"]);
    }

    #[test]
    fn test_castling_input_in_every_castling_node() {
        let mut checked = 0;
        for color in [Color::White, Color::Black] {
            let rep = repertoire_for_color(color);
            for node in nodes_of(&rep) {
                if !node.san.starts_with("O-O") {
                    continue;
                }
                let game = GameState::from_fen(&node.fen_before).expect("fen");
                let target = display_to(node);
                assert_ne!(target, node.to, "{}: king target differs from the rook square", node.id);
                assert!(click_matches_node(&game, node, node.from, target), "{}: king -> {}", node.id, target);
                assert!(click_matches_node(&game, node, node.from, node.to), "{}: king -> rook", node.id);
                assert!(display_targets(&game, node.from).contains(&target), "{}: g/c square shown", node.id);
                // Another square is not the castling move.
                let other = if target.file() as i32 > 3 { Square::E2 } else { Square::E7 };
                assert!(!click_matches_node(&game, node, node.from, other));
                // And it really plays.
                let mut g = game.clone();
                assert!(g.apply_move(node.from, normalize_castle_target(&game, node.from, target)));
                checked += 1;
            }
        }
        assert!(checked >= 8, "expected the repertoires to contain castling nodes, got {checked}");
    }

    #[test]
    fn test_normalize_castle_target_leaves_other_clicks_alone() {
        let game = GameState::new();
        // King on e1 cannot castle at the start: g1 stays g1.
        assert_eq!(normalize_castle_target(&game, Square::E1, Square::G1), Square::G1);
        // A knight click is never changed.
        assert_eq!(normalize_castle_target(&game, Square::G1, Square::F3), Square::F3);
    }

    /// Study mode replays every line through `apply_move(from, to)`, castling included.
    #[test]
    fn test_every_line_replays_for_study_mode() {
        for color in [Color::White, Color::Black] {
            let rep = repertoire_for_color(color);
            let mut castles = 0;
            for line in extract_lines(&rep) {
                let mut g = GameState::new();
                for n in &line.nodes {
                    assert!(g.apply_move(n.from, n.to), "{}: {} does not replay", line.title(), n.san);
                    if n.san.starts_with("O-O") {
                        castles += 1;
                    }
                }
            }
            assert!(castles > 0, "{:?} has no castling line", color);
        }
    }

    fn mastered_through(levels: &[Level], upto: usize) -> Progress {
        let mut p = Progress::default();
        for lvl in levels.iter().take(upto) {
            for id in &lvl.node_ids {
                for _ in 0..MASTERY_STREAK {
                    p.record_success(id);
                }
            }
        }
        p
    }

    #[test]
    fn test_study_line_carries_its_level_into_the_drill() {
        for color in [Color::White, Color::Black] {
            let levels = levels_for_color(color);
            let lines = extract_lines(&repertoire_for_color(color));
            for lvl_idx in 0..levels.len() {
                let line_idx = first_line_for_level(color, lvl_idx);
                let line = &lines[line_idx];
                assert!(
                    line.nodes.iter().any(|n| n.color == color && level_of_node(&levels, &n.id) == Some(lvl_idx)),
                    "{:?} level {}: the first line must contain a move of the level",
                    color, lvl_idx + 1
                );
                assert!(level_for_line(&levels, line, color) >= lvl_idx);

                // Levels before it are mastered: the drill opens on the studied line's level.
                let unlocked = mastered_through(&levels, lvl_idx);
                assert_eq!(drill_level_for_line(color, line, &unlocked), lvl_idx);
                // Nothing mastered: the drill is clamped to the first (unlocked) level.
                assert_eq!(drill_level_for_line(color, line, &Progress::default()), 0);
            }
        }
    }

    #[test]
    fn test_choose_opponent_branch_weights_and_no_starvation() {
        let color = Color::White;
        let rep = repertoire_for_color(color);
        let levels = levels_for_color(color);
        // After 1.d4 d5 2.c4 the opponent's branches are the 2nd-move replies.
        let after_c4 = &rep.roots[0].children[0].children[0].children;
        assert!(after_c4.len() >= 5);
        // Level 5 (index 4): countergambits Albin / Symmetrical / Baltic / Chigorin, 2...Nf6 and the
        // QGD side lines (under 2...e6). It is only drillable once levels 1-4 are complete.
        let base = mastered_through(&levels, 4);

        // Nothing of level 5 mastered: every relevant branch is chosen for some roll; irrelevant
        // ones never.
        let progress = base.clone();
        let mut seen = HashSet::new();
        for roll in 0..2000u32 {
            let i = choose_opponent_branch(after_c4, color, &levels, 4, &progress, roll).unwrap();
            seen.insert(after_c4[i].san);
        }
        for san in ["e5", "c5", "Bf5", "Nc6", "Nf6", "e6"] {
            assert!(seen.contains(san), "branch ...{san} starved");
        }
        for san in ["dxc4", "c6"] {
            assert!(!seen.contains(san), "irrelevant branch ...{san} chosen while level branches are open");
        }

        // Master the Albin branch: it is no longer chosen while others are open.
        let mut p = base.clone();
        let albin = after_c4.iter().find(|c| c.san == "e5").unwrap();
        let mut ids = Vec::new();
        albin.collect_player_node_ids(color, &mut ids);
        for id in &ids {
            for _ in 0..MASTERY_STREAK {
                p.record_success(id);
            }
        }
        for roll in 0..500u32 {
            let i = choose_opponent_branch(after_c4, color, &levels, 4, &p, roll).unwrap();
            assert_ne!(after_c4[i].san, "e5", "mastered branch chosen over open ones");
        }

        // A branch with a lower streak is weighted more than one with a higher streak.
        let mut p2 = base.clone();
        let symmetrical = after_c4.iter().find(|c| c.san == "c5").unwrap();
        let mut c5_ids = Vec::new();
        symmetrical.collect_player_node_ids(color, &mut c5_ids);
        for id in &c5_ids {
            p2.record_success(id);
            p2.record_success(id);
        }
        let (mut c5_hits, mut e5_hits) = (0, 0);
        for roll in 0..4000u32 {
            let i = choose_opponent_branch(after_c4, color, &levels, 4, &p2, roll).unwrap();
            match after_c4[i].san {
                "c5" => c5_hits += 1,
                "e5" => e5_hits += 1,
                _ => {}
            }
        }
        assert!(c5_hits > 0 && e5_hits > c5_hits, "streak-2 branch should be rarer: c5={c5_hits} e5={e5_hits}");

        // Everything in the level mastered: keep practising picks level branches only.
        let all_done = mastered_through(&levels, 5);
        for roll in 0..300u32 {
            let i = choose_opponent_branch(after_c4, color, &levels, 4, &all_done, roll).unwrap();
            assert!(
                ["e5", "c5", "Bf5", "Nc6", "Nf6", "e6"].contains(&after_c4[i].san),
                "chose {} at roll {roll}",
                after_c4[i].san
            );
        }

        // Empty candidates give None; a level with no node in any branch still gives an answer.
        assert_eq!(choose_opponent_branch(&[], color, &levels, 4, &progress, 3), None);
        assert!(choose_opponent_branch(after_c4, color, &levels, 0, &Progress::default(), 11).is_some());
    }

    /// Round 6: branch weighting looks at every drillable level up to the active one, and a
    /// re-locked level is never chosen over a drillable one.
    #[test]
    fn test_choose_opponent_branch_considers_other_levels_and_skips_relocked_ones() {
        let color = Color::White;
        let rep = repertoire_for_color(color);
        let levels = levels_for_color(color);
        let after_c4 = &rep.roots[0].children[0].children[0].children;
        // The QGD branch (...e6) holds the level-1 moves.
        let qgd = after_c4.iter().position(|c| c.san == "e6").unwrap();

        // (a) Levels 1-5 mastered, then one level-5 move is missed. Level 5 has 17 moves, so it
        // stays complete and level 6 is the active level, yet the branch holding the weak level-5
        // move is the only one with work left and must come back.
        let weak = levels[4].node_ids[0].clone();
        let weak_branch = after_c4
            .iter()
            .position(|c| {
                let mut ids = Vec::new();
                c.collect_player_node_ids(color, &mut ids);
                ids.contains(&weak)
            })
            .unwrap();
        let mut p = mastered_through(&levels, 5);
        p.record_failure(&weak);
        assert!(levels[4].is_complete(&p));
        assert_eq!(current_active_level(color, &p), 5);
        for roll in 0..200u32 {
            let i = choose_opponent_branch(after_c4, color, &levels, 5, &p, roll).unwrap();
            assert_eq!(i, weak_branch, "the weak earlier-level branch must be drilled");
        }

        // (b) Re-lock: every level-1 move is hinted, so levels 2-6 are locked. Even with level 5
        // as the active level, the locked Albin/Symmetrical/... branches are never chosen: only
        // the level-1 (QGD) branch is drillable.
        let mut relocked = mastered_through(&levels, 5);
        for id in &levels[0].node_ids {
            relocked.record_hint(id);
        }
        assert!(!is_level_unlocked_in(&levels, 4, &relocked));
        for roll in 0..300u32 {
            let i = choose_opponent_branch(after_c4, color, &levels, 4, &relocked, roll).unwrap();
            assert_eq!(i, qgd, "a re-locked level's branch was chosen");
        }

        // The drill's per-move gate: later level, re-locked level, and a normal move.
        let albin_node = levels[4].node_ids[0].clone();
        assert!(!is_node_offered(&levels, &albin_node, 3, &mastered_through(&levels, 5)), "later level");
        assert!(!is_node_offered(&levels, &albin_node, 4, &relocked), "re-locked level");
        assert!(is_node_offered(&levels, &albin_node, 4, &mastered_through(&levels, 4)));
    }

    /// "Drill this level": the level-restricted chooser never picks a branch that only holds
    /// other levels' moves while the chosen level has unmastered moves, and as review of a fully
    /// mastered level it still stays on branches that hold that level's moves.
    #[test]
    fn test_choose_focused_branch_stays_on_the_chosen_level() {
        let color = Color::White;
        let rep = repertoire_for_color(color);
        let levels = levels_for_color(color);
        let focus = 5; // level 6: the biggest White level
        let holds = |c: &RepertoireNode, lvl: usize| {
            let mut ids = Vec::new();
            c.collect_player_node_ids(color, &mut ids);
            ids.iter().any(|id| level_of_node(&levels, id) == Some(lvl))
        };
        // A set of opponent replies where at least two branches hold level-6 moves AND one holds
        // the weak level-5 move below (searched in the tree, so the test does not hard-code it).
        fn candidate_sets<'a>(nodes: &'a [RepertoireNode], out: &mut Vec<&'a [RepertoireNode]>) {
            out.push(nodes);
            for n in nodes {
                candidate_sets(&n.children, out);
            }
        }
        let weak = levels[4].node_ids[0].clone();
        let has_weak = |c: &RepertoireNode| {
            let mut ids = Vec::new();
            c.collect_player_node_ids(color, &mut ids);
            ids.contains(&weak)
        };
        let mut sets = Vec::new();
        candidate_sets(&rep.roots, &mut sets);
        let after_c4: &[RepertoireNode] = sets
            .into_iter()
            .find(|set| {
                set.iter().filter(|c| holds(c, focus)).count() >= 2 && set.iter().any(|c| has_weak(c) && !holds(c, focus))
            })
            .expect("a branching position with level-6 moves in two branches and the weak move in a third");
        let focus_branches = after_c4.iter().filter(|c| holds(c, focus)).count();

        // Levels 1-5 mastered, then one level-5 move is missed (that level has 17 moves, so it
        // stays complete and level 6 stays unlocked). That weak earlier branch is not level 6.
        let mut p = mastered_through(&levels, 5);
        p.record_failure(&weak);
        assert!(is_level_unlocked_in(&levels, focus, &p));
        let weak_branch = after_c4.iter().position(|c| has_weak(c)).unwrap();
        let mut seen = HashSet::new();
        for roll in 0..600u32 {
            let i = choose_focused_branch(after_c4, color, &levels, focus, &p, roll).unwrap();
            assert!(holds(&after_c4[i], focus), "chose ...{} without an open level-6 move", after_c4[i].san);
            seen.insert(i);
        }
        assert_eq!(seen.len(), focus_branches, "every branch with open level-6 moves comes up");
        assert!(!holds(&after_c4[weak_branch], focus));

        // Review: level 6 fully mastered, the earlier move still weak. The focused chooser stays
        // on branches holding level-6 moves; the plain one (active level done) chases the weak move.
        let mut review = mastered_through(&levels, 6);
        review.record_failure(&weak);
        assert!(is_level_unlocked_in(&levels, focus, &review));
        assert!(levels[focus].is_full(&review));
        let mut seen = HashSet::new();
        for roll in 0..600u32 {
            let i = choose_focused_branch(after_c4, color, &levels, focus, &review, roll).unwrap();
            assert!(holds(&after_c4[i], focus), "review chose ...{} without a level-6 move", after_c4[i].san);
            seen.insert(i);
            let j = choose_opponent_branch(after_c4, color, &levels, focus, &review, roll).unwrap();
            assert_eq!(j, weak_branch, "the plain chooser goes back to the weak earlier move");
        }
        assert_eq!(seen.len(), focus_branches, "review rotates over the level's branches");

        // No move of the chosen level in any branch: falls back to the plain chooser.
        assert!(choose_focused_branch(after_c4, color, &levels, 0, &Progress::default(), 7).is_some());
        assert_eq!(choose_focused_branch(&[], color, &levels, 0, &Progress::default(), 7), None);
    }

    #[test]
    fn test_level_counts_and_full_detection() {
        let color = Color::White;
        let levels = levels_for_color(color);
        let lvl = &levels[0];
        let total = lvl.total_nodes();
        assert!(total > 2);
        let mut p = Progress::default();
        assert_eq!(level_counts_text(lvl, &p), format!("0 of {total} moves mastered"));
        assert_eq!(level_left_text(lvl, &p), format!("{total} left to 100%"));
        assert!(!lvl.is_full(&p));

        // Master all but the last move: complete (>= 90% when big enough) but not full.
        let before = {
            for id in &lvl.node_ids[..total - 1] {
                for _ in 0..MASTERY_STREAK {
                    p.record_success(id);
                }
            }
            p.clone()
        };
        assert_eq!(lvl.mastered_count(&before), total - 1);
        assert_eq!(lvl.left_to_full(&before), 1);
        assert_eq!(level_counts_text(lvl, &before), format!("{} of {total} moves mastered", total - 1));
        assert_eq!(level_left_text(lvl, &before), "1 left to 100%");

        let last = lvl.node_ids[total - 1].clone();
        let mut after = before.clone();
        for _ in 0..MASTERY_STREAK {
            after.record_success(&last);
        }
        assert!(lvl.is_full(&after));
        assert_eq!(level_left_text(lvl, &after), "100% mastered");
        assert!(level_just_full(&levels, 0, &last, &before, &after));
        assert!(!level_just_full(&levels, 0, &last, &after, &after), "already full before the move");
        assert!(!level_just_full(&levels, 1, &last, &before, &after), "a move of another level never fires it");

        // Every level reports counts that add up, and DrillMode::Continue is not focused.
        for l in &levels {
            assert_eq!(l.mastered_count(&Progress::default()) + l.left_to_full(&Progress::default()), l.total_nodes());
        }
        assert!(!DrillMode::Continue.is_focused());
        assert!(DrillMode::Level.is_focused() && DrillMode::Finish.is_focused());
        assert!(LOCKED_LEVEL_NOTE.contains("Random pool"));
    }

    /// Round 6 blocker: a locked level neither credits nor penalises. A correct move on a
    /// mastered or half-learned node of a re-locked level keeps its streak and missed flag, and so
    /// do a hint and a miss there. Only the accuracy counters move on a correct move.
    #[test]
    fn test_locked_level_neither_credits_nor_penalises() {
        for color in [Color::White, Color::Black] {
            let levels = levels_for_color(color);
            // Levels 1 and 2 mastered, then level 1 re-locks level 2 (every level-1 move hinted).
            let mut p = mastered_through(&levels, 2);
            for id in &levels[0].node_ids {
                p.record_hint(id);
            }
            assert!(!is_level_unlocked_in(&levels, 1, &p));
            let mastered = levels[1].node_ids[0].clone();
            let half = levels[1].node_ids[1].clone();
            p.nodes.get_mut(&half).unwrap().streak = 1;
            assert!(p.is_mastered(&mastered));
            assert!(!is_node_creditable_in(&levels, &mastered, &p));

            let before = p.clone();
            let mut a = Attempt::default();
            a.correct_gated(&mut p, &mastered, false);
            a.correct_gated(&mut p, &half, false);
            for id in [&mastered, &half] {
                let (b, n) = (&before.nodes[id], &p.nodes[id]);
                assert_eq!(n.streak, b.streak, "{id}: a correct move in a locked level moved the streak");
                assert_eq!(n.last_missed, b.last_missed, "{id}: missed flag changed");
                assert_eq!(n.hint_count, b.hint_count);
                assert_eq!(n.total_attempts, b.total_attempts + 1);
                assert_eq!(n.correct_attempts, b.correct_attempts + 1);
                assert!(n.correct_attempts <= n.total_attempts);
            }
            assert!(p.is_mastered(&mastered));
            assert_eq!(p.streak(&half), 1);

            // A hint and a miss in a locked level change nothing at all, and the attempt is
            // still flagged assisted (the move gets no credit when it is finally played).
            let before = p.clone();
            a.hint_gated(&mut p, &mastered, false);
            assert!(a.is_assisted());
            a.wrong_gated(&mut p, &mastered, false);
            assert_eq!(p, before, "a hint or miss in a locked level changed the progress");
            a.correct_gated(&mut p, &mastered, false);
            assert!(!a.is_assisted(), "the attempt resets after the correct move");
            assert_eq!(p.streak(&mastered), before.streak(&mastered));

            // The same correct move in an UNLOCKED level does credit (control).
            let mut q = mastered_through(&levels, 1);
            let n0 = levels[1].node_ids[0].clone();
            let mut a = Attempt::default();
            let creditable = is_node_creditable_in(&levels, &n0, &q);
            a.correct_gated(&mut q, &n0, creditable);
            assert_eq!(q.streak(&n0), 1);
        }
    }

    /// Round 6 (owner decision, round 4): a hint on a mastered node resets it, the hint button
    /// path goes through `Attempt::hint_gated(.., true)`.
    #[test]
    fn test_hint_on_a_mastered_node_resets_its_streak_through_attempt() {
        let levels = levels_for_color(Color::White);
        let mut p = mastered_through(&levels, 1);
        let id = levels[0].node_ids[0].clone();
        assert!(p.is_mastered(&id));
        let mut a = Attempt::default();
        let creditable = is_node_creditable_in(&levels, &id, &p);
        a.hint_gated(&mut p, &id, creditable);
        assert_eq!(p.streak(&id), 0);
        assert!(p.nodes[&id].last_missed);
        assert_eq!(p.nodes[&id].hint_count, 1);
    }

    /// Round 6: the "Level N complete" banner fires only for a move of that level, and only when
    /// that level flips from incomplete to complete (and is unlocked).
    #[test]
    fn test_level_just_completed_only_for_the_level_being_drilled() {
        for color in [Color::White, Color::Black] {
            let levels = levels_for_color(color);

            // Level 2 (idx 1) is fully mastered, but level 1 is knocked just below 90%, so
            // level 2 is locked.
            let mut before = mastered_through(&levels, 2);
            let mut hinted = Vec::new();
            for id in &levels[0].node_ids {
                before.record_hint(id);
                hinted.push(id.clone());
                if !levels[0].is_complete(&before) {
                    break;
                }
            }
            assert!(!levels[0].is_complete(&before));
            assert!(levels[1].is_complete(&before));
            assert!(!is_level_unlocked_in(&levels, 1, &before));

            // Re-master the hinted level-1 moves one answer at a time. The banner fires exactly
            // once, for level 1 itself; it never fires for level 2, although level 2 flips from
            // locked to unlocked on that very move.
            let mut cur = before.clone();
            let (mut level1_fired, mut level2_fired) = (0, 0);
            for id in &hinted {
                for _ in 0..MASTERY_STREAK {
                    let prev = cur.clone();
                    cur.record_success(id);
                    level1_fired += usize::from(level_just_completed(&levels, 0, id, &prev, &cur));
                    level2_fired += usize::from(level_just_completed(&levels, 1, id, &prev, &cur));
                }
            }
            assert_eq!(level1_fired, 1, "{:?}: level 1 banner", color);
            assert_eq!(level2_fired, 0, "{:?}: level 2 banner fired on a level-1 move", color);
            assert!(is_level_unlocked_in(&levels, 1, &cur));

            // Already complete before the move: no banner again.
            assert!(!level_just_completed(&levels, 0, &hinted[0], &cur, &cur));
            // A move of a locked level never fires, even if its level is complete.
            assert!(!level_just_completed(&levels, 1, &levels[1].node_ids[0], &Progress::default(), &before));
        }
    }

    // ── Round 3 ─────────────────────────────────────────────────────────────

    /// `expected_player_node` takes `children.first()`: pin that the choice is never ambiguous.
    /// After every opponent move the repertoire holds at most ONE player reply, and it has the
    /// player's colour; the White repertoire starts with exactly one root (1.d4).
    #[test]
    fn test_every_position_has_at_most_one_player_reply() {
        fn check(node: &RepertoireNode, player: Color, opponent_nodes: &mut usize) {
            if node.color == player {
                // The player's own move is followed by opponent branches only.
                assert!(node.children.iter().all(|c| c.color != player), "{}", node.id);
            } else {
                *opponent_nodes += 1;
                assert!(node.children.len() <= 1, "{} has {} player replies", node.id, node.children.len());
                assert!(node.children.iter().all(|c| c.color == player), "{}", node.id);
            }
            for c in &node.children {
                check(c, player, opponent_nodes);
            }
        }
        for color in [Color::White, Color::Black] {
            let rep = repertoire_for_color(color);
            if color == Color::White {
                assert_eq!(rep.roots.len(), 1, "White has exactly one first move");
                assert!(expected_player_node(&rep, None).is_some());
            } else {
                assert!(expected_player_node(&rep, None).is_none(), "White moves first against Black");
            }
            let mut opponent_nodes = 0;
            for root in &rep.roots {
                check(root, color, &mut opponent_nodes);
            }
            assert!(opponent_nodes > 0);
            println!("{:?}: {} opponent nodes, each with at most one player reply", color, opponent_nodes);
        }
    }

    /// The accuracy counters stay consistent on every hint / miss / correct path:
    /// correct_attempts <= total_attempts, and total_attempts counts every try.
    #[test]
    fn test_accuracy_counters_are_consistent() {
        let id = "w:d4";
        let mut p = Progress::default();

        // Clean correct move.
        let mut a = Attempt::default();
        a.correct(&mut p, id);
        let s = p.nodes[id].clone();
        assert_eq!((s.total_attempts, s.correct_attempts, s.hint_count), (1, 1, 0));

        // Miss, miss, then the correct move: only the first miss counts, so 2 more tries
        // (the miss and the correct move), 1 more correct, no mastery credit.
        let mut a = Attempt::default();
        a.wrong(&mut p, id);
        a.wrong(&mut p, id);
        a.correct(&mut p, id);
        let s = p.nodes[id].clone();
        assert_eq!((s.total_attempts, s.correct_attempts), (3, 2));
        assert_eq!(s.streak, 0);

        // Hint, then the correct move: 2 more tries, 1 more correct move.
        let mut a = Attempt::default();
        a.hint(&mut p, id);
        a.correct(&mut p, id);
        let s = p.nodes[id].clone();
        assert_eq!((s.total_attempts, s.correct_attempts, s.hint_count), (5, 3, 1));
        assert!(s.correct_attempts <= s.total_attempts);
        assert_eq!(s.streak, 0);
    }

    /// Only the first assist of an attempt is recorded: a second Hint press, or a Hint after a
    /// miss that already showed the hint, must not add tries or hints.
    #[test]
    fn test_only_the_first_hint_per_attempt_counts() {
        let id = "w:d4";
        let mut p = Progress::default();

        let mut a = Attempt::default();
        a.hint(&mut p, id);
        a.hint(&mut p, id);
        a.hint(&mut p, id);
        let s = p.nodes[id].clone();
        assert_eq!((s.total_attempts, s.hint_count), (1, 1));
        assert!(a.is_assisted());

        // A miss already shows the hint: a following Hint press adds nothing.
        let mut p = Progress::default();
        let mut a = Attempt::default();
        a.wrong(&mut p, id);
        a.hint(&mut p, id);
        let s = p.nodes[id].clone();
        assert_eq!((s.total_attempts, s.hint_count), (1, 0));

        // The next attempt (after the correct move) counts its first hint again.
        a.correct(&mut p, id);
        a.hint(&mut p, id);
        assert_eq!(p.nodes[id].hint_count, 1);
    }

    /// The same rule for misses: a miss after a hint, and repeated misses, add no extra tries.
    #[test]
    fn test_only_the_first_miss_per_attempt_counts() {
        let id = "w:d4";

        // Hint, then a wrong move: one attempt, one try (the hint).
        let mut p = Progress::default();
        let mut a = Attempt::default();
        a.hint(&mut p, id);
        a.wrong(&mut p, id);
        a.wrong(&mut p, id);
        let s = p.nodes[id].clone();
        assert_eq!((s.total_attempts, s.hint_count), (1, 1));
        assert!(a.is_assisted());

        // Repeated misses on a fresh attempt: one try, and the node stays flagged as missed.
        let mut p = Progress::default();
        let mut a = Attempt::default();
        a.wrong(&mut p, id);
        a.wrong(&mut p, id);
        a.wrong(&mut p, id);
        let s = p.nodes[id].clone();
        assert_eq!(s.total_attempts, 1);
        assert!(s.last_missed);
        assert_eq!(s.streak, 0);

        // The next attempt (after the correct move) counts its first miss again.
        a.correct(&mut p, id);
        a.wrong(&mut p, id);
        assert_eq!(p.nodes[id].total_attempts, 3);
    }

    #[test]
    fn test_no_player_move_message_says_what_to_do_next() {
        let msg = no_player_move_message();
        assert!(msg.contains("this line ends"));
        assert!(msg.contains(FREE_PRACTICE_POINTER));
    }

    /// The off-book messages name the opponent move and say what to do next.
    #[test]
    fn test_off_book_messages_and_note() {
        let msg = off_book_message("White", "d4");
        assert!(msg.contains("White played d4"));
        assert!(msg.contains("Pick this opening in Free practice to play past the book."));
        assert!(off_book_after_player_move().contains(FREE_PRACTICE_POINTER));
        assert!(!msg.contains("Your priorities") && !msg.contains("Browse by what you face"));
        assert!(ONE_REPLY_NOTE.starts_with("One reply per position."));
        assert!(ONE_REPLY_NOTE.contains("Grunfeld"));
        assert!(ONE_REPLY_NOTE.contains("Benko"));
        assert!(ONE_REPLY_NOTE.contains("free practice"));
    }

    /// Level blurbs: the Semi-Slav is not "low-theory" (the Meran is heavily analysed).
    #[test]
    fn test_level_blurbs_do_not_call_the_semi_slav_low_theory() {
        let levels = queens_gambit_levels();
        for l in &levels {
            assert!(!l.description.to_lowercase().contains("low-theory"), "{}", l.title);
        }
        assert!(levels[3].description.contains("Meran"));
        assert!(levels[3].description.contains("Semi-Slav"));
        // Level 5 lists exactly the four 2nd-move side lines it contains.
        for name in ["Albin", "Symmetrical", "Baltic", "Chigorin"] {
            assert!(levels[4].description.contains(name), "{name}");
        }
    }

    /// Owner decision (round 4): a hint or miss on a mastered move resets it, so percent and
    /// level unlocks can drop. The UI says so near the progress bar (`HINT_RESETS_NOTE`).
    #[test]
    fn test_hint_or_miss_on_a_mastered_move_resets_it_and_can_relock() {
        for color in [Color::White, Color::Black] {
            let levels = levels_for_color(color);
            let mut p = mastered_through(&levels, 1);
            assert!(levels[0].is_complete(&p));
            assert!(is_level_unlocked(color, 1, &p));
            assert!(current_active_level(color, &p) >= 1);
            let overall_before = overall_percentage(color, &p);

            // One hint on one mastered move: that move is no longer mastered.
            let first = &levels[0].node_ids[0];
            assert!(p.is_mastered(first));
            p.record_hint(first);
            assert_eq!(p.streak(first), 0);
            assert!(!p.is_mastered(first));
            assert!(overall_percentage(color, &p) < overall_before);

            // A miss does the same on another mastered move.
            let second = &levels[0].node_ids[1];
            p.record_failure(second);
            assert_eq!(p.streak(second), 0);

            // Hint every move of level 1: it is no longer complete, level 2 locks again and the
            // active level drops back to 1.
            for id in &levels[0].node_ids {
                p.record_hint(id);
            }
            assert_eq!(levels[0].percentage(&p), 0);
            assert!(!levels[0].is_complete(&p));
            assert!(!is_level_unlocked(color, 1, &p));
            assert_eq!(current_active_level(color, &p), 0);
        }
    }

    /// The "a hint resets that move" note is worded as the owner asked.
    #[test]
    fn test_hint_resets_note_wording() {
        assert!(HINT_RESETS_NOTE.starts_with("A hint resets that move"));
    }

    /// Level unlocking is transitive: every earlier level must be complete.
    /// If an earlier level drops below 90%, all subsequent levels re-lock consistently,
    /// and a locked level can never credit or unlock the next level.
    #[test]
    fn test_level_unlocking_is_transitive_across_the_whole_chain() {
        for color in [Color::White, Color::Black] {
            let levels = levels_for_color(color);
            if levels.len() < 3 {
                continue;
            }

            // Master level 1 and level 2 -> level 3 is unlocked
            let mut p = mastered_through(&levels, 2);
            assert!(levels[0].is_complete(&p));
            assert!(levels[1].is_complete(&p));
            assert!(is_level_unlocked(color, 0, &p));
            assert!(is_level_unlocked(color, 1, &p));
            assert!(is_level_unlocked(color, 2, &p));

            // Hint a move in level 1: level 1 drops below 90%
            let lvl1_node = &levels[0].node_ids[0];
            p.record_hint(lvl1_node);
            assert!(!levels[0].is_complete(&p));

            // Both level 2 and level 3 must now be locked!
            assert!(!is_level_unlocked(color, 1, &p), "Level 2 should be locked when Level 1 is incomplete");
            assert!(!is_level_unlocked(color, 2, &p), "Level 3 should be locked when Level 1 is incomplete");

            // Level 2 nodes are not creditable while Level 2 is locked
            let lvl2_node = &levels[1].node_ids[0];
            assert!(!is_node_creditable(color, lvl2_node, &p));

            // Level 1 nodes ARE creditable (Level 1 is index 0, always unlocked)
            assert!(is_node_creditable(color, lvl1_node, &p));

            // Re-master level 1
            for _ in 0..MASTERY_STREAK {
                p.record_success(lvl1_node);
            }
            assert!(levels[0].is_complete(&p));

            // Now level 2 and level 3 are unlocked again (since level 2 was already complete)
            assert!(is_level_unlocked(color, 1, &p));
            assert!(is_level_unlocked(color, 2, &p));
            assert!(is_node_creditable(color, lvl2_node, &p));
        }
    }


    #[test]
    fn export_contexts_never_spoil_the_drill_and_study_shows_the_book_move() {
        use crate::export::{export_text, json_block};
        for color in [Color::White, Color::Black] {
            let rep = repertoire_for_color(color);
            let lines = extract_lines(&rep);
            let line = &lines[0];
            // Drill at every point of the first line: no bookMoves, no explanation text.
            for k in 0..=line.nodes.len() {
                let id = (k > 0).then(|| line.nodes[k - 1].id.as_str());
                let t = export_text(&drill_export_ctx(color, id));
                let j: serde_json::Value = serde_json::from_str(json_block(&t).unwrap()).unwrap();
                assert!(j.get("bookMoves").is_none(), "drill leaked bookMoves");
                for n in &line.nodes {
                    assert!(!t.contains(n.because) || n.because.is_empty());
                    assert!(!t.contains(n.what_trying) || n.what_trying.is_empty());
                }
                assert_eq!(j["moves"].as_array().unwrap().len(), k);
            }
            // A finished line settles on its own ID and hash.
            let last = line.nodes.last().unwrap().id.as_str();
            let t = export_text(&drill_export_ctx(color, Some(last)));
            assert!(t.contains(&format!("({}, #{})", line.id(color), line.hash(color))), "{t}");
            // Study: the next book move is included; at the end there is none.
            let t = export_text(&study_export_ctx(color, line, 0));
            let j: serde_json::Value = serde_json::from_str(json_block(&t).unwrap()).unwrap();
            assert_eq!(j["bookMoves"][0], node_uci(&line.nodes[0]));
            let t = export_text(&study_export_ctx(color, line, line.nodes.len()));
            let j: serde_json::Value = serde_json::from_str(json_block(&t).unwrap()).unwrap();
            assert_eq!(j["bookMoves"].as_array().unwrap().len(), 0);
            // Pool: no book move, line id and hash present.
            let t = export_text(&pool_export_ctx(color, &line.nodes, 2));
            let j: serde_json::Value = serde_json::from_str(json_block(&t).unwrap()).unwrap();
            assert!(j.get("bookMoves").is_none());
            assert_eq!(j["lineId"], line.id(color));
            assert_eq!(j["moves"].as_array().unwrap().len(), 2);
            assert_eq!(j["playerColor"], if color == Color::White { "white" } else { "black" });
        }
    }
}
