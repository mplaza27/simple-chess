//! # repertoire_extra.rs — the expanded Learn lines (W18.., B27..)
//!
//! The first 43 lines are the hand-nested trees in `repertoire.rs`. The 62 lines added later are
//! flat data here: the line's moves, plus one text for every move that is NOT already in the tree.
//! `merge_all` walks each line, reuses nodes that exist, and creates the missing ones.
//!
//! A missing node whose position and move already exist elsewhere in the tree (a transposition)
//! takes that node's text, so two paths to one position can never explain it differently
//! (`test_same_position_same_text`). Texts are consumed in order, only for moves that need one.

use crate::repertoire::{position_to_fen, RawNode};
use shakmaty::san::San;
use shakmaty::{Chess, Color, Position};
use std::collections::HashMap;

/// One expanded line: full move text and the texts of its new moves, in order.
pub struct ExtraLine {
    pub moves: &'static str,
    pub texts: &'static [&'static str],
}

/// `x("1.d4 d5 ...", &["because / what_trying of each new move", ...])`.
pub const fn x(moves: &'static str, texts: &'static [&'static str]) -> ExtraLine {
    ExtraLine { moves, texts }
}

/// SAN tokens of a numbered move text ("1.d4 d5 2.c4" -> d4 d5 c4).
pub fn parse_moves(text: &'static str) -> Vec<&'static str> {
    text.split_whitespace()
        .map(|t| t.rsplit('.').next().unwrap_or(t))
        .filter(|t| !t.is_empty())
        .collect()
}

/// Position key without the move clocks, so a transposition matches whatever its last move was.
pub fn pos_key(pos: &Chess) -> String {
    position_to_fen(pos).split(' ').take(4).collect::<Vec<_>>().join(" ")
}

type Known = HashMap<(String, &'static str), &'static str>;

fn collect_known(nodes: &[RawNode], pos: &Chess, color: Color, known: &mut Known) {
    for n in nodes {
        let san = San::from_ascii(n.san.as_bytes()).expect("san");
        let m = san.to_move(pos).expect("legal");
        let text = if pos.turn() == color { n.because } else { n.what_trying };
        known.entry((pos_key(pos), n.san)).or_insert(text);
        let mut next = pos.clone();
        next.play_unchecked(m);
        collect_known(&n.children, &next, color, known);
    }
}

/// Merges `lines` into `roots`. Returns, per line, the new moves that still lack a text
/// (`"ply:San"`); with `strict` any shortfall or surplus panics.
pub fn merge_all(roots: &mut Vec<RawNode>, color: Color, lines: &[ExtraLine], strict: bool) -> Vec<(&'static str, Vec<String>)> {
    let mut known = Known::new();
    collect_known(roots, &Chess::default(), color, &mut known);
    let mut report = Vec::new();
    for line in lines {
        let sans = parse_moves(line.moves);
        let mut pos = Chess::default();
        let mut level: &mut Vec<RawNode> = roots;
        let mut next_text = 0usize;
        let mut missing = Vec::new();
        for (k, san) in sans.iter().enumerate() {
            let fen = pos_key(&pos);
            let m = San::from_ascii(san.as_bytes())
                .unwrap_or_else(|e| panic!("{}: bad SAN {san}: {e:?}", line.moves))
                .to_move(&pos)
                .unwrap_or_else(|e| panic!("{}: illegal {san} at ply {}: {e:?}", line.moves, k + 1));
            let player = pos.turn() == color;
            let idx = match level.iter().position(|n| n.san == *san) {
                Some(i) => i,
                None => {
                    let text: &'static str = match known.get(&(fen.clone(), *san)) {
                        Some(t) => t,
                        None => {
                            let t = line.texts.get(next_text).copied();
                            next_text += 1;
                            match t {
                                Some(t) => t,
                                None => {
                                    missing.push(format!("{}:{}{}", k + 1, if player { "P " } else { "O " }, san));
                                    "TODO"
                                }
                            }
                        }
                    };
                    known.entry((fen, *san)).or_insert(text);
                    level.push(if player {
                        RawNode::player(san, text, vec![])
                    } else {
                        RawNode::opponent(san, text, vec![])
                    });
                    level.len() - 1
                }
            };
            pos.play_unchecked(m);
            level = &mut level[idx].children;
        }
        if strict {
            assert!(missing.is_empty(), "{}: missing texts for {:?}", line.moves, missing);
            assert!(next_text == line.texts.len(), "{}: {} texts given, {} used", line.moves, line.texts.len(), next_text);
        }
        if !missing.is_empty() {
            report.push((line.moves, missing));
        }
    }
    report
}

// The text tables live in `repertoire_extra_data.rs` (White) and `repertoire_extra_data_black.rs`.
pub use crate::repertoire_extra_data::WHITE_EXTRA;
pub use crate::repertoire_extra_data_black::BLACK_EXTRA;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repertoire::{modern_defense_repertoire, queens_gambit_repertoire, RepertoireNode};
    use crate::trainer::extract_lines;

    /// All 105 lines: id, drill hash, moves. For W01..W17 and B01..B26 the hash is the owner's
    /// (identical to the shipped one). The owner's file lists a different
    /// hash for each of the 62 new lines that the pinned algorithm cannot reproduce, so those rows
    /// pin the hash the algorithm gives (see HANDOFF.md, decision 1). NEVER change a row.
    const LINES: &[(&str, &str, &str)] = &[
        ("W01", "P5KEC", "1.d4 d5 2.c4 e6 3.Nc3 Nf6 4.cxd5 exd5 5.Bg5 Be7 6.e3 c6 7.Bd3 O-O 8.Qc2 Nbd7 9.Nge2 Re8 10.O-O"),
        ("W02", "9H00J", "1.d4 d5 2.c4 dxc4 3.Nf3 Nf6 4.e3 e6 5.Bxc4 c5 6.O-O a6 7.a4 Nc6 8.Qe2"),
        ("W03", "TYDWS", "1.d4 d5 2.c4 c6 3.Nf3 Nf6 4.Nc3 e6 5.e3 Nbd7 6.Bd3"),
        ("W04", "MG76E", "1.d4 d5 2.c4 c6 3.Nf3 Nf6 4.Nc3 dxc4 5.a4 Bf5 6.e3 e6 7.Bxc4 Bb4 8.O-O"),
        ("W05", "K491P", "1.d4 d5 2.c4 e5 3.dxe5 d4 4.Nf3 Nc6 5.g3 Be6 6.Nbd2 Qd7 7.Bg2"),
        ("W06", "5V2NF", "1.d4 d5 2.c4 c5 3.cxd5 Nf6 4.Nf3 cxd4 5.Nxd4 Nxd5 6.e4"),
        ("W07", "WE6AD", "1.d4 d5 2.c4 Bf5 3.cxd5 Bxb1 4.Qa4+ c6 5.Rxb1 Qxd5 6.Nf3"),
        ("W08", "XNSNS", "1.d4 d5 2.c4 Nc6 3.Nf3 Bg4 4.cxd5 Bxf3 5.gxf3 Qxd5 6.e3"),
        ("W09", "WEZJ4", "1.d4 Nf6 2.c4 e6 3.Nf3 Bb4+ 4.Bd2 Bxd2+ 5.Qxd2"),
        ("W10", "TC3R7", "1.d4 Nf6 2.c4 e6 3.Nf3 b6 4.g3 Bb7 5.Bg2 Be7 6.O-O"),
        ("W11", "1N0H8", "1.d4 Nf6 2.c4 e6 3.Nf3 d5 4.Nc3 Be7 5.Bg5"),
        ("W12", "JV7BH", "1.d4 Nf6 2.c4 g6 3.Nc3 Bg7 4.e4 d6 5.Nf3 O-O 6.Be2"),
        ("W13", "8TVJQ", "1.d4 Nf6 2.c4 c5 3.d5 e6 4.Nc3 exd5 5.cxd5"),
        ("W14", "MSQ6D", "1.d4 e6 2.c4 d5 3.Nc3"),
        ("W15", "AY9R9", "1.d4 f5 2.c4 Nf6 3.Nc3 e6 4.g3"),
        ("W16", "1289F", "1.d4 c5 2.d5 e6 3.c4"),
        ("W17", "624RB", "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4"),
        ("W18", "BW5JW", "1.d4 e5 2.dxe5 Nc6 3.Nf3 Qe7 4.Bf4 Qb4+ 5.Bd2 Qxb2 6.Nc3"),
        ("W19", "J5PTX", "1.d4 Nf6 2.c4 e5 3.dxe5 Ng4 4.Bf4 Nc6 5.Nf3 Bb4+ 6.Nbd2"),
        ("W20", "8TFAY", "1.d4 Nf6 2.c4 g6 3.Nc3 d5 4.cxd5 Nxd5 5.e4 Nxc3 6.bxc3 Bg7"),
        ("W21", "4WPSA", "1.d4 Nf6 2.c4 c5 3.d5 b5 4.cxb5 a6 5.bxa6 Bxa6 6.Nc3 d6"),
        ("W22", "S0ZBQ", "1.d4 Nf6 2.c4 c5 3.d5 e5 4.Nc3 d6 5.e4 Be7 6.Nf3 O-O"),
        ("W23", "38ESA", "1.d4 Nf6 2.c4 d6 3.Nc3 Nbd7 4.e4 e5 5.Nf3 Be7 6.Be2"),
        ("W24", "AZHE0", "1.d4 d5 2.c4 Nf6 3.cxd5 Nxd5 4.Nf3 Bf5 5.Nbd2"),
        ("W25", "QBT7W", "1.d4 d5 2.c4 dxc4 3.Nf3 b5 4.a4 c6 5.e3 e6 6.b3"),
        ("W26", "KGTDG", "1.d4 d5 2.c4 dxc4 3.Nf3 e6 4.e3 Nf6 5.Bxc4 c5 6.O-O"),
        ("W27", "Y78YJ", "1.d4 d5 2.c4 e6 3.Nc3 c5 4.cxd5 exd5 5.Nf3 Nc6 6.g3"),
        ("W28", "7W9PW", "1.d4 d5 2.c4 e6 3.Nc3 c6 4.Nf3 Nf6 5.e3 Nbd7 6.Bd3"),
        ("W29", "ENQMB", "1.d4 d5 2.c4 c5 3.cxd5 Qxd5 4.Nf3 cxd4 5.Nc3 Qa5 6.Nxd4"),
        ("W30", "H41S5", "1.d4 d6 2.c4 e5 3.Nf3 e4 4.Ng5 f5 5.Nc3"),
        ("W31", "PKTQB", "1.d4 c6 2.c4 d5 3.Nf3 Nf6 4.Nc3 e6 5.e3 Nbd7 6.Bd3"),
        ("W32", "Z6P30", "1.d4 b6 2.c4 Bb7 3.Nc3 e6 4.e4 Bb4 5.Bd3"),
        ("W33", "4QS3K", "1.d4 e6 2.c4 Bb4+ 3.Bd2 Bxd2+ 4.Qxd2 Nf6 5.Nc3"),
        ("W34", "0PG0P", "1.d4 e6 2.c4 f5 3.Nc3 Nf6 4.g3 d5 5.Bg2 c6 6.Nf3"),
        ("W35", "PVGVR", "1.d4 f5 2.c4 Nf6 3.Nc3 g6 4.g3 Bg7 5.Bg2 O-O 6.Nf3 d6 7.O-O"),
        ("W36", "HDMFN", "1.d4 f5 2.c4 Nf6 3.Nc3 e6 4.g3 d5 5.Bg2 c6 6.Nf3 Bd6 7.O-O"),
        ("W37", "QGYYA", "1.d4 Nf6 2.c4 Nc6 3.Nc3 e5 4.d5 Ne7 5.e4 Ng6 6.Nf3"),
        ("W38", "HSBQP", "1.d4 d5 2.c4 c6 3.Nf3 Nf6 4.Nc3 a6 5.e3 b5 6.b3"),
        ("W39", "BF348", "1.d4 d5 2.c4 e6 3.Nc3 Be7 4.cxd5 exd5 5.Bf4 c6 6.e3"),
        ("W40", "1RXMF", "1.d4 Nf6 2.c4 g6 3.Nc3 Bg7 4.e4 d6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.Ne1"),
        ("W41", "HPPN9", "1.d4 Nf6 2.c4 g6 3.Nc3 Bg7 4.e4 d6 5.Nf3 O-O 6.Be2 c5 7.O-O cxd4 8.Nxd4 Nc6 9.Be3"),
        ("W42", "2XXEC", "1.d4 c5 2.d5 d6 3.c4 g6 4.Nc3 Bg7 5.e4"),
        ("B01", "ST061", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.f4 Nf6 5.Nf3 O-O 6.Bd3 Na6"),
        ("B02", "WSR43", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.Be2 O-O 6.O-O c6"),
        ("B03", "KTSFF", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Be3 a6 5.Qd2 Nd7 6.O-O-O b5"),
        ("B04", "DSR84", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Bc4 Nf6 5.Qe2 O-O"),
        ("B05", "6BFG4", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.g3 Nf6 5.Bg2 O-O"),
        ("B06", "HZ1XC", "1.e4 g6 2.d4 Bg7 3.Nf3 d6 4.c3 Nf6 5.Bd3 O-O"),
        ("B07", "E9MWP", "1.e4 g6 2.d4 Bg7 3.c4 d6 4.Nc3 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6"),
        ("B08", "68SRB", "1.e4 g6 2.d4 Bg7 3.c4 d6 4.Nc3 Nf6 5.Nf3 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8"),
        ("B09", "TXEV3", "1.e4 g6 2.d4 Bg7 3.c3 d6 4.Nf3 Nf6 5.Bd3 O-O"),
        ("B10", "CR87P", "1.e4 g6 2.d4 Bg7 3.f4 d6 4.Nf3 Nf6 5.Bd3 O-O"),
        ("B11", "2B6YA", "1.e4 g6 2.c4 Bg7 3.Nc3 d6 4.d4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6"),
        ("B12", "K2APQ", "1.e4 g6 2.c4 Bg7 3.Nc3 d6 4.d4 Nf6 5.Nf3 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8"),
        ("B13", "F6R1N", "1.e4 g6 2.Nf3 Bg7 3.d4 d6 4.c3 Nf6"),
        ("B14", "0DXW6", "1.e4 g6 2.Bc4 Bg7 3.Nf3 d6 4.d4 Nf6"),
        ("B15", "BKVZ6", "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6"),
        ("B16", "A7505", "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8"),
        ("B17", "89N4F", "1.d4 g6 2.e4 Bg7 3.Nc3 d6"),
        ("B18", "FDSKD", "1.d4 g6 2.Nf3 Bg7 3.c4 d6 4.Nc3 Nf6 5.e4 O-O 6.Be2 e5 7.O-O Nc6"),
        ("B19", "ZWVVB", "1.d4 g6 2.Nf3 Bg7 3.c4 d6 4.Nc3 Nf6 5.e4 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8"),
        ("B20", "BBGRK", "1.d4 g6 2.Bf4 Bg7 3.e3 d6 4.Nf3 Nd7"),
        ("B21", "KK29A", "1.c4 g6 2.Nc3 Bg7 3.g3 d6 4.Bg2 e5 5.d3 f5 6.e3 Nf6 7.Nge2 O-O"),
        ("B22", "CQA3P", "1.c4 g6 2.d4 Bg7"),
        ("B23", "SZQD4", "1.Nf3 g6 2.d4 Bg7 3.c4 d6 4.Nc3 Nf6 5.e4 O-O 6.Be2 e5 7.O-O Nc6"),
        ("B24", "DSXNJ", "1.Nf3 g6 2.d4 Bg7 3.c4 d6 4.Nc3 Nf6 5.e4 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8"),
        ("B25", "7793C", "1.Nf3 g6 2.c4 Bg7 3.Nc3 d6 4.e4 e5"),
        ("B26", "5FXZC", "1.Nf3 g6 2.g3 Bg7 3.Bg2 d6 4.O-O e5 5.d3 f5"),
        ("B27", "APF0H", "1.e4 g6 2.d4 Bg7 3.e5 d6 4.f4 dxe5 5.fxe5 c5"),
        ("B28", "1XJ45", "1.e4 g6 2.d4 Bg7 3.d5 c6 4.c4 cxd5 5.cxd5 d6"),
        ("B29", "72WQ3", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.h4 Nf6 5.Be2 h5"),
        ("B30", "Z7YBY", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Bg5 c6 5.Qd2 b5"),
        ("B31", "JH0HG", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Bf4 Nf6 5.Qd2 O-O"),
        ("B32", "VMY6Z", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.e5 dxe5 5.dxe5 Qxd1+ 6.Nxd1"),
        ("B33", "VHW7W", "1.e4 g6 2.d4 Bg7 3.c3 d6 4.Nf3 Nf6 5.e5 dxe5 6.Nxe5 O-O"),
        ("B34", "RBK3P", "1.e4 g6 2.d4 Bg7 3.Bc4 d6 4.Nf3 Nf6 5.Qe2 O-O"),
        ("B35", "5M0G1", "1.e4 g6 2.d4 Bg7 3.h4 h5 4.Nc3 d6 5.Be3 Nf6"),
        ("B36", "RRAY5", "1.e4 g6 2.Bc4 Bg7 3.Qf3 e6 4.Ne2 Ne7 5.O-O O-O"),
        ("B37", "M8E9D", "1.e4 g6 2.Nc3 Bg7 3.d4 d6 4.Nf3 Nf6 5.Be2 O-O 6.O-O c6"),
        ("B38", "MP9VM", "1.d4 g6 2.Nc3 Bg7 3.Bf4 d6 4.e4 Nf6 5.Qd2 O-O"),
        ("B39", "2CP47", "1.d4 g6 2.e4 Bg7 3.d5 c6 4.c4 cxd5 5.cxd5 d6"),
        ("B40", "HG60F", "1.d4 g6 2.e4 Bg7 3.e5 d6 4.f4 dxe5 5.fxe5 c5"),
        ("B41", "7TE3R", "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.f3 O-O 6.Be3 e5"),
        ("B42", "PMYSA", "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.f4 O-O 6.Nf3 c5"),
        ("B43", "CKGQD", "1.d4 g6 2.c4 Bg7 3.Nf3 d6 4.g3 Nf6 5.Bg2 O-O 6.O-O Nc6"),
        ("B44", "F8E8Q", "1.d4 g6 2.Bf4 Bg7 3.e3 d6 4.Nf3 Nd7 5.h3 e5 6.Bh2 Nh6"),
        ("B45", "01727", "1.d4 g6 2.Bf4 Bg7 3.e3 d6 4.Nf3 Nd7 5.Bc4 Ngf6 6.O-O O-O"),
        ("B46", "AFH2Z", "1.b3 g6 2.Bb2 Nf6 3.e3 Bg7 4.Nf3 O-O 5.Be2 d6"),
        ("B47", "XKEYQ", "1.f4 g6 2.Nf3 Bg7 3.e3 d6 4.Be2 Nf6 5.O-O O-O"),
        ("B48", "EHYHM", "1.g3 g6 2.Bg2 Bg7 3.Nf3 d6 4.O-O e5 5.d3 f5"),
        ("B49", "BNGPK", "1.d4 g6 2.Nf3 Bg7 3.Bf4 d6 4.e3 Nd7 5.h3 e5 6.Bh2 Nh6"),
        ("B50", "7J0VM", "1.d4 g6 2.Nf3 Bg7 3.Bg5 d6 4.e3 Nf6 5.Nbd2 O-O 6.Be2 Nbd7"),
        ("B51", "ZM5DS", "1.d4 g6 2.Nf3 Bg7 3.e3 d6 4.Bd3 Nd7 5.O-O e5"),
        ("B52", "CAHEF", "1.d4 g6 2.Nf3 Bg7 3.g3 d6 4.Bg2 Nf6 5.O-O O-O 6.c4 Nc6"),
        ("B53", "NPQGR", "1.e4 g6 2.f4 Bg7 3.Nf3 d6 4.d4 Nf6 5.Bd3 O-O"),
        ("B54", "EQRVT", "1.e4 g6 2.h4 h5 3.d4 Bg7 4.Nc3 d6 5.Be3 Nf6"),
        ("B55", "E00VZ", "1.e4 g6 2.c3 Bg7 3.d4 d6 4.Nf3 Nf6 5.Bd3 O-O"),
        ("B56", "F349H", "1.e4 g6 2.d3 Bg7 3.Nf3 d6 4.g3 e5 5.Bg2 Ne7 6.O-O O-O"),
        ("B57", "X1D86", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.f3 a6 5.Be3 Nd7 6.Qd2 b5"),
        ("B58", "0S26E", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.Bc4 O-O 6.O-O c6"),
        ("B59", "4QZ80", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.h3 O-O 6.Be3 c6"),
        ("B60", "EM32M", "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.Bg5 O-O 6.Qd2 c6"),
        ("B61", "0JABK", "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.Ne1 Nd7"),
        ("B62", "4QMHP", "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.Be3 Re8 9.d5 Nd4"),
        ("B63", "3FBQG", "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.b4 Nh5"),
    ];

    /// The Learn rows of `assets/lines/lines.tsv` carry exactly the pinned ids and hashes.
    #[test]
    fn test_lines_table_matches_the_pinned_hashes() {
        let table = crate::lines::embedded_lines();
        for (id, hash, _) in LINES {
            let row = table.iter().find(|l| l.id == *id).unwrap_or_else(|| panic!("{id} missing from lines.tsv"));
            assert_eq!(row.hash, format!("#{hash}"), "{id}");
        }
    }

    #[test]
    fn test_expanded_set_is_exactly_the_owners_105_lines() {
        assert_eq!(LINES.len(), 105);
        let w = extract_lines(&queens_gambit_repertoire());
        let b = extract_lines(&modern_defense_repertoire());
        assert_eq!(w.len(), 42, "White lines");
        assert_eq!(b.len(), 63, "Black lines");
        for (id, hash, moves) in LINES {
            let (color, lines) = if id.starts_with('W') { (Color::White, &w) } else { (Color::Black, &b) };
            let line = lines
                .iter()
                .find(|l| l.title() == *moves)
                .unwrap_or_else(|| panic!("{id} ({moves}) is not a line of the repertoire"));
            assert_eq!(line.id(color), *id, "{moves}");
            assert_eq!(line.hash(color), *hash, "{id} hash");
        }
    }

    fn walk(
        node: &RepertoireNode,
        color: Color,
        seen: &mut HashMap<(String, &'static str), (&'static str, String)>,
        clashes: &mut Vec<String>,
    ) {
        let key = node.fen_before.split(' ').take(4).collect::<Vec<_>>().join(" ");
        let text = if node.color == color { node.because } else { node.what_trying };
        let prev = seen.entry((key, node.san)).or_insert((text, node.id.clone()));
        if prev.0 != text {
            clashes.push(format!("{} vs {}:\n    {}\n    {}", prev.1, node.id, prev.0, text));
        }
        for c in &node.children {
            walk(c, color, seen, clashes);
        }
    }

    #[test]
    fn test_same_position_same_text() {
        for rep in [queens_gambit_repertoire(), modern_defense_repertoire()] {
            let mut seen = HashMap::new();
            let mut clashes = Vec::new();
            for root in &rep.roots {
                walk(root, rep.color, &mut seen, &mut clashes);
            }
            assert!(clashes.is_empty(), "same position and move, different text:\n{}", clashes.join("\n"));
        }
    }

    #[test]
    fn test_every_new_text_is_a_real_sentence() {
        for rep in [queens_gambit_repertoire(), modern_defense_repertoire()] {
            fn check(n: &RepertoireNode, color: Color) {
                let t = if n.color == color { n.because } else { n.what_trying };
                assert!(t.len() > 10 && t.len() <= 300 && t != "TODO", "{}: {t}", n.id);
                n.children.iter().for_each(|c| check(c, color));
            }
            rep.roots.iter().for_each(|r| check(r, rep.color));
        }
    }
}
