//! Which free-play packs does the Learn data actually connect to?
//!
//!     cargo run --example pack_audit
//!
//! For every pack: dataset lines, lines whose every ply is a node of that colour's Learn tree
//! ("in tree"), lines whose final position is a Learn position reached in another move order
//! ("transposes"), and which Learn line IDs (W../B..) reach a position that a dataset line of
//! the pack ends on ("evidence").

use shakmaty::san::San;
use shakmaty::{Chess, Color, Position};
use simple_chess::families::{entry_in_group, families};
use simple_chess::openings::OpeningEntry;
use simple_chess::repertoire::repertoire_for_color;
use simple_chess::repertoire_extra::pos_key;
use simple_chess::trainer::extract_lines;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

fn sans(pgn: &str) -> Vec<String> {
    pgn.split_whitespace().filter(|t| !t.ends_with('.')).map(|t| t.to_string()).collect()
}

fn main() {
    let mut entries = Vec::new();
    for f in ["a", "b", "c", "d", "e"] {
        let tsv = std::fs::read_to_string(format!("assets/openings/{f}.tsv")).unwrap();
        for (i, line) in tsv.lines().skip(1).enumerate() {
            let mut p = line.splitn(3, '\t');
            if let (Some(eco), Some(name), Some(pgn)) = (p.next(), p.next(), p.next()) {
                entries.push(OpeningEntry { eco: eco.into(), name: name.into(), pgn: pgn.into(), row: i + 1 });
            }
        }
    }
    // Learn positions per colour: position key -> line IDs passing through it; plus prefix set.
    let mut learn_pos: HashMap<Color, HashMap<String, BTreeSet<String>>> = HashMap::new();
    let mut learn_paths: HashMap<Color, HashSet<Vec<String>>> = HashMap::new();
    for color in [Color::White, Color::Black] {
        let rep = repertoire_for_color(color);
        for line in extract_lines(&rep) {
            let id = line.id(color).to_string();
            let mut pos = Chess::default();
            let mut path = Vec::new();
            for n in &line.nodes {
                let m = San::from_ascii(n.san.as_bytes()).unwrap().to_move(&pos).unwrap();
                pos.play_unchecked(m);
                path.push(n.san.to_string());
                learn_pos.entry(color).or_default().entry(pos_key(&pos)).or_default().insert(id.clone());
                learn_paths.entry(color).or_default().insert(path.clone());
            }
        }
    }
    println!("| Pack | Dataset lines | In Learn tree (every ply) | Ends on a Learn position (any move order) | Learn lines that reach it |");
    println!("|---|---|---|---|---|");
    // Current packs, then the two removed ones (by name prefix), so the removal evidence can be rerun.
    type Pred = Box<dyn Fn(&OpeningEntry) -> bool>;
    let mut packs: Vec<(String, Color, Pred)> = Vec::new();
    for fam in families() {
        let key = fam.key;
        packs.push((fam.name.to_string(), fam.player_color(), Box::new(move |e| entry_in_group(key, e))));
    }
    packs.push(("Italian Game (removed)".into(), Color::White, Box::new(|e| e.name.starts_with("Italian Game"))));
    packs.push(("Caro-Kann Defense (removed)".into(), Color::Black, Box::new(|e| e.name.starts_with("Caro-Kann Defense"))));
    for (name, color, in_pack) in &packs {
        let color = *color;
        let mut total = 0;
        let mut in_tree = 0;
        let mut transposes = 0;
        let mut evidence: BTreeMap<String, usize> = BTreeMap::new();
        for e in entries.iter().filter(|e| in_pack(e)) {
            total += 1;
            let mv = sans(&e.pgn);
            if learn_paths[&color].contains(&mv) {
                in_tree += 1;
            }
            let mut pos = Chess::default();
            let mut ok = true;
            for s in &mv {
                match San::from_ascii(s.as_bytes()).ok().and_then(|x| x.to_move(&pos).ok()) {
                    Some(m) => pos.play_unchecked(m),
                    None => { ok = false; break; }
                }
            }
            if !ok { continue; }
            if let Some(ids) = learn_pos[&color].get(&pos_key(&pos)) {
                transposes += 1;
                for id in ids { *evidence.entry(id.clone()).or_default() += 1; }
            }
        }
        let ev: Vec<String> = evidence.keys().cloned().collect();
        let ev = if ev.len() > 60 { format!("{} lines", ev.len()) } else { ev.join(" ") };
        println!("| {} | {} | {} | {} | {} |", name, total, in_tree, transposes, if ev.is_empty() { "none".into() } else { ev });
    }
}
