//! Builds `assets/openings/excluded.tsv` and `.agents/eval-report.md` from Stockfish evaluations.
//!
//!     python3 scripts/eval_positions.py .agents/tmp/lines_uci.tsv scripts/out/eval.csv --depth 16
//!     cargo run --example build_excluded -- --e3-positions > .agents/tmp/e3_in.tsv
//!     python3 scripts/eval_positions.py .agents/tmp/e3_in.tsv scripts/out/eval_e3.csv --depth 16
//!     cargo run --example build_excluded -- --write
//!
//! Inputs: the five TSVs, `scripts/out/eval.csv` (`<ID> end` / `<ID> prev`, centipawns from
//! White's view, see `examples/dump_uci.rs`) and `scripts/out/eval_e3.csv`.
//!
//! Thresholds (all in centipawns, from the view of the side that plays the line):
//!   E1 unsound   pack line: the pack's learner is worse than -150 after the line.
//!                other line: someone is worse than -300 (no pack, so no known side).
//!                (The "sound gambit, keep if >= -100" exception can never fire: -100 > -150.)
//!   E2 dubious   (a) name has Reversed / Anti- / Joke / Hippopotamus / Bongcloud / Barnes /
//!                Fool's AND the eval is poor (pack: learner below -50; other: |eval| >= 100);
//!                (b) the final position (same side to move) equals that of an earlier entry
//!                (file order a..e, then row) kept in the same pack (or both outside every pack).
//!   E3 contradicts Learn  (Queen's Gambit and Modern Defense lines only): at the first position
//!                where Learn has a learner move and the line plays another one, the position
//!                after Learn's move is better for the learner by more than 50 cp.
//!   E4 too short  2 plies or fewer, unless the entry is a pack root (exact pack name).
//! Lines that belong to Learn (`excluded::learn_related`) are never excluded.

use shakmaty::san::San;
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Color, Position};
use simple_chess::excluded::learn_related;
use simple_chess::families::{entry_in_group, family_for_group, GroupKey};
use simple_chess::openings::OpeningEntry;
use simple_chess::repertoire::repertoire_for_color;
use simple_chess::repertoire_extra::pos_key;
use simple_chess::trainer::extract_lines;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

const E1_PACK: i32 = -150;
const E1_OTHER: i32 = 300;
const E2_POOR_PACK: i32 = -50;
const E2_POOR_OTHER: i32 = 100;
const E3_DELTA: i32 = 50;
const FLAVOURS: [&str; 7] = ["Reversed", "Anti-", "Joke", "Hippopotamus", "Bongcloud", "Barnes", "Fool's"];

struct Line {
    e: OpeningEntry,
    sans: Vec<String>,
    ucis: Vec<String>,
    key: String,
    pack: Option<GroupKey>,
    end: Option<i32>,
    prev: Option<i32>,
}

fn load_csv(path: &str) -> HashMap<String, i32> {
    let mut m = HashMap::new();
    if let Ok(t) = std::fs::read_to_string(path) {
        for l in t.lines().skip(1) {
            if let Some((id, cp)) = l.rsplit_once(',') {
                m.insert(id.to_string(), cp.parse().unwrap());
            }
        }
    }
    m
}

fn player_view(cp: i32, c: Color) -> i32 {
    if c == Color::White { cp } else { -cp }
}

fn main() {
    let write = std::env::args().any(|a| a == "--write");
    let emit_e3 = std::env::args().any(|a| a == "--e3-positions");
    let eval = load_csv("scripts/out/eval.csv");
    let eval_e3 = load_csv("scripts/out/eval_e3.csv");

    let mut lines: Vec<Line> = Vec::new();
    for f in ["a", "b", "c", "d", "e"] {
        let tsv = std::fs::read_to_string(format!("assets/openings/{f}.tsv")).unwrap();
        for (i, l) in tsv.lines().skip(1).enumerate() {
            let mut p = l.splitn(3, '\t');
            let (Some(eco), Some(name), Some(pgn)) = (p.next(), p.next(), p.next()) else { continue };
            let e = OpeningEntry { eco: eco.into(), name: name.into(), pgn: pgn.into(), row: i + 1 };
            let mut pos = Chess::default();
            let (mut sans, mut ucis) = (Vec::new(), Vec::new());
            for t in pgn.split_whitespace().filter(|t| !t.ends_with('.')) {
                let m = San::from_ascii(t.as_bytes()).unwrap().to_move(&pos).unwrap();
                ucis.push(UciMove::from_move(m.clone(), CastlingMode::Standard).to_string());
                sans.push(t.to_string());
                pos.play_unchecked(m);
            }
            let pack = GroupKey::ALL.iter().copied().find(|&k| entry_in_group(k, &e));
            let id = e.id();
            lines.push(Line {
                key: pos_key(&pos),
                end: eval.get(&format!("{id} end")).copied(),
                prev: eval.get(&format!("{id} prev")).copied(),
                e, sans, ucis, pack,
            });
        }
    }
    let entries: Vec<OpeningEntry> = lines.iter().map(|l| l.e.clone()).collect();
    let protected = learn_related(&entries);

    // ── E3 candidates: first deviation from a Learn learner move ─────────────────────────────
    let mut learn_move: HashMap<(Color, String), String> = HashMap::new();
    for color in [Color::White, Color::Black] {
        for line in extract_lines(&repertoire_for_color(color)) {
            let mut pos = Chess::default();
            for n in &line.nodes {
                let m = San::from_ascii(n.san.as_bytes()).unwrap().to_move(&pos).unwrap();
                if n.color == color {
                    learn_move.insert((color, pos_key(&pos)), n.san.to_string());
                }
                pos.play_unchecked(m);
            }
        }
    }
    struct Cand { idx: usize, ply: usize, line_san: String, learn_san: String, line_id: String, learn_id: String }
    let mut cands: Vec<Cand> = Vec::new();
    let mut e3_rows = String::new();
    for (idx, l) in lines.iter().enumerate() {
        let color = match l.pack {
            Some(GroupKey::QueensGambit) => Color::White,
            Some(GroupKey::ModernDefense) => Color::Black,
            _ => continue,
        };
        let mut pos = Chess::default();
        for (ply, s) in l.sans.iter().enumerate() {
            let mover = if ply % 2 == 0 { Color::White } else { Color::Black };
            let m = San::from_ascii(s.as_bytes()).unwrap().to_move(&pos).unwrap();
            if mover == color {
                if let Some(ls) = learn_move.get(&(color, pos_key(&pos))) {
                    if ls != s {
                        let lm = San::from_ascii(ls.as_bytes()).unwrap().to_move(&pos).unwrap();
                        let learn_uci = UciMove::from_move(lm, CastlingMode::Standard).to_string();
                        let mut a = l.ucis[..=ply].join(" ");
                        let mut b = l.ucis[..ply].to_vec();
                        b.push(learn_uci);
                        let b = b.join(" ");
                        let id = l.e.id();
                        let c = Cand { idx, ply, line_san: s.clone(), learn_san: ls.clone(),
                            line_id: format!("E3 {id} line"), learn_id: format!("E3 {id} learn") };
                        if emit_e3 {
                            writeln!(e3_rows, "{}\t{}", c.line_id, std::mem::take(&mut a)).unwrap();
                            writeln!(e3_rows, "{}\t{}", c.learn_id, b).unwrap();
                        }
                        cands.push(c);
                    }
                    break; // only the first Learn position decides
                }
            }
            pos.play_unchecked(m);
        }
    }
    if emit_e3 {
        print!("{e3_rows}");
        return;
    }
    if !write {
        eprintln!("usage: build_excluded -- --e3-positions | --write");
        std::process::exit(2);
    }

    // ── Decide ───────────────────────────────────────────────────────────────────────────────
    let root_names: HashSet<&str> = GroupKey::ALL.iter().map(|&k| family_for_group(k).name).collect();
    let mut reason: BTreeMap<usize, (&'static str, String)> = BTreeMap::new();
    let is_protected = |l: &Line| protected.contains(&(l.e.eco.clone(), l.e.row));
    let color_of = |k: GroupKey| family_for_group(k).player_color();

    for (idx, l) in lines.iter().enumerate() {
        if is_protected(l) { continue; }
        let Some(end) = l.end else { continue };
        // E4
        let is_root = root_names.contains(l.e.name.as_str());
        if l.sans.len() <= 2 && !is_root {
            reason.insert(idx, ("E4", format!("{} plies", l.sans.len())));
            continue;
        }
        // E1
        match l.pack {
            Some(k) if player_view(end, color_of(k)) < E1_PACK => {
                reason.insert(idx, ("E1", format!("learner {:+}", player_view(end, color_of(k)))));
                continue;
            }
            None if end.abs() >= E1_OTHER => {
                reason.insert(idx, ("E1", format!("one side {:+}", end)));
                continue;
            }
            _ => {}
        }
        // E2a
        if FLAVOURS.iter().any(|w| l.e.name.contains(w)) {
            let poor = match l.pack {
                Some(k) => player_view(end, color_of(k)) < E2_POOR_PACK,
                None => end.abs() >= E2_POOR_OTHER,
            };
            if poor {
                reason.insert(idx, ("E2", format!("odd name, eval {:+}", end)));
            }
        }
    }
    // E3
    for c in &cands {
        let l = &lines[c.idx];
        if is_protected(l) || reason.contains_key(&c.idx) { continue; }
        let color = if l.pack == Some(GroupKey::QueensGambit) { Color::White } else { Color::Black };
        let (Some(&a), Some(&b)) = (eval_e3.get(&c.line_id), eval_e3.get(&c.learn_id)) else { continue };
        let delta = player_view(b, color) - player_view(a, color);
        if delta > E3_DELTA {
            reason.insert(c.idx, ("E3", format!("ply {} {} vs Learn {}: {:+} cp for the learner", c.ply + 1, c.line_san, c.learn_san, delta)));
        }
    }
    // E2b: transposition duplicates, kept = first survivor in file order.
    let mut groups: BTreeMap<(String, Option<usize>), Vec<usize>> = BTreeMap::new();
    for (idx, l) in lines.iter().enumerate() {
        if reason.contains_key(&idx) { continue; }
        groups.entry((l.key.clone(), l.pack.map(|p| GroupKey::ALL.iter().position(|&k| k == p).unwrap()))).or_default().push(idx);
    }
    for ((_, _), g) in groups.iter().filter(|(_, g)| g.len() > 1) {
        let keeper = g[0]; // lines are in file order a..e, then row
        for &i in &g[1..] {
            if is_protected(&lines[i]) { continue; }
            reason.insert(i, ("E2", format!("same position as {}", lines[keeper].e.id())));
        }
    }

    // ── Write excluded.tsv ───────────────────────────────────────────────────────────────────
    let mut tsv = String::from("eco\trow\treason\n");
    let mut sorted: Vec<_> = reason.iter().collect();
    sorted.sort_by_key(|(i, _)| (lines[**i].e.eco.clone(), lines[**i].e.row));
    for (i, (code, _)) in &sorted {
        writeln!(tsv, "{}\t{}\t{}", lines[**i].e.eco, lines[**i].e.row, code).unwrap();
    }
    std::fs::write("assets/openings/excluded.tsv", &tsv).unwrap();

    // ── Report ───────────────────────────────────────────────────────────────────────────────
    let mut r = String::new();
    writeln!(r, "# Free-play evaluation report\n").unwrap();
    writeln!(r, "Generated by `cargo run --example build_excluded -- --write` from `scripts/out/eval.csv` (Stockfish, depth 16, centipawns from White's view).\n").unwrap();
    writeln!(r, "## Thresholds\n").unwrap();
    writeln!(r, "| Code | Rule |\n|---|---|").unwrap();
    writeln!(r, "| E1 unsound | pack line: the learner is below {E1_PACK} cp after the line; non-pack line: one side beyond {E1_OTHER} cp |").unwrap();
    writeln!(r, "| E2 dubious | name has {} AND eval poor (pack: learner below {E2_POOR_PACK}; other: abs >= {E2_POOR_OTHER}); or same final position as an earlier entry of the same pack (keep the first in file order) |", FLAVOURS.join(" / ")).unwrap();
    writeln!(r, "| E3 contradicts Learn | QG / Modern line, first Learn position: Learn's move is better for the learner by more than {E3_DELTA} cp |").unwrap();
    writeln!(r, "| E4 too short | 2 plies or fewer, unless the entry is a pack root |").unwrap();
    writeln!(r, "\nLines that belong to Learn ({} dataset lines) are never excluded.\n", protected.len()).unwrap();
    let mut by_code: BTreeMap<&str, usize> = BTreeMap::new();
    for (c, _) in reason.values() { *by_code.entry(c).or_default() += 1; }
    writeln!(r, "## Counts per reason\n\n| Reason | Lines |\n|---|---|").unwrap();
    for c in ["E1", "E2", "E3", "E4"] { writeln!(r, "| {c} | {} |", by_code.get(c).copied().unwrap_or(0)).unwrap(); }
    writeln!(r, "| **Total excluded** | **{}** of {} |", reason.len(), lines.len()).unwrap();
    let distinct: HashSet<&String> = lines.iter().map(|l| &l.key).collect();
    writeln!(r, "\nTransposition duplicates (same final position): {} distinct positions among {} lines, so the dataset has none to merge.", distinct.len(), lines.len()).unwrap();
    writeln!(r, "\n## Per pack\n\n| Pack | Dataset lines | Excluded | Left | E1 | E2 | E3 | E4 |\n|---|---|---|---|---|---|---|---|").unwrap();
    let mut per_pack_rows = Vec::new();
    for &k in GroupKey::ALL {
        let idxs: Vec<usize> = (0..lines.len()).filter(|&i| lines[i].pack == Some(k)).collect();
        let ex = idxs.iter().filter(|i| reason.contains_key(i)).count();
        let n = |c: &str| idxs.iter().filter(|i| reason.get(i).map_or(false, |(x, _)| *x == c)).count();
        writeln!(r, "| {} | {} | {} | {} | {} | {} | {} | {} |", family_for_group(k).name, idxs.len(), ex, idxs.len() - ex, n("E1"), n("E2"), n("E3"), n("E4")).unwrap();
        per_pack_rows.push(format!("(GroupKey::{k:?}, {}, {})", idxs.len(), ex));
    }
    let outside: Vec<usize> = (0..lines.len()).filter(|&i| lines[i].pack.is_none()).collect();
    let ex_out = outside.iter().filter(|i| reason.contains_key(i)).count();
    writeln!(r, "| (no pack: never offered today) | {} | {} | {} | | | | |", outside.len(), ex_out, outside.len() - ex_out).unwrap();
    writeln!(r, "\nPaste into `EXPECTED_PACK_COUNTS` (src/excluded.rs): `{}`\n", per_pack_rows.join(", ")).unwrap();
    // E3: every candidate with its evidence, excluded or not.
    writeln!(r, "## E3 candidates (first deviation from a Learn learner move)\n").unwrap();
    writeln!(r, "{} lines deviate; a line is excluded only when Learn's move is better for the learner by more than {E3_DELTA} cp.\n", cands.len()).unwrap();
    writeln!(r, "| ID | Ply | Line plays | Learn plays | Learn better by (cp) | Excluded |\n|---|---|---|---|---|---|").unwrap();
    for c in &cands {
        let l = &lines[c.idx];
        let color = if l.pack == Some(GroupKey::QueensGambit) { Color::White } else { Color::Black };
        let d = match (eval_e3.get(&c.line_id), eval_e3.get(&c.learn_id)) {
            (Some(&a), Some(&b)) => format!("{:+}", player_view(b, color) - player_view(a, color)),
            _ => "?".into(),
        };
        let ex = reason.get(&c.idx).map_or("no", |(code, _)| if *code == "E3" { "E3" } else { "other reason" });
        writeln!(r, "| {} | {} | {} | {} | {} | {} |", l.e.id(), c.ply + 1, c.line_san, c.learn_san, d, ex).unwrap();
    }
    writeln!(r).unwrap();
    // 20 samples: pack lines first, spread over the reasons.
    writeln!(r, "## 20 sample excluded lines\n\n| ID | Name | Reason | Eval end / 2 plies earlier (cp, White view) | Detail |\n|---|---|---|---|---|").unwrap();
    let mut samples: Vec<usize> = Vec::new();
    for code in ["E1", "E2", "E3", "E4"] {
        let mut of_code: Vec<usize> = reason.iter().filter(|(_, (c, _))| *c == code).map(|(i, _)| *i).collect();
        of_code.sort_by_key(|i| (lines[*i].pack.is_none(), *i)); // pack lines first
        samples.extend(of_code.into_iter().take(5));
    }
    samples.truncate(20);
    for i in samples {
        let l = &lines[i];
        let (c, d) = &reason[&i];
        writeln!(r, "| {} | {} | {c} | {} / {} | {} |", l.e.id(), l.e.name, l.end.map_or("?".into(), |v| format!("{v:+}")), l.prev.map_or("?".into(), |v| format!("{v:+}")), d).unwrap();
    }
    std::fs::write(".agents/eval-report.md", &r).unwrap();
    println!("{r}");
}
