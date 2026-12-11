//! Writes every dataset line as UCI moves for the Stockfish script.
//!
//!     cargo run --example dump_uci > .agents/tmp/lines_uci.tsv
//!
//! Two rows per line: `<ID> end` (the whole line) and `<ID> prev` (the position two plies
//! earlier, or the start position for a line of 2 plies or fewer). Columns: id, UCI moves
//! (castling as king to g/c file). `scripts/eval_positions.py` evaluates them.

use shakmaty::san::San;
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Position};

fn main() {
    for f in ["a", "b", "c", "d", "e"] {
        let tsv = std::fs::read_to_string(format!("assets/openings/{f}.tsv")).unwrap();
        for (i, line) in tsv.lines().skip(1).enumerate() {
            let mut p = line.splitn(3, '\t');
            let (Some(eco), Some(_name), Some(pgn)) = (p.next(), p.next(), p.next()) else { continue };
            let mut pos = Chess::default();
            let mut out = Vec::new();
            for t in pgn.split_whitespace().filter(|t| !t.ends_with('.')) {
                let m = San::from_ascii(t.as_bytes()).unwrap().to_move(&pos).unwrap();
                out.push(UciMove::from_move(m.clone(), CastlingMode::Standard).to_string());
                pos.play_unchecked(m);
            }
            let id = format!("{eco} #{:04}", i + 1);
            let keep = out.len().saturating_sub(2);
            println!("{id} end\t{}", out.join(" "));
            println!("{id} prev\t{}", out[..keep].join(" "));
        }
    }
}
