//! # trainer.rs — Repertoire Trainer Engine & Spaced Repetition Logic
//!
//! Pure business logic for repertoire training:
//! - Level chunking and gating
//! - Spaced-repetition mastery tracking (3 consecutive correct without hints = mastered)
//! - Progress calculations (per-node, per-level, overall)
//! - Session generator prioritizing unmastered nodes
//! - Persistence wrapper around `'simple-chess.progress.v1'` in localStorage
//!
//! No UI imports. Unit-tested natively.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use shakmaty::Color;

use crate::repertoire::{modern_defense_repertoire, queens_gambit_repertoire, Repertoire, RepertoireNode};

/// Number of consecutive correct answers without hints required to master a move.
pub const MASTERY_STREAK: u32 = 3;

/// Percentage of mastered nodes required to unlock the next level (90%).
pub const LEVEL_UNLOCK_PERCENT: u32 = 90;

/// LocalStorage key for progress persistence.
pub const PROGRESS_STORAGE_KEY: &str = "simple-chess.progress.v1";

/// Mastery and attempt statistics for a single player-move node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct NodeStats {
    /// Consecutive correct moves without hints.
    pub streak: u32,
    /// Total attempts at this node.
    pub total_attempts: u32,
    /// Total correct moves at this node.
    pub correct_attempts: u32,
    /// Number of times a hint was requested.
    pub hint_count: u32,
    /// Whether the last attempt was a mistake or used a hint.
    pub last_missed: bool,
}

/// The player's overall training progress across all repertoires.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Progress {
    /// Stats keyed by `RepertoireNode::id`.
    pub nodes: HashMap<String, NodeStats>,
    /// Currently selected level index for White (0-based).
    pub active_level_white: usize,
    /// Currently selected level index for Black (0-based).
    pub active_level_black: usize,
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

    /// Serializes to a JSON string.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Deserializes from a JSON string, safely returning default on corrupt data.
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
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
}

/// Returns the levels defined for Queen's Gambit (White).
pub fn queens_gambit_levels() -> Vec<Level> {
    let rep = queens_gambit_repertoire();
    let all_ids = rep.player_node_ids();

    // 1. QGD Core (1.d4, 2.c4, 3.Nc3, 4.cxd5, 5.Bg5)
    let lvl1_ids = all_ids
        .iter()
        .filter(|id| {
            id == &"w:d4"
                || id == &"w:d4_d5_c4"
                || (id.starts_with("w:d4_d5_c4_e6")
                    && !id.contains("_Be7_e3"))
        })
        .cloned()
        .collect();

    // 2. QGD Deep (6.e3, 7.Bd3, 8.Qc2, 9.Nge2, 10.O-O)
    let lvl2_ids = all_ids
        .iter()
        .filter(|id| {
            id.starts_with("w:d4_d5_c4_e6")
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
        })
        .cloned()
        .collect();

    // 6. Move 1 Deviations (Indian, Dutch, Benoni, Modern, 1...e6)
    let lvl6_ids = all_ids
        .iter()
        .filter(|id| {
            id.starts_with("w:d4_Nf6")
                || id.starts_with("w:d4_f5")
                || id.starts_with("w:d4_c5")
                || id.starts_with("w:d4_g6")
                || (id.starts_with("w:d4_e6") && !id.contains("_d5_c4_e6"))
        })
        .cloned()
        .collect();

    vec![
        Level {
            index: 0,
            title: "Level 1: QGD Core Fundamentals",
            description: "Learn the core Queen's Gambit opening structure: 1.d4, 2.c4, Nc3, cxd5, and Bg5 against 1...d5.",
            node_ids: lvl1_ids,
        },
        Level {
            index: 1,
            title: "Level 2: QGD Main Line Depth",
            description: "Deepen your QGD understanding: e3, Bd3, Qc2, Nge2, and castling in the Carlsbad structure.",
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
            description: "Solid, low-theory plan against 2...c6: Nf3, Nc3, a4 preventing ...b5, e3 and Bxc4.",
            node_ids: lvl4_ids,
        },
        Level {
            index: 4,
            title: "Level 5: Countergambits & Side Lines",
            description: "Direct answers to the Albin Countergambit (2...e5), Symmetrical (2...c5), Baltic (2...Bf5), and Chigorin (2...Nc6).",
            node_ids: lvl5_ids,
        },
        Level {
            index: 5,
            title: "Level 6: Move 1 Deviations",
            description: "Standard Queen's Pawn setups against 1...Nf6 (Indian), 1...f5 (Dutch), 1...c5 (Benoni), and 1...g6.",
            node_ids: lvl6_ids,
        },
    ]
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

    // 2. Austrian & Classical vs 1.e4 (6...Na6 vs Austrian, 4...a6, 5...b5, 6...Bb7 vs Classical)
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
        .filter(|id| {
            id.starts_with("w:e4_g6_d4_Bg7_Nc3_d6_Be3")
                || id.starts_with("w:e4_g6_d4_Bg7_Nc3_d6_Bc4")
                || id.starts_with("w:e4_g6_d4_Bg7_Nc3_d6_g3")
        })
        .cloned()
        .collect();

    // 4. Positional White Setups vs 1.e4 (3.Nf3, 3.c4 Maróczy, 3.c3, 3.f4, 2.c4, 2.Nf3, 2.Bc4)
    let lvl4_ids = all_ids
        .iter()
        .filter(|id| {
            id.starts_with("w:e4_g6_d4_Bg7_Nf3")
                || id.starts_with("w:e4_g6_d4_Bg7_c4")
                || id.starts_with("w:e4_g6_d4_Bg7_c3")
                || id.starts_with("w:e4_g6_d4_Bg7_f4")
                || (id.starts_with("w:e4_g6_c4") && !id.starts_with("w:e4_g6_d4"))
                || (id.starts_with("w:e4_g6_Nf3") && !id.starts_with("w:e4_g6_d4"))
                || (id.starts_with("w:e4_g6_Bc4") && !id.starts_with("w:e4_g6_d4"))
        })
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
        .filter(|id| id.starts_with("w:c4_g6") || id.starts_with("w:Nf3_g6"))
        .cloned()
        .collect();

    vec![
        Level {
            index: 0,
            title: "Level 1: Modern vs 1.e4 Core",
            description: "Master the fundamental ...g6, ...Bg7, and ...d6 setup and kingside castling against White's center.",
            node_ids: lvl1_ids,
        },
        Level {
            index: 1,
            title: "Level 2: Austrian & Classical Attacks",
            description: "Handle White's sharp 4.f4 Austrian Attack with ...Na6 and the solid 4.Nf3 Classical with queenside expansion.",
            node_ids: lvl2_ids,
        },
        Level {
            index: 2,
            title: "Level 3: 150 Attack & Aggressive Setups",
            description: "Counter White's 4.Be3 150 Attack with ...a6 and ...b5 queenside storm; handle 4.Bc4 and 4.g3.",
            node_ids: lvl3_ids,
        },
        Level {
            index: 3,
            title: "Level 4: Positional White Lines",
            description: "Precise counterplay against White's Maróczy Bind (3.c4), solid c3 systems, and 2nd move deviations.",
            node_ids: lvl4_ids,
        },
        Level {
            index: 4,
            title: "Level 5: Modern Defense vs 1.d4",
            description: "Defend against 1.d4 with ...g6, ...Bg7, and the central ...e5 counter-strike; handle London System setups.",
            node_ids: lvl5_ids,
        },
        Level {
            index: 5,
            title: "Level 6: Flank Openings (1.c4 and 1.Nf3)",
            description: "Universal Modern Defense setups against the English Opening (1.c4) and Réti Opening (1.Nf3).",
            node_ids: lvl6_ids,
        },
    ]
}

/// Returns the levels for the given colour.
pub fn levels_for_color(color: Color) -> Vec<Level> {
    match color {
        Color::White => queens_gambit_levels(),
        Color::Black => modern_defense_levels(),
    }
}

/// Checks whether level `level_idx` is unlocked under the current progress.
pub fn is_level_unlocked(color: Color, level_idx: usize, progress: &Progress) -> bool {
    if level_idx == 0 {
        return true;
    }
    let levels = levels_for_color(color);
    if level_idx >= levels.len() {
        return false;
    }
    levels[level_idx - 1].is_complete(progress)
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

// ── Lines & Study Traversal ─────────────────────────────────────────────────

/// A full linear variation from start position to leaf node.
#[derive(Clone, Debug, PartialEq)]
pub struct RepertoireLine {
    /// Repertoire nodes along this line, in sequential order.
    pub nodes: Vec<RepertoireNode>,
}

impl RepertoireLine {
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

/// Recursively extracts all linear variations from a repertoire tree.
pub fn extract_lines(rep: &Repertoire) -> Vec<RepertoireLine> {
    let mut lines = Vec::new();
    for root in &rep.roots {
        let mut current_path = Vec::new();
        collect_lines_recursive(root, &mut current_path, &mut lines);
    }
    lines
}

fn collect_lines_recursive(
    node: &RepertoireNode,
    current_path: &mut Vec<RepertoireNode>,
    lines: &mut Vec<RepertoireLine>,
) {
    current_path.push(node.clone());
    if node.children.is_empty() {
        lines.push(RepertoireLine {
            nodes: current_path.clone(),
        });
    } else {
        for child in &node.children {
            collect_lines_recursive(child, current_path, lines);
        }
    }
    current_path.pop();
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

#[cfg(target_arch = "wasm32")]
pub fn save_progress(p: &Progress) {
    use gloo_storage::{LocalStorage, Storage};
    let _ = LocalStorage::set(PROGRESS_STORAGE_KEY, p);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_progress(_p: &Progress) {}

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
        p.active_level_white = 2;

        let json = p.to_json();
        let restored = Progress::from_json(&json);
        assert_eq!(p, restored);

        // Corrupt json safely returns default
        let corrupt = Progress::from_json("not valid json");
        assert_eq!(corrupt, Progress::default());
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
