//! # pool.rs — "Random pool" practice mode (pure logic, no UI)
//!
//! A free quiz over the player-move positions of the repertoires. A random sample of N positions
//! forms the pool. Each turn one position from the pool is asked. A position leaves the pool once
//! it was answered correctly `POOL_STREAK` times IN A ROW with no wrong answer or hint in between.
//! A wrong answer or a hint resets that position's streak to 0 (it stays in the pool).
//!
//! This mode never touches the Learn progress (`trainer::Progress`): the state lives in memory.
//!
//! All randomness comes from an injected `rng(n) -> index in 0..n`, so tests are deterministic.

use shakmaty::Color;

use crate::repertoire::repertoire_for_color;

/// Correct answers in a row (no miss, no hint) that remove a position from the pool.
pub const POOL_STREAK: u32 = 3;
/// Size presets offered next to the number input (plus "All").
pub const SIZE_PRESETS: [usize; 4] = [5, 10, 20, 50];

/// Which repertoire(s) the pool is drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    White,
    Black,
    Both,
}

impl Side {
    pub fn label(self) -> &'static str {
        match self {
            Side::White => "White",
            Side::Black => "Black",
            Side::Both => "Both",
        }
    }

    fn colors(self) -> &'static [Color] {
        match self {
            Side::White => &[Color::White],
            Side::Black => &[Color::Black],
            Side::Both => &[Color::White, Color::Black],
        }
    }
}

/// One position of the collection: the player-move node of a repertoire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolItem {
    pub color: Color,
    pub node_id: String,
}

/// Every player-move position of the chosen side(s), locked levels included
/// (this mode is a free quiz, not gated by levels).
pub fn collection(side: Side) -> Vec<PoolItem> {
    let mut items = Vec::new();
    for &color in side.colors() {
        for id in repertoire_for_color(color).player_node_ids() {
            items.push(PoolItem { color, node_id: id });
        }
    }
    items
}

/// The pool size actually used: at least 1, at most `available` (0 when nothing is available).
pub fn clamp_size(requested: usize, available: usize) -> usize {
    if available == 0 {
        0
    } else {
        requested.clamp(1, available)
    }
}

/// A random sample of `n` items (clamped) WITHOUT replacement: a partial Fisher-Yates shuffle.
pub fn sample(items: &[PoolItem], n: usize, rng: &mut dyn FnMut(usize) -> usize) -> Vec<PoolItem> {
    let n = clamp_size(n, items.len());
    let mut pool: Vec<PoolItem> = items.to_vec();
    for i in 0..n {
        let j = i + rng(pool.len() - i).min(pool.len() - i - 1);
        pool.swap(i, j);
    }
    pool.truncate(n);
    pool
}

/// A pooled position and what happened to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub item: PoolItem,
    /// Correct answers in a row (0..POOL_STREAK).
    pub streak: u32,
    /// Times this position was asked (counted when it is shown).
    pub asked: u32,
    /// Times a wrong move or a hint cost the streak.
    pub misses: u32,
    /// True once removed from the pool.
    pub done: bool,
}

/// What an answer did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerResult {
    /// Correct, streak went up.
    Credited,
    /// Correct, and that was the last one needed: the position left the pool.
    Removed,
    /// Correct, but a wrong move or hint came first on this question: no credit.
    Uncredited,
}

/// The running session: the pool, the question being asked and the counters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pool {
    entries: Vec<Entry>,
    /// Index into `entries` of the question being asked.
    current: Option<usize>,
    /// The last question asked (never repeated immediately unless it is the only one left).
    last: Option<usize>,
    /// A wrong move or hint already happened on the current question.
    assisted: bool,
    /// Questions answered right on the first try.
    pub correct: u32,
    /// Questions that had a wrong move or a hint.
    pub wrong: u32,
}

impl Pool {
    /// A new pool from an already drawn sample.
    pub fn new(items: Vec<PoolItem>) -> Self {
        Pool {
            entries: items
                .into_iter()
                .map(|item| Entry { item, streak: 0, asked: 0, misses: 0, done: false })
                .collect(),
            current: None,
            last: None,
            assisted: false,
            correct: 0,
            wrong: 0,
        }
    }

    /// Draws a sample of `n` from `items` and builds the pool.
    pub fn draw(items: &[PoolItem], n: usize, rng: &mut dyn FnMut(usize) -> usize) -> Self {
        Pool::new(sample(items, n, rng))
    }

    /// Positions the pool started with.
    pub fn size(&self) -> usize {
        self.entries.len()
    }

    /// Positions still in the pool.
    pub fn left(&self) -> usize {
        self.entries.iter().filter(|e| !e.done).count()
    }

    /// True when the pool is empty (also for a pool built from nothing).
    pub fn is_finished(&self) -> bool {
        self.left() == 0
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The question being asked, if any.
    pub fn current(&self) -> Option<&Entry> {
        self.current.map(|i| &self.entries[i])
    }

    /// Streak (0..POOL_STREAK) of the question being asked.
    pub fn current_streak(&self) -> u32 {
        self.current().map_or(0, |e| e.streak)
    }

    /// Picks the next question: random among the positions left, never the previous one unless
    /// it is the only one left. `None` when the pool is empty.
    pub fn next(&mut self, rng: &mut dyn FnMut(usize) -> usize) -> Option<&Entry> {
        let left: Vec<usize> = (0..self.entries.len()).filter(|&i| !self.entries[i].done).collect();
        if left.is_empty() {
            self.current = None;
            return None;
        }
        let candidates: Vec<usize> = if left.len() > 1 {
            left.iter().copied().filter(|&i| Some(i) != self.last).collect()
        } else {
            left
        };
        let pick = candidates[rng(candidates.len()).min(candidates.len() - 1)];
        self.current = Some(pick);
        self.last = Some(pick);
        self.assisted = false;
        self.entries[pick].asked += 1;
        Some(&self.entries[pick])
    }

    /// A wrong move on the current question: the streak goes back to 0 (the position stays in the
    /// pool) and the correct move that follows earns nothing. Counts one miss per question.
    pub fn answer_wrong(&mut self) {
        self.lose_streak();
    }

    /// A hint on the current question: same effect as a wrong move.
    pub fn use_hint(&mut self) {
        self.lose_streak();
    }

    fn lose_streak(&mut self) {
        let Some(i) = self.current else { return };
        self.entries[i].streak = 0;
        if !self.assisted {
            self.assisted = true;
            self.entries[i].misses += 1;
            self.wrong += 1;
        }
    }

    /// The correct move was played on the current question.
    pub fn answer_correct(&mut self) -> Option<AnswerResult> {
        let i = self.current?;
        if self.assisted {
            return Some(AnswerResult::Uncredited);
        }
        self.correct += 1;
        let e = &mut self.entries[i];
        e.streak += 1;
        if e.streak >= POOL_STREAK {
            e.done = true;
            Some(AnswerResult::Removed)
        } else {
            Some(AnswerResult::Credited)
        }
    }

    /// Total questions asked.
    pub fn total_asked(&self) -> u32 {
        self.entries.iter().map(|e| e.asked).sum()
    }

    /// Share of questions answered right on the first try, in whole percent (0 when none).
    pub fn accuracy_percent(&self) -> u32 {
        let total = self.correct + self.wrong;
        if total == 0 {
            0
        } else {
            (self.correct * 100 + total / 2) / total
        }
    }

    /// The positions that took most attempts (most questions asked, then most misses), at most `n`.
    /// Positions asked only `POOL_STREAK` times (a perfect run) are not listed.
    pub fn hardest(&self, n: usize) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.entries.iter().filter(|e| e.asked > POOL_STREAK).collect();
        v.sort_by(|a, b| b.asked.cmp(&a.asked).then(b.misses.cmp(&a.misses)));
        v.truncate(n);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(n: usize) -> Vec<PoolItem> {
        (0..n)
            .map(|i| PoolItem { color: Color::White, node_id: format!("w:{i}") })
            .collect()
    }

    /// A deterministic "RNG": a linear congruential generator.
    fn lcg(seed: u64) -> impl FnMut(usize) -> usize {
        let mut s = seed;
        move |n| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 33) as usize) % n
        }
    }

    #[test]
    fn size_is_clamped() {
        assert_eq!(clamp_size(10, 4), 4);
        assert_eq!(clamp_size(0, 4), 1);
        assert_eq!(clamp_size(3, 4), 3);
        assert_eq!(clamp_size(5, 0), 0);
    }

    #[test]
    fn sample_has_no_replacement_and_right_size() {
        let all = items(30);
        let mut rng = lcg(7);
        let s = sample(&all, 20, &mut rng);
        assert_eq!(s.len(), 20);
        let mut ids: Vec<&str> = s.iter().map(|i| i.node_id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 20, "no position drawn twice");
        // Oversized request: everything, once.
        assert_eq!(sample(&all, 500, &mut rng).len(), 30);
        assert!(sample(&[], 5, &mut rng).is_empty());
    }

    #[test]
    fn sample_is_deterministic_for_the_same_rng() {
        let all = items(40);
        let a = sample(&all, 10, &mut lcg(42));
        let b = sample(&all, 10, &mut lcg(42));
        assert_eq!(a, b);
        let c = sample(&all, 10, &mut lcg(43));
        assert_ne!(a, c);
    }

    #[test]
    fn sample_survives_a_misbehaving_rng() {
        let all = items(5);
        let s = sample(&all, 5, &mut |_| 9999);
        assert_eq!(s.len(), 5);
    }

    #[test]
    fn three_in_a_row_removes_the_position() {
        let mut pool = Pool::new(items(1));
        let mut rng = lcg(1);
        for k in 1..=POOL_STREAK {
            pool.next(&mut rng).unwrap();
            let r = pool.answer_correct().unwrap();
            assert_eq!(r, if k == POOL_STREAK { AnswerResult::Removed } else { AnswerResult::Credited });
        }
        assert_eq!(pool.left(), 0);
        assert!(pool.is_finished());
        assert!(pool.next(&mut rng).is_none());
        assert_eq!(pool.correct, 3);
        assert_eq!(pool.wrong, 0);
    }

    #[test]
    fn wrong_answer_resets_the_streak_and_keeps_the_position() {
        let mut pool = Pool::new(items(1));
        let mut rng = lcg(1);
        pool.next(&mut rng);
        pool.answer_correct();
        pool.next(&mut rng);
        pool.answer_correct();
        assert_eq!(pool.current_streak(), 2);
        pool.next(&mut rng);
        pool.answer_wrong();
        assert_eq!(pool.current_streak(), 0);
        // The right move after the miss earns nothing.
        assert_eq!(pool.answer_correct(), Some(AnswerResult::Uncredited));
        assert_eq!(pool.current_streak(), 0);
        assert_eq!(pool.left(), 1);
        assert_eq!(pool.wrong, 1);
        // Needs three fresh ones now.
        for _ in 0..3 {
            pool.next(&mut rng);
            pool.answer_correct();
        }
        assert!(pool.is_finished());
    }

    #[test]
    fn hint_resets_the_streak_like_a_miss() {
        let mut pool = Pool::new(items(1));
        let mut rng = lcg(1);
        pool.next(&mut rng);
        pool.answer_correct();
        pool.next(&mut rng);
        pool.use_hint();
        assert_eq!(pool.current_streak(), 0);
        assert_eq!(pool.answer_correct(), Some(AnswerResult::Uncredited));
        assert_eq!(pool.left(), 1);
        assert_eq!(pool.wrong, 1);
    }

    #[test]
    fn a_miss_then_a_hint_counts_one_miss_per_question() {
        let mut pool = Pool::new(items(1));
        let mut rng = lcg(1);
        pool.next(&mut rng);
        pool.answer_wrong();
        pool.answer_wrong();
        pool.use_hint();
        assert_eq!(pool.wrong, 1);
        assert_eq!(pool.entries()[0].misses, 1);
    }

    #[test]
    fn never_the_same_question_twice_in_a_row_unless_last_one() {
        let mut pool = Pool::new(items(2));
        let mut rng = lcg(5);
        let mut prev = pool.next(&mut rng).unwrap().item.node_id.clone();
        for _ in 0..50 {
            let cur = pool.next(&mut rng).unwrap().item.node_id.clone();
            assert_ne!(prev, cur);
            prev = cur;
        }
        // Only one left: it is asked again.
        let mut one = Pool::new(items(1));
        let a = one.next(&mut rng).unwrap().item.node_id.clone();
        let b = one.next(&mut rng).unwrap().item.node_id.clone();
        assert_eq!(a, b);
    }

    #[test]
    fn removed_positions_are_not_asked_again() {
        let mut pool = Pool::new(items(3));
        let mut rng = lcg(11);
        let mut removed: Vec<String> = Vec::new();
        let mut guard = 0;
        while !pool.is_finished() {
            guard += 1;
            assert!(guard < 100);
            let id = pool.next(&mut rng).unwrap().item.node_id.clone();
            assert!(!removed.contains(&id), "removed position asked again");
            if pool.answer_correct() == Some(AnswerResult::Removed) {
                removed.push(id);
            }
        }
        assert_eq!(removed.len(), 3);
        assert_eq!(pool.left(), 0);
    }

    #[test]
    fn empty_pool_is_finished_at_once() {
        let mut pool = Pool::new(Vec::new());
        assert!(pool.is_finished());
        assert!(pool.next(&mut lcg(1)).is_none());
        assert_eq!(pool.answer_correct(), None);
        assert_eq!(pool.accuracy_percent(), 0);
    }

    #[test]
    fn statistics_and_hardest_positions() {
        let mut pool = Pool::new(items(2));
        let mut rng = lcg(3);
        let mut guard = 0;
        // Always miss "w:0" once; answer everything else right.
        let mut missed_once = false;
        while !pool.is_finished() {
            guard += 1;
            assert!(guard < 100);
            let id = pool.next(&mut rng).unwrap().item.node_id.clone();
            if id == "w:0" && !missed_once {
                missed_once = true;
                pool.answer_wrong();
            }
            pool.answer_correct();
        }
        assert_eq!(pool.wrong, 1);
        assert_eq!(pool.correct + pool.wrong, pool.correct + 1);
        let hardest = pool.hardest(3);
        assert_eq!(hardest.len(), 1, "only the position that took extra attempts is listed");
        assert_eq!(hardest[0].item.node_id, "w:0");
        assert!(pool.accuracy_percent() > 0 && pool.accuracy_percent() < 100);
        assert_eq!(pool.total_asked(), pool.entries().iter().map(|e| e.asked).sum::<u32>());
    }

    #[test]
    fn collection_covers_both_repertoires() {
        let w = collection(Side::White);
        let b = collection(Side::Black);
        let both = collection(Side::Both);
        assert!(w.len() >= 15 && b.len() >= 20);
        assert_eq!(both.len(), w.len() + b.len());
        assert!(w.iter().all(|i| i.color == Color::White));
        assert!(b.iter().all(|i| i.color == Color::Black));
    }

    #[test]
    fn collection_includes_locked_levels() {
        use crate::trainer::levels_for_color;
        let ids: Vec<String> = collection(Side::White).into_iter().map(|i| i.node_id).collect();
        let levels = levels_for_color(Color::White);
        let last = levels.last().unwrap();
        assert!(!last.node_ids.is_empty());
        assert!(last.node_ids.iter().all(|id| ids.contains(id)), "the last (locked) level is in the collection");
    }
}
