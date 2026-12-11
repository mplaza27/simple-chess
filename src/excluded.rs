//! # excluded.rs — lines hidden from free play
//!
//! `assets/openings/excluded.tsv` (`eco`, `row`, `reason`) lists dataset lines that free play
//! must never offer: the random variation picker, the pack counts and the lines handed to the
//! game all skip them. The TSV rows themselves stay (stable IDs `D35 #0412`), and
//! `parse_opening` still parses an excluded line, so a direct ID lookup keeps working.
//!
//! The file is produced by `cargo run --example build_excluded -- --write` from the Stockfish
//! evaluations in `scripts/out/` (thresholds in `.agents/eval-report.md` and `CLAUDE.md`).
//! It is fetched at runtime like the opening TSVs, so it does not grow the WASM binary. If the
//! fetch fails nothing is excluded (conservative: when in doubt keep the line).

use std::collections::HashMap;

use crate::openings::OpeningEntry;

#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;

/// Reason codes, one per excluded line.
///
/// - `E1` unsound: the side that plays the line is clearly worse after it.
/// - `E2` dubious or confusing: a joke/"Reversed"/"Anti-" name with a poor eval, or a
///   transposition duplicate of an earlier, cleaner entry in the same pack.
/// - `E3` contradicts Learn: plays another learner move where Learn has a move, and is
///   clearly worse for the learner.
/// - `E4` too short to teach (2 plies or fewer), unless it is a named pack root.
pub const REASONS: [&str; 4] = ["E1", "E2", "E3", "E4"];

/// The excluded lines, keyed by (ECO, TSV row) with the reason code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Excluded {
    map: HashMap<(String, usize), String>,
}

impl Excluded {
    /// Nothing excluded.
    pub fn none() -> Self {
        Self::default()
    }

    /// Parses `eco<TAB>row<TAB>reason` rows (a header row and blank lines are skipped).
    /// A malformed row is skipped, never a panic: a bad file must not stop the app.
    pub fn parse(tsv: &str) -> Self {
        let mut map = HashMap::new();
        for line in tsv.lines().skip(1) {
            let mut p = line.split('\t');
            if let (Some(eco), Some(row), Some(reason)) = (p.next(), p.next(), p.next()) {
                if let Ok(row) = row.trim().parse::<usize>() {
                    map.insert((eco.trim().to_string(), row), reason.trim().to_string());
                }
            }
        }
        Self { map }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Is this dataset line hidden from free play?
    pub fn contains(&self, e: &OpeningEntry) -> bool {
        self.map.contains_key(&(e.eco.clone(), e.row))
    }

    /// Reason code (`E1`..`E4`) of an excluded `(eco, row)`.
    pub fn reason(&self, eco: &str, row: usize) -> Option<&str> {
        self.map.get(&(eco.to_string(), row)).map(String::as_str)
    }

    /// Every `(eco, row, reason)`, sorted by ID.
    pub fn iter_sorted(&self) -> Vec<(&str, usize, &str)> {
        let mut v: Vec<_> = self.map.iter().map(|((e, r), c)| (e.as_str(), *r, c.as_str())).collect();
        v.sort();
        v
    }

    /// The lines free play may offer: `entries` without the excluded ones, order kept.
    pub fn playable(&self, entries: Vec<OpeningEntry>) -> Vec<OpeningEntry> {
        if self.map.is_empty() {
            return entries;
        }
        entries.into_iter().filter(|e| !self.contains(e)).collect()
    }
}

/// Fetches `excluded.tsv` (browser) or reads the embedded copy (native tests). A failed fetch
/// gives an empty set.
pub async fn fetch_excluded() -> Excluded {
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(resp) = Request::get("./openings/excluded.tsv").send().await {
            if resp.ok() {
                if let Ok(text) = resp.text().await {
                    return Excluded::parse(&text);
                }
            }
        }
        Excluded::none()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Excluded::parse(include_str!("../assets/openings/excluded.tsv"))
    }
}

/// Every dataset line free play may offer: all lines minus `excluded.tsv`.
pub async fn fetch_playable_entries() -> Vec<OpeningEntry> {
    let entries = crate::openings::fetch_all_entries().await;
    let excluded = fetch_excluded().await;
    excluded.playable(entries)
}

/// IDs of the dataset lines that belong to the Learn repertoires and must never be excluded:
/// every ply is a node of a Learn tree, or the line ends on a Learn position in another move
/// order. Native only (tests and the `build_excluded` example).
#[cfg(not(target_arch = "wasm32"))]
pub fn learn_related(entries: &[OpeningEntry]) -> std::collections::HashSet<(String, usize)> {
    use shakmaty::san::San;
    use shakmaty::{Chess, Color, Position};
    use std::collections::HashSet;

    let mut positions: HashSet<String> = HashSet::new();
    let mut paths: HashSet<Vec<String>> = HashSet::new();
    for color in [Color::White, Color::Black] {
        let rep = crate::repertoire::repertoire_for_color(color);
        for line in crate::trainer::extract_lines(&rep) {
            let mut pos = Chess::default();
            let mut path = Vec::new();
            for n in &line.nodes {
                let m = San::from_ascii(n.san.as_bytes()).unwrap().to_move(&pos).unwrap();
                pos.play_unchecked(m);
                path.push(n.san.to_string());
                positions.insert(crate::repertoire_extra::pos_key(&pos));
                paths.insert(path.clone());
            }
        }
    }
    let mut out = HashSet::new();
    for e in entries {
        let mv: Vec<String> =
            e.pgn.split_whitespace().filter(|t| !t.ends_with('.')).map(String::from).collect();
        let mut pos = Chess::default();
        let mut ok = true;
        for s in &mv {
            match San::from_ascii(s.as_bytes()).ok().and_then(|x| x.to_move(&pos).ok()) {
                Some(m) => pos.play_unchecked(m),
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if ok && (paths.contains(&mv) || positions.contains(&crate::repertoire_extra::pos_key(&pos))) {
            out.insert((e.eco.clone(), e.row));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::{entry_in_group, GroupKey};
    use crate::openings::{fetch_all_entries, parse_opening};

    fn block_on<T>(f: impl std::future::Future<Output = T>) -> T {
        use std::pin::Pin;
        use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
        fn noop(_: *const ()) {}
        fn clone(_: *const ()) -> RawWaker { RawWaker::new(std::ptr::null(), &VT) }
        static VT: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
        let w = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VT)) };
        let mut cx = Context::from_waker(&w);
        let mut f = Box::pin(f);
        match Pin::as_mut(&mut f).poll(&mut cx) {
            Poll::Ready(v) => v,
            Poll::Pending => panic!("native fetch must be immediately ready"),
        }
    }

    fn all() -> Vec<OpeningEntry> {
        block_on(fetch_all_entries())
    }

    fn excluded() -> Excluded {
        block_on(fetch_excluded())
    }

    #[test]
    fn parse_skips_header_blank_and_malformed_rows() {
        let x = Excluded::parse("eco\trow\treason\nA00\t3\tE1\n\nbad row\nB01\tx\tE2\nC10\t0007\tE4\n");
        assert_eq!(x.len(), 2);
        assert_eq!(x.reason("A00", 3), Some("E1"));
        assert_eq!(x.reason("C10", 7), Some("E4"));
        assert_eq!(x.reason("B01", 1), None);
        assert!(Excluded::parse("").is_empty());
    }

    #[test]
    fn playable_drops_only_the_listed_lines() {
        let e = |eco: &str, row| OpeningEntry { eco: eco.into(), row, name: "n".into(), pgn: "1. e4".into() };
        let x = Excluded::parse("eco\trow\treason\nA00\t2\tE1\n");
        let out = x.playable(vec![e("A00", 1), e("A00", 2), e("B00", 2)]);
        assert_eq!(out.iter().map(|o| o.id()).collect::<Vec<_>>(), ["A00 #0001", "B00 #0002"]);
    }

    #[test]
    fn the_shipped_file_parses_and_every_row_exists_with_a_known_reason() {
        let x = excluded();
        assert!(!x.is_empty(), "excluded.tsv is empty: run build_excluded");
        let entries = all();
        let ids: std::collections::HashSet<(&str, usize)> =
            entries.iter().map(|e| (e.eco.as_str(), e.row)).collect();
        for (eco, row, reason) in x.iter_sorted() {
            assert!(ids.contains(&(eco, row)), "{eco} #{row:04} is not a dataset line");
            assert!(REASONS.contains(&reason), "{eco} #{row:04}: unknown reason {reason}");
        }
        // The file has one row per line and no duplicate IDs.
        let tsv = include_str!("../assets/openings/excluded.tsv");
        assert_eq!(tsv.lines().skip(1).filter(|l| !l.trim().is_empty()).count(), x.len());
    }

    #[test]
    fn an_excluded_line_still_parses_by_direct_lookup() {
        let x = excluded();
        let entries = all();
        let mut n = 0;
        for e in entries.iter().filter(|e| x.contains(e)) {
            assert!(parse_opening(e).is_some(), "{} no longer parses", e.id());
            n += 1;
        }
        assert_eq!(n, x.len());
    }

    #[test]
    fn learn_related_lines_are_never_excluded() {
        let x = excluded();
        let entries = all();
        let protected = learn_related(&entries);
        assert!(protected.len() > 50, "learn_related found only {}", protected.len());
        for (eco, row) in &protected {
            assert!(
                x.reason(eco, *row).is_none(),
                "{eco} #{row:04} belongs to Learn but is excluded ({:?})",
                x.reason(eco, *row)
            );
        }
    }

    /// Lines left per pack after the exclusions. Pinned so a change is deliberate: rerun
    /// `cargo run --example build_excluded -- --write`, read the report, update the numbers
    /// here and in CLAUDE.md. (total, excluded) per pack.
    #[test]
    fn no_pack_is_left_empty_and_the_counts_are_documented() {
        let x = excluded();
        let entries = all();
        let mut got = Vec::new();
        for &key in GroupKey::ALL {
            let total = entries.iter().filter(|e| entry_in_group(key, e)).count();
            let hidden = entries.iter().filter(|e| entry_in_group(key, e) && x.contains(e)).count();
            assert!(total - hidden >= 10, "{key:?} is nearly empty: {} of {total} left", total - hidden);
            got.push((key, total, hidden));
        }
        assert_eq!(got, EXPECTED_PACK_COUNTS, "pack counts changed; update EXPECTED_PACK_COUNTS");
    }

    // (pack, dataset lines, excluded lines). Filled in from the build_excluded report.
    const EXPECTED_PACK_COUNTS: [(GroupKey, usize, usize); 4] = [
        (GroupKey::QueensGambit, 334, 1),
        (GroupKey::ModernDefense, 39, 2),
        (GroupKey::PircDefense, 28, 1),
        (GroupKey::KingsIndian, 116, 0),
    ];

    #[test]
    fn playable_lines_of_a_pack_never_contain_an_excluded_one() {
        let x = excluded();
        let playable = block_on(fetch_playable_entries());
        assert_eq!(playable.len() + x.len(), all().len());
        for &key in GroupKey::ALL {
            assert!(playable.iter().filter(|e| entry_in_group(key, e)).all(|e| !x.contains(e)));
        }
    }
}
