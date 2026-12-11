//! # lines.rs — the ONE lines table
//!
//! `assets/lines/lines.tsv` is the single source for the identity, listing, hiding and
//! evaluation of every opening line the app knows: the 105 Learn lines (`W01..`, `B01..`) and the
//! 3,641 free-play lines of the lichess dataset (`D35 #0412`). One row per line, a header row,
//! tab separated, UTF-8, append-only (never reorder or delete a row; hide with `is_hidden`).
//! The columns are documented in `assets/lines/README.md`.
//!
//! The file is fetched at runtime (one request, like the old five TSVs) so it does not grow the
//! WASM binary; native tests embed it with `include_str!`. [`check`] is the consistency check
//! used by the unit tests and by `cargo run --example build_lines -- --check`.
//!
//! Learn explanation TEXT stays in `repertoire.rs` (prose per tree node, not a line table); the
//! Learn rows here only name the line (id, moves, hash) and are pinned to the trees by [`check`].

use shakmaty::Color;

use crate::families::GroupKey;
use crate::openings::OpeningEntry;

#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;

/// The header row of `lines.tsv`: the fixed column order.
pub const HEADER: &str =
    "id\tsource\tside\teco\tname\tmoves\tpack\tfinal_fen\teval_cp\tis_hidden\thidden_reason\thash";

/// Number of columns.
pub const COLUMNS: usize = 12;

/// Hidden-reason codes (`hidden_reason` column).
///
/// - `E1` unsound: the side that plays the line is clearly worse after it.
/// - `E2` dubious or confusing: a joke/"Reversed"/"Anti-" name with a poor eval, or a
///   transposition duplicate of an earlier, cleaner entry in the same pack.
/// - `E3` contradicts Learn: plays another learner move where Learn has a move, and is
///   clearly worse for the learner.
/// - `E4` too short to teach (2 plies or fewer), unless it is a named pack root.
pub const REASONS: [&str; 4] = ["E1", "E2", "E3", "E4"];

/// Where a line comes from.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// One of the curated Learn repertoire lines (`W01`, `B07`).
    Learn,
    /// A free-play line of the lichess dataset (`D35 #0412`).
    Dataset,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Learn => "learn",
            Source::Dataset => "dataset",
        }
    }
}

/// One row of `lines.tsv`.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Stable key, unique, never reused: `W01`, `B63`, `D35 #0412`.
    pub id: String,
    pub source: Source,
    /// The side a learner plays (`None` = unknown / both).
    pub side: Option<Color>,
    /// ECO code, dataset lines only (empty for Learn).
    pub eco: String,
    pub name: String,
    /// PGN movetext (SAN), e.g. `1. d4 d5 2. c4`.
    pub moves: String,
    /// The pack the line belongs to (`None` = no pack).
    pub pack: Option<GroupKey>,
    /// FEN of the position after `moves`.
    pub final_fen: String,
    /// Stockfish centipawns from White's view at the end position (`None` = not evaluated).
    pub eval_cp: Option<i32>,
    /// Hidden from free play (pickers, counters, random draws). Never true for Learn rows.
    pub is_hidden: bool,
    /// `E1`..`E4`; non-empty iff `is_hidden`.
    pub hidden_reason: String,
    /// Learn drill hash `#XXXXX` (Learn rows only).
    pub hash: String,
}

fn side_str(s: Option<Color>) -> &'static str {
    match s {
        Some(Color::White) => "white",
        Some(Color::Black) => "black",
        None => "",
    }
}

impl Line {
    /// The tab-separated row, in column order, without a newline.
    pub fn to_row(&self) -> String {
        [
            self.id.as_str(),
            self.source.as_str(),
            side_str(self.side),
            &self.eco,
            &self.name,
            &self.moves,
            self.pack.map_or("", GroupKey::slug),
            &self.final_fen,
            &self.eval_cp.map_or(String::new(), |v| v.to_string()),
            if self.is_hidden { "1" } else { "0" },
            &self.hidden_reason,
            &self.hash,
        ]
        .join("\t")
    }

    /// Parses one data row. Strict: a wrong column count or an unknown value is an error.
    pub fn parse_row(row: &str) -> Result<Line, String> {
        let c: Vec<&str> = row.trim_end_matches(['\r', '\n']).split('\t').collect();
        if c.len() != COLUMNS {
            return Err(format!("{} columns, expected {COLUMNS}", c.len()));
        }
        let source = match c[1] {
            "learn" => Source::Learn,
            "dataset" => Source::Dataset,
            other => return Err(format!("unknown source {other:?}")),
        };
        let side = match c[2] {
            "white" => Some(Color::White),
            "black" => Some(Color::Black),
            "" => None,
            other => return Err(format!("unknown side {other:?}")),
        };
        let pack = match c[6] {
            "" => None,
            slug => Some(GroupKey::from_slug(slug).ok_or(format!("unknown pack {slug:?}"))?),
        };
        let eval_cp = match c[8] {
            "" => None,
            v => Some(v.parse::<i32>().map_err(|_| format!("bad eval_cp {v:?}"))?),
        };
        let is_hidden = match c[9] {
            "0" => false,
            "1" => true,
            other => return Err(format!("is_hidden must be 0 or 1, got {other:?}")),
        };
        Ok(Line {
            id: c[0].to_string(),
            source,
            side,
            eco: c[3].to_string(),
            name: c[4].to_string(),
            moves: c[5].to_string(),
            pack,
            final_fen: c[7].to_string(),
            eval_cp,
            is_hidden,
            hidden_reason: c[10].to_string(),
            hash: c[11].to_string(),
        })
    }

    /// The thin free-play view of a dataset row (`None` for a Learn row or a malformed id).
    pub fn entry(&self) -> Option<OpeningEntry> {
        if self.source != Source::Dataset {
            return None;
        }
        let row = self.id.split_once('#')?.1.parse::<usize>().ok()?;
        Some(OpeningEntry { eco: self.eco.clone(), name: self.name.clone(), pgn: self.moves.clone(), row })
    }
}

/// Parses a whole `lines.tsv` (header skipped). A bad row is skipped, never a panic: a damaged
/// file must not stop the app.
pub fn parse_lines(tsv: &str) -> Vec<Line> {
    tsv.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| Line::parse_row(l).ok())
        .collect()
}

/// The whole file text for `lines`: header + one row each.
pub fn to_tsv(lines: &[Line]) -> String {
    let mut out = String::from(HEADER);
    out.push('\n');
    for l in lines {
        out.push_str(&l.to_row());
        out.push('\n');
    }
    out
}

/// Fetches `lines.tsv` (browser: one request; native tests: the embedded copy). A failed fetch
/// gives an empty list, which the setup screen shows as a `role=alert`.
pub async fn fetch_lines() -> Vec<Line> {
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(resp) = Request::get("./lines/lines.tsv").send().await {
            if resp.ok() {
                if let Ok(text) = resp.text().await {
                    return parse_lines(&text);
                }
            }
        }
        Vec::new()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        embedded_lines()
    }
}

// ── Native-only: embedded copy, builders and the consistency check ───────────────────────────

/// The shipped file, embedded (native tests and dev tools only; never in the WASM binary).
#[cfg(not(target_arch = "wasm32"))]
pub const EMBEDDED_TSV: &str = include_str!("../assets/lines/lines.tsv");

/// Every row of the embedded `lines.tsv`.
#[cfg(not(target_arch = "wasm32"))]
pub fn embedded_lines() -> Vec<Line> {
    parse_lines(EMBEDDED_TSV)
}

/// Every dataset row of the embedded file as `OpeningEntry` (hidden ones included).
#[cfg(not(target_arch = "wasm32"))]
pub fn embedded_entries() -> Vec<OpeningEntry> {
    embedded_lines().iter().filter_map(Line::entry).collect()
}

/// `["d4","d5","c4"]` -> `1. d4 d5 2. c4`.
#[cfg(not(target_arch = "wasm32"))]
pub fn movetext<S: AsRef<str>>(sans: &[S]) -> String {
    let mut out = String::new();
    for (i, s) in sans.iter().enumerate() {
        if !out.is_empty() {
            out.push(' ');
        }
        if i % 2 == 0 {
            out.push_str(&format!("{}. ", i / 2 + 1));
        }
        out.push_str(s.as_ref());
    }
    out
}

/// Replays PGN movetext from the start position; `None` on any illegal or unparsable move.
#[cfg(not(target_arch = "wasm32"))]
pub fn replay(moves: &str) -> Option<shakmaty::Chess> {
    use shakmaty::san::San;
    use shakmaty::{Chess, Position};
    let mut pos = Chess::default();
    for t in moves.split_whitespace().filter(|t| !t.ends_with('.')) {
        let m = San::from_ascii(t.as_bytes()).ok()?.to_move(&pos).ok()?;
        pos.play_unchecked(m);
    }
    Some(pos)
}

/// FEN of the position after `moves`.
#[cfg(not(target_arch = "wasm32"))]
pub fn final_fen(moves: &str) -> Option<String> {
    use shakmaty::fen::Fen;
    use shakmaty::EnPassantMode;
    Some(Fen::from_position(&replay(moves)?, EnPassantMode::Legal).to_string())
}

/// The 105 Learn rows, built from the repertoire trees (W01.. then B01..), all visible.
#[cfg(not(target_arch = "wasm32"))]
pub fn learn_rows() -> Vec<Line> {
    let mut out = Vec::new();
    for color in [Color::White, Color::Black] {
        let rep = crate::repertoire::repertoire_for_color(color);
        for line in crate::trainer::extract_lines(&rep) {
            let sans: Vec<&str> = line.nodes.iter().map(|n| n.san).collect();
            let moves = movetext(&sans);
            out.push(Line {
                id: line.id(color).to_string(),
                source: Source::Learn,
                side: Some(color),
                eco: String::new(),
                name: rep.name.to_string(),
                final_fen: final_fen(&moves).expect("a Learn line replays"),
                moves,
                pack: Some(if color == Color::White { GroupKey::QueensGambit } else { GroupKey::ModernDefense }),
                eval_cp: None,
                is_hidden: false,
                hidden_reason: String::new(),
                hash: format!("#{}", line.hash(color)),
            });
        }
    }
    out
}

/// IDs of the dataset lines that belong to the Learn repertoires and must never be hidden:
/// every ply is a node of a Learn tree, or the line ends on a Learn position in another move
/// order. Native only (tests and the `build_excluded` example).
#[cfg(not(target_arch = "wasm32"))]
pub fn learn_related(entries: &[OpeningEntry]) -> std::collections::HashSet<(String, usize)> {
    use shakmaty::san::San;
    use shakmaty::{Chess, Position};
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

/// Consistency check of a whole table. Returns every problem found (empty = consistent).
///
/// Columns and values, unique IDs, `is_hidden`/`hidden_reason` rule, `final_fen` matches `moves`,
/// side/pack values, the pack column agrees with the pack filters, no pack left empty, and the
/// Learn rows match `extract_lines` (id, moves, hash) in both directions.
#[cfg(not(target_arch = "wasm32"))]
pub fn check(lines: &[Line]) -> Vec<String> {
    use std::collections::{HashMap, HashSet};
    let mut errs = Vec::new();
    let mut seen = HashSet::new();
    let crockford = |h: &str| {
        h.len() == 6
            && h.starts_with('#')
            && h[1..].bytes().all(|b| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&b))
    };
    for l in lines {
        let id = &l.id;
        let mut bad = |m: String| errs.push(format!("{id}: {m}"));
        if !seen.insert(id.clone()) {
            bad("duplicate id".into());
        }
        if l.name.is_empty() {
            bad("empty name".into());
        }
        if l.is_hidden != !l.hidden_reason.is_empty() {
            bad(format!("is_hidden={} but hidden_reason={:?}", l.is_hidden as u8, l.hidden_reason));
        }
        if !l.hidden_reason.is_empty() && !REASONS.contains(&l.hidden_reason.as_str()) {
            bad(format!("unknown hidden_reason {:?}", l.hidden_reason));
        }
        match final_fen(&l.moves) {
            None => bad("moves do not replay".into()),
            Some(f) if f != l.final_fen => bad(format!("final_fen {:?} != replayed {f:?}", l.final_fen)),
            _ => {}
        }
        match l.source {
            Source::Dataset => {
                let b = id.as_bytes();
                let ok_id = b.len() == 9
                    && (b'A'..=b'E').contains(&b[0])
                    && b[1].is_ascii_digit()
                    && b[2].is_ascii_digit()
                    && &id[3..5] == " #"
                    && b[5..].iter().all(u8::is_ascii_digit);
                if !ok_id {
                    bad("dataset id must be `ECO #row`, e.g. D35 #0412".into());
                } else if l.eco != id[..3] || id[5..].parse::<usize>().unwrap() == 0 {
                    bad(format!("eco {:?} does not match the id", l.eco));
                }
                if !l.hash.is_empty() {
                    bad("dataset lines have no drill hash".into());
                }
                if let Some(e) = l.entry() {
                    if l.pack != GroupKey::of_entry(&e) {
                        bad(format!("pack {:?} disagrees with the pack filters", l.pack));
                    }
                    let want = l.pack.map(|k| crate::families::color_for_group(&k));
                    if l.side != want {
                        bad(format!("side {:?} must be the pack's colour {want:?}", l.side));
                    }
                } else {
                    bad("dataset row has no row number".into());
                }
            }
            Source::Learn => {
                let b = id.as_bytes();
                if !(b.len() == 3 && matches!(b[0], b'W' | b'B') && b[1].is_ascii_digit() && b[2].is_ascii_digit()) {
                    bad("learn id must be W01.. / B01..".into());
                } else {
                    let want = if b[0] == b'W' { Color::White } else { Color::Black };
                    if l.side != Some(want) {
                        bad("side must match the id letter".into());
                    }
                    let pack = if b[0] == b'W' { GroupKey::QueensGambit } else { GroupKey::ModernDefense };
                    if l.pack != Some(pack) {
                        bad(format!("pack must be {}", pack.slug()));
                    }
                }
                if !l.eco.is_empty() {
                    bad("learn lines have no eco".into());
                }
                if l.is_hidden {
                    bad("a Learn line is never hidden".into());
                }
                if !crockford(&l.hash) {
                    bad(format!("bad drill hash {:?}", l.hash));
                }
            }
        }
    }
    // No pack may be left (nearly) empty by the hidden lines.
    for &k in GroupKey::ALL {
        let left = lines
            .iter()
            .filter(|l| l.source == Source::Dataset && !l.is_hidden && l.pack == Some(k))
            .count();
        if left < 10 {
            errs.push(format!("pack {} has only {left} visible lines", k.slug()));
        }
    }
    // Learn rows <-> the trees, both directions.
    let want: HashMap<String, Line> = learn_rows().into_iter().map(|l| (l.id.clone(), l)).collect();
    let have: HashMap<&str, &Line> =
        lines.iter().filter(|l| l.source == Source::Learn).map(|l| (l.id.as_str(), l)).collect();
    for (id, w) in &want {
        match have.get(id.as_str()) {
            None => errs.push(format!("{id}: Learn line missing from the table")),
            Some(h) => {
                if h.moves != w.moves || h.hash != w.hash || h.name != w.name {
                    errs.push(format!("{id}: moves/hash/name differ from extract_lines"));
                }
            }
        }
    }
    for id in have.keys() {
        if !want.contains_key(*id) {
            errs.push(format!("{id}: Learn row has no line in the repertoire trees"));
        }
    }
    errs
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::families::entry_in_group;
    use crate::openings::parse_opening;

    fn all() -> Vec<Line> {
        embedded_lines()
    }

    #[test]
    fn the_shipped_table_is_consistent() {
        let errs = check(&all());
        assert!(errs.is_empty(), "{} problems, first: {:?}", errs.len(), &errs[..errs.len().min(10)]);
    }

    #[test]
    fn the_file_round_trips_byte_for_byte() {
        assert!(EMBEDDED_TSV.starts_with(HEADER));
        assert_eq!(to_tsv(&all()), EMBEDDED_TSV, "lines.tsv is not in canonical form");
        // No row was dropped by the lenient parser.
        assert_eq!(all().len(), EMBEDDED_TSV.lines().count() - 1);
    }

    /// Pinned: the rows that existed when the old tables were merged. A change must be deliberate.
    #[test]
    fn counts_are_pinned() {
        let lines = all();
        let ds = lines.iter().filter(|l| l.source == Source::Dataset).count();
        let learn = lines.iter().filter(|l| l.source == Source::Learn).count();
        assert_eq!((ds, learn), (3641, 105));
        let hidden = |r: &str| lines.iter().filter(|l| l.hidden_reason == r).count();
        assert_eq!((hidden("E1"), hidden("E2"), hidden("E3"), hidden("E4")), (37, 7, 0, 92));
        assert_eq!(lines.iter().filter(|l| l.is_hidden).count(), 136);
    }

    #[test]
    fn the_first_rows_keep_their_old_ids() {
        let lines = all();
        assert_eq!(lines[0].id, "A00 #0001");
        assert_eq!(lines[0].name, "Amar Opening");
        // The row number of a later file restarts at 1 (the number it had in its old file).
        let e = lines.iter().find(|l| l.id == "B00 #0001").and_then(Line::entry).unwrap();
        assert_eq!((e.eco.as_str(), e.row), ("B00", 1));
    }

    #[test]
    fn parse_row_is_strict_and_parse_lines_is_lenient() {
        assert!(Line::parse_row("only\tthree\tcolumns").is_err());
        let visible = all().into_iter().find(|l| !l.is_hidden).unwrap();
        let ok = visible.to_row();
        assert_eq!(Line::parse_row(&ok).unwrap(), visible);
        let bad_flag = ok.replacen("\t0\t\t", "\t2\t\t", 1);
        assert!(Line::parse_row(&bad_flag).is_err());
        let tsv = format!("{HEADER}\n{ok}\nnot a row\n\n{ok}\n");
        assert_eq!(parse_lines(&tsv).len(), 2);
        assert!(parse_lines("").is_empty());
    }

    #[test]
    fn check_catches_each_kind_of_damage() {
        let base = all();
        let one = |f: &dyn Fn(&mut Vec<Line>)| {
            let mut v = base.clone();
            f(&mut v);
            check(&v)
        };
        let vis = base.iter().position(|l| !l.is_hidden).unwrap();
        assert!(one(&|v| v[vis].is_hidden = true).iter().any(|e| e.contains("is_hidden")));
        assert!(one(&|v| v[1].id = v[0].id.clone()).iter().any(|e| e.contains("duplicate")));
        assert!(one(&|v| v[0].final_fen = "8/8/8/8/8/8/8/8 w - - 0 1".into()).iter().any(|e| e.contains("final_fen")));
        assert!(one(&|v| v[0].hidden_reason = "E9".into()).iter().any(|e| e.contains("hidden_reason")));
        assert!(one(&|v| { v.pop(); }).iter().any(|e| e.contains("missing from the table")));
        let learn = base.iter().position(|l| l.source == Source::Learn).unwrap();
        assert!(one(&|v| v[learn].hash = "#AAAAA".into()).iter().any(|e| e.contains("differ")));
        assert!(one(&|v| v[learn].is_hidden = true).iter().any(|e| e.contains("never hidden")));
        let qg = base.iter().position(|l| l.pack == Some(GroupKey::QueensGambit) && l.source == Source::Dataset).unwrap();
        assert!(one(&|v| v[qg].pack = None).iter().any(|e| e.contains("pack")));
    }

    #[test]
    fn learn_rows_are_never_hidden_and_match_the_stable_id_tables() {
        let learn: Vec<Line> = all().into_iter().filter(|l| l.source == Source::Learn).collect();
        assert_eq!(learn.len(), 105);
        assert!(learn.iter().all(|l| !l.is_hidden && l.hidden_reason.is_empty()));
        // The const id tables in repertoire.rs and the file list the same ids.
        let table: std::collections::BTreeSet<&str> = crate::repertoire::WHITE_LINE_IDS
            .iter()
            .chain(crate::repertoire::BLACK_LINE_IDS)
            .map(|(_, id)| *id)
            .collect();
        let file: std::collections::BTreeSet<&str> = learn.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(table, file);
        assert_eq!(learn[0].id, "W01");
        assert_eq!(learn[0].hash, "#P5KEC");
    }

    #[test]
    fn a_hidden_line_still_parses_by_direct_lookup() {
        let mut n = 0;
        for l in all().iter().filter(|l| l.is_hidden) {
            let e = l.entry().expect("hidden rows are dataset rows");
            assert!(parse_opening(&e).is_some(), "{} no longer parses", l.id);
            n += 1;
        }
        assert_eq!(n, 136);
    }

    #[test]
    fn learn_related_lines_are_never_hidden() {
        let lines = all();
        let entries = embedded_entries();
        let protected = learn_related(&entries);
        assert!(protected.len() > 50, "learn_related found only {}", protected.len());
        for l in lines.iter().filter(|l| l.is_hidden) {
            let e = l.entry().unwrap();
            assert!(!protected.contains(&(e.eco.clone(), e.row)), "{} belongs to Learn but is hidden", l.id);
        }
    }

    /// Lines per pack: (dataset lines, hidden). Pinned so a change is deliberate: rerun
    /// `cargo run --example build_excluded -- --write`, read the report, update the numbers here.
    #[test]
    fn pack_counts_are_documented() {
        let lines = all();
        let mut got = Vec::new();
        for &key in GroupKey::ALL {
            let ds: Vec<&Line> = lines.iter().filter(|l| l.source == Source::Dataset && l.pack == Some(key)).collect();
            // The pack column agrees with the name filter for every line.
            for l in &ds {
                assert!(entry_in_group(key, &l.entry().unwrap()), "{}", l.id);
            }
            got.push((key, ds.len(), ds.iter().filter(|l| l.is_hidden).count()));
        }
        assert_eq!(got, EXPECTED_PACK_COUNTS, "pack counts changed; update EXPECTED_PACK_COUNTS");
    }

    const EXPECTED_PACK_COUNTS: [(GroupKey, usize, usize); 4] = [
        (GroupKey::QueensGambit, 334, 1),
        (GroupKey::ModernDefense, 39, 2),
        (GroupKey::PircDefense, 28, 1),
        (GroupKey::KingsIndian, 116, 0),
    ];

    #[test]
    fn playable_entries_never_contain_a_hidden_line() {
        let playable = crate::openings::fetch_playable_entries();
        let playable = {
            // The native fetch is ready on the first poll.
            use std::future::Future;
            use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
            fn noop(_: *const ()) {}
            fn clone(_: *const ()) -> RawWaker { RawWaker::new(std::ptr::null(), &VT) }
            static VT: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
            let w = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VT)) };
            let mut cx = Context::from_waker(&w);
            match Box::pin(playable).as_mut().poll(&mut cx) {
                Poll::Ready(v) => v,
                Poll::Pending => panic!("native fetch must be immediately ready"),
            }
        };
        let hidden: std::collections::HashSet<String> =
            all().iter().filter(|l| l.is_hidden).map(|l| l.id.clone()).collect();
        assert_eq!(playable.len() + hidden.len(), 3641);
        assert!(playable.iter().all(|e| !hidden.contains(&e.id())));
        assert_eq!(crate::openings::opening_id("D35", 412), "D35 #0412");
    }
}
