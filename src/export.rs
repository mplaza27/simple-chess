//! # export.rs — the "Copy board" text
//!
//! Pure: no UI, no browser. A screen fills an [`ExportCtx`] (the opening, the side the learner
//! plays and the UCI moves so far from the start position) and [`export_text`] replays them and
//! returns a plain-text block followed by a JSON block, ready to paste into an AI chat.
//!
//! In an active drill/pool run the book answer must not leak: leave `book_moves` as `None`
//! and the export carries no `bookMoves` and no explanation text. Study passes `Some(..)`.

use std::collections::BTreeMap;

use serde::Serialize;
use shakmaty::fen::Fen;
use shakmaty::san::San;
use shakmaty::{CastlingMode, Chess, Color, EnPassantMode, Move, Position, Role};

/// Who the opponent is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opponent {
    /// Free play: the engine, with the rating level chosen on the setup screen.
    Engine(u16),
    /// A book line: the opponent's moves are the line's replies.
    Book,
}

/// Everything a screen knows that the export needs.
#[derive(Clone, Debug)]
pub struct ExportCtx {
    /// Variant / line name, e.g. "Queen's Gambit Declined".
    pub opening: String,
    /// Line id: `W07` / `B12` for the trainer, `D35 #0412` for free play.
    pub line_id: Option<String>,
    /// Drill hash including `#`, e.g. `#K7Q2M`, when in a drill or pool run.
    pub drill_hash: Option<String>,
    /// The side the learner plays.
    pub player: Color,
    pub opponent: Opponent,
    /// Moves so far from the start position, UCI (`e2e4`; castling as king to g/c file, or
    /// king-to-rook; a promotion without a letter means queen).
    pub moves: Vec<String>,
    /// Book move(s) for the current position, UCI. `None` hides them (active drill).
    pub book_moves: Option<Vec<String>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MoveJson {
    ply: usize,
    san: String,
    uci: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportJson {
    opening: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    line_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drill_hash: Option<String>,
    player_color: &'static str,
    fen: String,
    moves: Vec<MoveJson>,
    board: BTreeMap<String, String>,
    turn: &'static str,
    side_to_move: &'static str,
    legal_moves: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    book_moves: Option<Vec<String>>,
    source: &'static str,
}

fn colour_name(c: Color) -> &'static str {
    if c == Color::White { "white" } else { "black" }
}

fn colour_title(c: Color) -> &'static str {
    if c == Color::White { "White" } else { "Black" }
}

fn role_letter(r: Role) -> char {
    match r {
        Role::Pawn => 'P',
        Role::Knight => 'N',
        Role::Bishop => 'B',
        Role::Rook => 'R',
        Role::Queen => 'Q',
        Role::King => 'K',
    }
}

/// Finds the legal move for `uci`: an exact match first, then the same from/to squares
/// (castling reported as king -> rook, a promotion without a letter prefers the queen).
fn find_move(pos: &Chess, uci: &str) -> Option<Move> {
    let legal = pos.legal_moves();
    if let Some(m) = legal.iter().find(|m| m.to_uci(CastlingMode::Standard).to_string() == uci) {
        return Some(m.clone());
    }
    let from = uci.get(0..2)?;
    let to = uci.get(2..4)?;
    legal
        .iter()
        .filter(|m| {
            m.from().map(|s| s.to_string()).as_deref() == Some(from) && m.to().to_string() == to
        })
        .find(|m| matches!(m.promotion(), None | Some(Role::Queen)))
        .cloned()
}

/// "1. d4 d5 2. c4": `sans[0]` is White's first move.
fn movetext(sans: &[String]) -> String {
    let mut out = Vec::new();
    for (i, san) in sans.iter().enumerate() {
        if i % 2 == 0 {
            out.push(format!("{}. {}", i / 2 + 1, san));
        } else {
            out.push(san.clone());
        }
    }
    out.join(" ")
}

/// The export block: plain text, then a fenced JSON block. Moves that do not replay are dropped
/// (and everything after them).
pub fn export_text(ctx: &ExportCtx) -> String {
    let mut pos = Chess::default();
    let mut sans: Vec<String> = Vec::new();
    let mut moves_json: Vec<MoveJson> = Vec::new();
    for uci in &ctx.moves {
        let Some(m) = find_move(&pos, uci) else { break };
        let san = San::from_move(&pos, m.clone()).to_string();
        let canon = m.to_uci(CastlingMode::Standard).to_string();
        pos.play_unchecked(m);
        sans.push(san.clone());
        moves_json.push(MoveJson { ply: sans.len(), san, uci: canon });
    }

    let player = ctx.player;
    let other = !player;
    let turn = pos.turn();
    let fen = Fen::from_position(&pos, EnPassantMode::Legal).to_string();
    let fullmove = pos.fullmoves().get();

    // Which plies belong to the opponent: White moves are the even indexes.
    let opp_parity = if other == Color::White { 0 } else { 1 };
    let opponent_text = match &ctx.opponent {
        Opponent::Engine(r) => format!("engine ~{r}"),
        Opponent::Book => {
            let theirs: Vec<&str> = sans
                .iter()
                .enumerate()
                .filter(|(i, _)| i % 2 == opp_parity)
                .map(|(_, s)| s.as_str())
                .collect();
            if theirs.is_empty() { "(no moves yet)".to_string() } else { theirs.join(", ") }
        }
    };

    let ids: Vec<String> = ctx.line_id.iter().chain(ctx.drill_hash.iter()).cloned().collect();
    let name = if ids.is_empty() { ctx.opening.clone() } else { format!("{} ({})", ctx.opening, ids.join(", ")) };
    let moves_line = if sans.is_empty() { "(none yet)".to_string() } else { movetext(&sans) };

    let mut board = BTreeMap::new();
    for (sq, piece) in pos.board().iter() {
        let c = if piece.color == Color::White { 'w' } else { 'b' };
        board.insert(sq.to_string(), format!("{c}{}", role_letter(piece.role)));
    }
    let legal_moves: Vec<String> =
        pos.legal_moves().iter().map(|m| m.to_uci(CastlingMode::Standard).to_string()).collect();

    let json = ExportJson {
        opening: ctx.opening.clone(),
        line_id: ctx.line_id.clone(),
        drill_hash: ctx.drill_hash.clone(),
        player_color: colour_name(player),
        fen: fen.clone(),
        moves: moves_json,
        board,
        turn: colour_name(turn),
        side_to_move: if turn == player { "player" } else { "opponent" },
        legal_moves,
        book_moves: ctx.book_moves.clone(),
        source: "simple-chess",
    };
    let json = serde_json::to_string_pretty(&json).unwrap_or_else(|_| "{}".to_string());

    format!(
        "Opening: {name}\n\
         I am playing: {me}\n\
         Opponent ({them}) is playing: {opponent_text}\n\
         Moves so far (SAN): {moves_line}\n\
         Next to move: {turn_t}   Move number: {fullmove}\n\
         FEN: {fen}\n\
         Question for the AI: What are the ideas, plans and typical mistakes in this position for {me}?\n\
         \n\
         ```json\n{json}\n```\n",
        me = colour_title(player),
        them = colour_title(other),
        turn_t = colour_title(turn),
    )
}

/// Pulls the JSON block back out of an export (used by the tests; handy for tools too).
pub fn json_block(text: &str) -> Option<&str> {
    let start = text.find("```json\n")? + "```json\n".len();
    let end = text[start..].find("\n```")? + start;
    Some(&text[start..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(player: Color, moves: &[&str]) -> ExportCtx {
        ExportCtx {
            opening: "Queen's Gambit".into(),
            line_id: Some("W07".into()),
            drill_hash: None,
            player,
            opponent: Opponent::Book,
            moves: moves.iter().map(|s| s.to_string()).collect(),
            book_moves: None,
        }
    }

    fn json(text: &str) -> serde_json::Value {
        serde_json::from_str(json_block(text).expect("json block")).expect("valid json")
    }

    #[test]
    fn free_play_has_engine_opponent_and_exact_header() {
        let mut c = ctx(Color::White, &["d2d4", "d7d5", "c2c4"]);
        c.opponent = Opponent::Engine(1500);
        c.line_id = Some("D35 #0412".into());
        let t = export_text(&c);
        let lines: Vec<&str> = t.lines().collect();
        assert_eq!(lines[0], "Opening: Queen's Gambit (D35 #0412)");
        assert_eq!(lines[1], "I am playing: White");
        assert_eq!(lines[2], "Opponent (Black) is playing: engine ~1500");
        assert_eq!(lines[3], "Moves so far (SAN): 1. d4 d5 2. c4");
        assert_eq!(lines[4], "Next to move: Black   Move number: 2");
        assert_eq!(lines[5], "FEN: rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR b KQkq - 0 2");
        assert_eq!(
            lines[6],
            "Question for the AI: What are the ideas, plans and typical mistakes in this position for White?"
        );
        let j = json(&t);
        assert_eq!(j["source"], "simple-chess");
        assert_eq!(j["playerColor"], "white");
        assert_eq!(j["turn"], "black");
        assert_eq!(j["sideToMove"], "opponent");
        assert_eq!(j["moves"].as_array().unwrap().len(), 3);
        assert_eq!(j["moves"][2]["san"], "c4");
        assert_eq!(j["moves"][2]["uci"], "c2c4");
        assert_eq!(j["moves"][2]["ply"], 3);
        assert_eq!(j["board"]["d4"], "wP");
        assert_eq!(j["board"]["d8"], "bQ");
        assert_eq!(j["board"].as_object().unwrap().len(), 32);
        assert!(j["legalMoves"].as_array().unwrap().iter().any(|m| m == "c7c6"));
    }

    #[test]
    fn drill_hides_the_book_answer_and_shows_hash() {
        let mut c = ctx(Color::White, &["d2d4", "d7d5"]);
        c.drill_hash = Some("#K7Q2M".into());
        let t = export_text(&c);
        assert!(t.starts_with("Opening: Queen's Gambit (W07, #K7Q2M)\n"));
        assert!(t.contains("Opponent (Black) is playing: d5\n"));
        let j = json(&t);
        assert!(j.get("bookMoves").is_none());
        assert_eq!(j["drillHash"], "#K7Q2M");
        assert_eq!(j["lineId"], "W07");
        assert!(!t.contains("because"));
    }

    #[test]
    fn study_includes_book_moves() {
        let mut c = ctx(Color::White, &["d2d4", "d7d5"]);
        c.book_moves = Some(vec!["c2c4".into()]);
        let j = json(&export_text(&c));
        assert_eq!(j["bookMoves"], serde_json::json!(["c2c4"]));
    }

    #[test]
    fn pool_run_with_no_moves_yet() {
        let mut c = ctx(Color::Black, &[]);
        c.line_id = Some("B03".into());
        c.drill_hash = Some("#ABCDE".into());
        let t = export_text(&c);
        assert!(t.contains("Opening: Queen's Gambit (B03, #ABCDE)"));
        assert!(t.contains("Opponent (White) is playing: (no moves yet)"));
        assert!(t.contains("Moves so far (SAN): (none yet)"));
        assert!(t.contains("Next to move: White   Move number: 1"));
        assert!(t.contains("FEN: rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"));
        let j = json(&t);
        assert_eq!(j["sideToMove"], "opponent");
        assert_eq!(j["moves"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn black_perspective_lists_white_moves_as_the_opponents() {
        let c = ctx(Color::Black, &["e2e4", "g7g6", "d2d4", "f8g7"]);
        let t = export_text(&c);
        assert!(t.contains("I am playing: Black"));
        assert!(t.contains("Opponent (White) is playing: e4, d4\n"));
        assert!(t.contains("Moves so far (SAN): 1. e4 g6 2. d4 Bg7\n"));
        assert!(t.contains("Next to move: White   Move number: 3"));
        assert!(t.contains("typical mistakes in this position for Black?"));
        let j = json(&t);
        assert_eq!(j["playerColor"], "black");
        assert_eq!(j["sideToMove"], "opponent");
    }

    #[test]
    fn castling_and_promotion_san() {
        // Both castling spellings (king to g-file, king to rook) give O-O.
        for castle in ["e1g1", "e1h1"] {
            let c = ctx(Color::White, &["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "g8f6", castle]);
            let t = export_text(&c);
            assert!(t.contains("Moves so far (SAN): 1. e4 e5 2. Nf3 Nc6 3. Bc4 Nf6 4. O-O\n"), "{t}");
            assert_eq!(json(&t)["moves"][6]["uci"], "e1g1");
        }
        // Promotion: with the letter and without (queen is the default).
        let promo = ["a2a4", "b7b5", "a4b5", "a7a6", "b5a6", "c8b7", "a6a7", "b7c6", "a7b8q"];
        for last in ["a7b8q", "a7b8"] {
            let mut m: Vec<String> = promo.iter().map(|s| s.to_string()).collect();
            *m.last_mut().unwrap() = last.to_string();
            let c = ExportCtx { moves: m, ..ctx(Color::White, &[]) };
            let t = export_text(&c);
            assert!(t.contains("5. axb8=Q"), "{t}");
            let j = json(&t);
            assert_eq!(j["moves"].as_array().unwrap().len(), 9);
            assert_eq!(j["moves"][8]["uci"], "a7b8q");
        }
    }

    #[test]
    fn illegal_move_stops_the_replay() {
        let t = export_text(&ctx(Color::White, &["e2e4", "e2e4", "d7d5"]));
        assert!(t.contains("Moves so far (SAN): 1. e4\n"));
    }

    #[test]
    fn json_keys_come_out_in_a_stable_order() {
        let mut c = ctx(Color::White, &["e2e4"]);
        c.drill_hash = Some("#K7Q2M".into());
        c.book_moves = Some(vec!["e7e5".into()]);
        let t = export_text(&c);
        let raw = json_block(&t).unwrap();
        let keys = ["opening", "lineId", "drillHash", "playerColor", "fen", "moves", "board", "turn",
                    "sideToMove", "legalMoves", "bookMoves", "source"];
        let mut last = 0;
        for k in keys {
            let at = raw.find(&format!("\n  \"{k}\"")).unwrap_or_else(|| panic!("missing {k}"));
            assert!(at > last, "{k} out of order");
            last = at;
        }
        assert_eq!(t, export_text(&c));
    }
}
