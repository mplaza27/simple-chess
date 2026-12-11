//! # pool.rs — "Random pool" practice mode (pure logic, no UI)
//!
//! A free quiz over whole opening LINES (the repertoire lines with their stable ids `W01..`/`B01..`
//! and drill hashes). A random sample of N lines forms the pool. Each turn one line is played from
//! the start position: the learner plays every one of their moves, the opponent's replies are the
//! line's book moves. A run is CLEAN when every player move was the book move with no wrong move
//! and no hint. A line leaves the pool after `POOL_STREAK` clean runs IN A ROW; a run that was not
//! clean sets that line's streak back to 0 (it stays in the pool and is played to the end anyway).
//!
//! This mode never touches the Learn progress (`trainer::Progress`): the state lives in memory.
//! Locked levels are included (a free quiz, not gated by levels).
//!
//! All randomness comes from an injected `rng(n) -> index in 0..n`, so tests are deterministic.

use shakmaty::Color;

use crate::repertoire::repertoire_for_color;
use crate::trainer::{extract_lines, RepertoireLine};

/// Clean runs in a row that remove a line from the pool.
pub const POOL_STREAK: u32 = 3;
/// Size presets offered next to the number input (plus "All").
pub const SIZE_PRESETS: [usize; 3] = [5, 10, 20];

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

/// One line of the collection: the `line`-th line (`extract_lines` order) of a repertoire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolItem {
    pub color: Color,
    pub line: usize,
}

/// Every line of the chosen side(s), locked levels included.
pub fn collection(side: Side) -> Vec<PoolItem> {
    let mut items = Vec::new();
    for &color in side.colors() {
        let n = extract_lines(&repertoire_for_color(color)).len();
        items.extend((0..n).map(|line| PoolItem { color, line }));
    }
    items
}

/// The line behind a pool item (`None` if the index is out of range).
pub fn line_of(item: &PoolItem) -> Option<RepertoireLine> {
    extract_lines(&repertoire_for_color(item.color)).into_iter().nth(item.line)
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

/// A pooled line and what happened to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub item: PoolItem,
    /// Clean runs in a row (0..POOL_STREAK).
    pub streak: u32,
    /// Runs of this line started so far.
    pub runs: u32,
    /// Runs that were not clean (a wrong move or a hint).
    pub not_clean: u32,
    /// True once removed from the pool.
    pub done: bool,
}

/// How a finished run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunResult {
    /// Clean, streak went up (the new streak).
    Clean(u32),
    /// Clean, and that was the last one needed: the line left the pool.
    Removed,
    /// A wrong move or hint happened: streak back to 0, the line stays.
    NotClean,
}

/// The running session: the pool, the line being played and the counters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pool {
    entries: Vec<Entry>,
    /// Index into `entries` of the line being played.
    current: Option<usize>,
    /// The last line played (never repeated immediately unless it is the only one left).
    last: Option<usize>,
    /// A wrong move or hint already happened in the current run.
    assisted: bool,
    /// Runs that were clean.
    pub clean: u32,
    /// Runs that were not clean.
    pub not_clean: u32,
}

impl Pool {
    /// A new pool from an already drawn sample.
    pub fn new(items: Vec<PoolItem>) -> Self {
        Pool {
            entries: items
                .into_iter()
                .map(|item| Entry { item, streak: 0, runs: 0, not_clean: 0, done: false })
                .collect(),
            current: None,
            last: None,
            assisted: false,
            clean: 0,
            not_clean: 0,
        }
    }

    /// Draws a sample of `n` from `items` and builds the pool.
    pub fn draw(items: &[PoolItem], n: usize, rng: &mut dyn FnMut(usize) -> usize) -> Self {
        Pool::new(sample(items, n, rng))
    }

    /// Lines the pool started with.
    pub fn size(&self) -> usize {
        self.entries.len()
    }

    /// Lines still in the pool.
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

    /// The line being played, if any.
    pub fn current(&self) -> Option<&Entry> {
        self.current.map(|i| &self.entries[i])
    }

    /// Streak (0..POOL_STREAK) of the line being played.
    pub fn current_streak(&self) -> u32 {
        self.current().map_or(0, |e| e.streak)
    }

    /// True when the current run already had a wrong move or a hint.
    pub fn run_is_assisted(&self) -> bool {
        self.assisted
    }

    /// Starts the next run: a random line among those left, never the previous one unless it is
    /// the only one left. `None` when the pool is empty.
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
        self.entries[pick].runs += 1;
        Some(&self.entries[pick])
    }

    /// A wrong move in the current run: the run is no longer clean and the line's streak goes
    /// back to 0 (the line stays in the pool and the run is played on to the end).
    pub fn miss(&mut self) {
        self.spoil_run();
    }

    /// A hint in the current run: same effect as a wrong move.
    pub fn use_hint(&mut self) {
        self.spoil_run();
    }

    fn spoil_run(&mut self) {
        let Some(i) = self.current else { return };
        self.entries[i].streak = 0;
        self.assisted = true;
    }

    /// The current run reached the end of the line. Counts it clean or not clean and updates the
    /// streak; `None` when no run is active.
    pub fn finish_run(&mut self) -> Option<RunResult> {
        let i = self.current?;
        if self.assisted {
            self.not_clean += 1;
            let e = &mut self.entries[i];
            e.streak = 0;
            e.not_clean += 1;
            return Some(RunResult::NotClean);
        }
        self.clean += 1;
        let e = &mut self.entries[i];
        e.streak += 1;
        if e.streak >= POOL_STREAK {
            e.done = true;
            Some(RunResult::Removed)
        } else {
            Some(RunResult::Clean(e.streak))
        }
    }

    /// Total runs started.
    pub fn total_runs(&self) -> u32 {
        self.entries.iter().map(|e| e.runs).sum()
    }

    /// Share of finished runs that were clean, in whole percent (0 when none).
    pub fn accuracy_percent(&self) -> u32 {
        let total = self.clean + self.not_clean;
        if total == 0 {
            0
        } else {
            (self.clean * 100 + total / 2) / total
        }
    }

    /// The lines that needed most runs (most runs, then most not-clean runs), at most `n`.
    /// Lines cleared by a perfect run of `POOL_STREAK` runs are not listed.
    pub fn hardest(&self, n: usize) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.entries.iter().filter(|e| e.runs > POOL_STREAK).collect();
        v.sort_by(|a, b| b.runs.cmp(&a.runs).then(b.not_clean.cmp(&a.not_clean)));
        v.truncate(n);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(n: usize) -> Vec<PoolItem> {
        (0..n).map(|line| PoolItem { color: Color::White, line }).collect()
    }

    /// A deterministic "RNG": a linear congruential generator.
    fn lcg(seed: u64) -> impl FnMut(usize) -> usize {
        let mut s = seed;
        move |n| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 33) as usize) % n
        }
    }

    fn clean_run(pool: &mut Pool, rng: &mut dyn FnMut(usize) -> usize) -> RunResult {
        pool.next(rng).unwrap();
        pool.finish_run().unwrap()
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
        let mut ids: Vec<usize> = s.iter().map(|i| i.line).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 20, "no line drawn twice");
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
        // The whole pool (draw + the order lines are asked in) repeats for the same seed.
        let order = |seed: u64| {
            let mut rng = lcg(seed);
            let mut pool = Pool::draw(&all, 6, &mut rng);
            let mut seq = Vec::new();
            while !pool.is_finished() {
                seq.push(pool.next(&mut rng).unwrap().item.line);
                pool.finish_run();
            }
            seq
        };
        assert_eq!(order(9), order(9));
    }

    #[test]
    fn sample_survives_a_misbehaving_rng() {
        let all = items(5);
        let s = sample(&all, 5, &mut |_| 9999);
        assert_eq!(s.len(), 5);
    }

    #[test]
    fn three_clean_runs_in_a_row_remove_the_line() {
        let mut pool = Pool::new(items(1));
        let mut rng = lcg(1);
        for k in 1..=POOL_STREAK {
            let r = clean_run(&mut pool, &mut rng);
            assert_eq!(r, if k == POOL_STREAK { RunResult::Removed } else { RunResult::Clean(k) });
        }
        assert_eq!(pool.left(), 0);
        assert!(pool.is_finished());
        assert!(pool.next(&mut rng).is_none());
        assert_eq!(pool.clean, 3);
        assert_eq!(pool.not_clean, 0);
        assert_eq!(pool.accuracy_percent(), 100);
    }

    #[test]
    fn a_miss_makes_the_run_not_clean_resets_the_streak_and_keeps_the_line() {
        let mut pool = Pool::new(items(1));
        let mut rng = lcg(1);
        clean_run(&mut pool, &mut rng);
        clean_run(&mut pool, &mut rng);
        pool.next(&mut rng);
        assert_eq!(pool.current_streak(), 2);
        pool.miss();
        assert_eq!(pool.current_streak(), 0, "the streak drops at once");
        assert!(pool.run_is_assisted());
        // The run is played on to the end, but it earns nothing.
        assert_eq!(pool.finish_run(), Some(RunResult::NotClean));
        assert_eq!(pool.current_streak(), 0);
        assert_eq!(pool.left(), 1);
        assert_eq!((pool.clean, pool.not_clean), (2, 1));
        // Three fresh clean runs now.
        for _ in 0..3 {
            clean_run(&mut pool, &mut rng);
        }
        assert!(pool.is_finished());
    }

    #[test]
    fn a_hint_makes_the_run_not_clean_like_a_miss() {
        let mut pool = Pool::new(items(1));
        let mut rng = lcg(1);
        clean_run(&mut pool, &mut rng);
        pool.next(&mut rng);
        pool.use_hint();
        assert_eq!(pool.current_streak(), 0);
        assert_eq!(pool.finish_run(), Some(RunResult::NotClean));
        assert_eq!(pool.left(), 1);
        assert_eq!(pool.not_clean, 1);
    }

    #[test]
    fn several_misses_and_hints_in_one_run_count_one_not_clean_run() {
        let mut pool = Pool::new(items(1));
        let mut rng = lcg(1);
        pool.next(&mut rng);
        pool.miss();
        pool.miss();
        pool.use_hint();
        assert_eq!(pool.finish_run(), Some(RunResult::NotClean));
        assert_eq!(pool.not_clean, 1);
        assert_eq!(pool.entries()[0].not_clean, 1);
        // The next run starts clean again.
        pool.next(&mut rng);
        assert!(!pool.run_is_assisted());
        assert_eq!(pool.finish_run(), Some(RunResult::Clean(1)));
    }

    #[test]
    fn never_the_same_line_twice_in_a_row_unless_last_one() {
        let mut pool = Pool::new(items(2));
        let mut rng = lcg(5);
        let mut prev = pool.next(&mut rng).unwrap().item.line;
        for _ in 0..50 {
            let cur = pool.next(&mut rng).unwrap().item.line;
            assert_ne!(prev, cur);
            prev = cur;
        }
        // Only one left: it is played again.
        let mut one = Pool::new(items(1));
        let a = one.next(&mut rng).unwrap().item.line;
        let b = one.next(&mut rng).unwrap().item.line;
        assert_eq!(a, b);
    }

    #[test]
    fn removed_lines_are_not_played_again() {
        let mut pool = Pool::new(items(3));
        let mut rng = lcg(11);
        let mut removed: Vec<usize> = Vec::new();
        let mut guard = 0;
        while !pool.is_finished() {
            guard += 1;
            assert!(guard < 100);
            let line = pool.next(&mut rng).unwrap().item.line;
            assert!(!removed.contains(&line), "removed line played again");
            if pool.finish_run() == Some(RunResult::Removed) {
                removed.push(line);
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
        assert_eq!(pool.finish_run(), None);
        assert_eq!(pool.accuracy_percent(), 0);
    }

    #[test]
    fn statistics_and_hardest_lines() {
        let mut pool = Pool::new(items(2));
        let mut rng = lcg(3);
        let mut guard = 0;
        // Spoil one run of line 0; every other run is clean.
        let mut spoiled = false;
        while !pool.is_finished() {
            guard += 1;
            assert!(guard < 100);
            let line = pool.next(&mut rng).unwrap().item.line;
            if line == 0 && !spoiled {
                spoiled = true;
                pool.miss();
            }
            pool.finish_run();
        }
        assert_eq!(pool.not_clean, 1);
        assert_eq!(pool.clean, 6);
        assert_eq!(pool.total_runs(), 7);
        let hardest = pool.hardest(3);
        assert_eq!(hardest.len(), 1, "only the line that needed extra runs is listed");
        assert_eq!(hardest[0].item.line, 0);
        assert_eq!(hardest[0].runs, 4);
        assert_eq!(hardest[0].not_clean, 1);
        assert_eq!(pool.accuracy_percent(), 86);
    }

    #[test]
    fn collection_is_every_line_of_the_chosen_side() {
        use crate::trainer::extract_lines;
        let w = collection(Side::White);
        let b = collection(Side::Black);
        let both = collection(Side::Both);
        assert_eq!(w.len(), extract_lines(&repertoire_for_color(Color::White)).len());
        assert_eq!(b.len(), extract_lines(&repertoire_for_color(Color::Black)).len());
        assert!(w.len() >= 10 && b.len() >= 10);
        assert_eq!(both.len(), w.len() + b.len());
        assert!(w.iter().all(|i| i.color == Color::White));
        assert!(b.iter().all(|i| i.color == Color::Black));
        // Every item resolves to a line with an id.
        for item in &both {
            let line = line_of(item).expect("line exists");
            assert_ne!(line.id(item.color), "?");
        }
        assert!(line_of(&PoolItem { color: Color::White, line: 100_000 }).is_none());
    }

    #[test]
    fn collection_includes_lines_of_locked_levels() {
        use crate::trainer::levels_for_color;
        for color in [Color::White, Color::Black] {
            let side = if color == Color::White { Side::White } else { Side::Black };
            let in_pool: Vec<String> = collection(side)
                .iter()
                .flat_map(|i| line_of(i).unwrap().nodes.into_iter().map(|n| n.id))
                .collect();
            let levels = levels_for_color(color);
            let last = levels.last().unwrap();
            assert!(!last.node_ids.is_empty());
            assert!(
                last.node_ids.iter().all(|id| in_pool.contains(id)),
                "{color:?}: every move of the last (locked) level is in some pooled line"
            );
        }
    }
}
