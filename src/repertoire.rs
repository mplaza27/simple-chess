//! # repertoire.rs — Repertoire Data & Tree Structures
//!
//! Pure data and functions representing the two curated repertoires:
//! 1. **White**: Queen's Gambit (1.d4 2.c4, with single prepared answers to all main Black replies)
//! 2. **Black**: Modern Defense (...g6, ...Bg7, ...d6 setup against 1.e4, 1.d4, 1.c4, 1.Nf3)
//!
//! Every player move has a clear 'because' thought-process explanation.
//! Every opponent move has a 'what_trying' description.
//!
//! No UI imports. Fully unit-tested natively.

use shakmaty::fen::Fen;
use shakmaty::san::San;
use shakmaty::{Chess, Color, EnPassantMode, Position, Square};

/// Converts a position to a standard FEN string.
pub fn position_to_fen(pos: &Chess) -> String {
    Fen::from_position(pos, EnPassantMode::Legal).to_string()
}

/// A node in the opening repertoire tree.
#[derive(Clone, Debug, PartialEq)]
pub struct RepertoireNode {
    /// Unique identifier for this node (e.g. "w:d4:d5:c4:e6:Nc3")
    pub id: String,
    /// Standard algebraic notation for this move (e.g. "d4", "c4", "g6")
    pub san: &'static str,
    /// Which side plays this move
    pub color: Color,
    /// FEN string of the position before this move is played
    pub fen_before: String,
    /// Source square of the move
    pub from: Square,
    /// Destination square of the move
    pub to: Square,
    /// Ply number in the line (1-indexed: 1 = 1.d4, 2 = 1...d5, 3 = 2.c4, etc.)
    pub ply: usize,
    /// Thought-process explanation for player moves ("White threatens X, so I do Y because Z")
    pub because: &'static str,
    /// Strategic summary for opponent moves ("If White plays e4 they want the centre; ...")
    pub what_trying: &'static str,
    /// Continuation branches from this position
    pub children: Vec<RepertoireNode>,
}

impl RepertoireNode {
    /// Collects all node IDs belonging to the player (the learner) across this subtree.
    pub fn collect_player_node_ids(&self, player_color: Color, acc: &mut Vec<String>) {
        if self.color == player_color {
            acc.push(self.id.clone());
        }
        for child in &self.children {
            child.collect_player_node_ids(player_color, acc);
        }
    }

    /// Finds a node by its ID in the subtree.
    pub fn find_node(&self, id: &str) -> Option<&RepertoireNode> {
        if self.id == id {
            return Some(self);
        }
        for child in &self.children {
            if let Some(found) = child.find_node(id) {
                return Some(found);
            }
        }
        None
    }

    /// Finds the expected player move from a given FEN position.
    pub fn find_by_fen_before(&self, fen: &str, player_color: Color) -> Option<&RepertoireNode> {
        if self.color == player_color && self.fen_before == fen {
            return Some(self);
        }
        for child in &self.children {
            if let Some(found) = child.find_by_fen_before(fen, player_color) {
                return Some(found);
            }
        }
        None
    }

    /// Total count of all moves in this subtree (including opponent moves).
    pub fn total_moves(&self) -> usize {
        1 + self.children.iter().map(|c| c.total_moves()).sum::<usize>()
    }

    /// Total count of player moves in this subtree.
    pub fn player_moves_count(&self, player_color: Color) -> usize {
        let current = if self.color == player_color { 1 } else { 0 };
        current + self.children.iter().map(|c| c.player_moves_count(player_color)).sum::<usize>()
    }
}

/// A complete opening repertoire for one colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Repertoire {
    pub color: Color,
    pub name: &'static str,
    pub roots: Vec<RepertoireNode>,
}

impl Repertoire {
    /// Returns all player-move node IDs in this repertoire.
    pub fn player_node_ids(&self) -> Vec<String> {
        let mut ids = Vec::new();
        for root in &self.roots {
            root.collect_player_node_ids(self.color, &mut ids);
        }
        ids
    }

    /// Finds the expected player move from a given FEN position.
    pub fn find_player_move(&self, fen: &str) -> Option<&RepertoireNode> {
        for root in &self.roots {
            if let Some(node) = root.find_by_fen_before(fen, self.color) {
                return Some(node);
            }
        }
        None
    }

    /// Total count of player-move nodes.
    pub fn player_moves_count(&self) -> usize {
        self.roots.iter().map(|r| r.player_moves_count(self.color)).sum()
    }

    /// Total count of all nodes.
    pub fn total_nodes(&self) -> usize {
        self.roots.iter().map(|r| r.total_moves()).sum()
    }
}

// ── Raw DSL for building repertoires cleanly ────────────────────────────────

/// Raw definition of a move node before validation and tree compilation.
pub struct RawNode {
    pub san: &'static str,
    pub because: &'static str,
    pub what_trying: &'static str,
    pub children: Vec<RawNode>,
}

impl RawNode {
    /// Player move constructor.
    pub const fn player(san: &'static str, because: &'static str, children: Vec<RawNode>) -> Self {
        Self {
            san,
            because,
            what_trying: "",
            children,
        }
    }

    /// Opponent move constructor.
    pub const fn opponent(san: &'static str, what_trying: &'static str, children: Vec<RawNode>) -> Self {
        Self {
            san,
            because: "",
            what_trying,
            children,
        }
    }
}

/// Compiles a raw tree definition into a fully validated `RepertoireNode`.
///
/// Panics if any move is illegal or cannot be parsed, ensuring all errors
/// are caught at unit-test time.
pub fn compile_node(
    raw: &RawNode,
    prefix_id: &str,
    mut pos: Chess,
    ply: usize,
) -> RepertoireNode {
    let fen_before = position_to_fen(&pos);
    let san_parsed = San::from_ascii(raw.san.as_bytes())
        .unwrap_or_else(|e| panic!("Failed to parse SAN '{}': {:?}", raw.san, e));
    let m = san_parsed
        .to_move(&pos)
        .unwrap_or_else(|e| panic!("Illegal move '{}' at ply {} (FEN: {}): {:?}", raw.san, ply, fen_before, e));

    let from = m.from().expect("standard move must have from square");
    let to = m.to();
    let color = pos.turn();

    let node_id = if prefix_id.is_empty() {
        format!("{}:{}", if color == Color::White { "w" } else { "b" }, raw.san)
    } else {
        format!("{}_{}", prefix_id, raw.san)
    };

    pos.play_unchecked(m);

    let children = raw
        .children
        .iter()
        .map(|child| compile_node(child, &node_id, pos.clone(), ply + 1))
        .collect();

    RepertoireNode {
        id: node_id,
        san: raw.san,
        color,
        fen_before,
        from,
        to,
        ply,
        because: raw.because,
        what_trying: raw.what_trying,
        children,
    }
}

// ── 1. Queen's Gambit Repertoire (White) ────────────────────────────────────

#[inline]
fn pl(san: &'static str, because: &'static str, children: Vec<RawNode>) -> RawNode {
    RawNode::player(san, because, children)
}

#[inline]
fn op(san: &'static str, what_trying: &'static str, children: Vec<RawNode>) -> RawNode {
    RawNode::opponent(san, what_trying, children)
}

fn raw_queens_gambit() -> RawNode {
    pl("d4", "I stake an immediate claim on the centre, controlling e5 and c5 while freeing my queen's bishop.", vec![
        // 1...d5 (Main branch)
        op("d5", "Black claims an equal share of the centre and prevents White from playing e4 immediately.", vec![
            pl("c4", "The Queen's Gambit: I offer a wing pawn to undermine Black's d5 stronghold and seize the full centre with d4 and e4.", vec![
                // 2...e6 (Queen's Gambit Declined)
                op("e6", "Black reinforces d5 with a solid pawn anchor, opening a diagonal for the dark-squared bishop.", vec![
                    pl("Nc3", "I develop my knight to pressure d5 and prepare central e4 expansion.", vec![
                        op("Nf6", "Black develops naturally, defending d5 and preparing kingside castling.", vec![
                            pl("cxd5", "I exchange to make Black commit. After ...exd5 I get the Exchange QGD: the minority attack (b4-b5) or the e3/Nge2/f3-e4 break.", vec![
                                op("exd5", "Black recaptures toward the centre to maintain a pawn anchor on d5.", vec![
                                    pl("Bg5", "I develop outside the pawn chain, x-raying the f6-knight (a defender of d5), and prepare e3 and Bd3.", vec![
                                        op("Be7", "Black unpins the knight and prepares to castle.", vec![
                                            pl("e3", "I solidify my d4 pawn and open a diagonal for my king's bishop now that my dark bishop is outside the chain.", vec![
                                                op("c6", "Black supports d5, stops Nb5 and keeps ...Qc7 available.", vec![
                                                    pl("Bd3", "I develop my bishop to an active diagonal targeting Black's kingside.", vec![
                                                        op("O-O", "Black tucks the king to safety.", vec![
                                                            pl("Qc2", "I battery with my bishop on the b1-h7 diagonal to discourage ...Bf5 and pressure h7.", vec![
                                                                op("Nbd7", "Black develops the knight to support f6 and prepare ...Re8.", vec![
                                                                    pl("Nge2", "I develop the knight without blocking the f-pawn, keeping f3-e4 central break options open.", vec![
                                                                        op("Re8", "Black places a rook on the semi-open e-file.", vec![
                                                                            pl("O-O", "I secure my king before launching central expansion or the queenside minority attack.", vec![]),
                                                                        ]),
                                                                    ]),
                                                                ]),
                                                            ]),
                                                        ]),
                                                    ]),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2...dxc4 (Queen's Gambit Accepted)
                op("dxc4", "Black accepts the gambit pawn, hoping for quick piece development on open lines.", vec![
                    pl("Nf3", "I develop naturally and prevent Black from immediately playing ...e5.", vec![
                        op("Nf6", "Black develops a knight toward the centre.", vec![
                            pl("e3", "I open a path for my bishop to recapture on c4 and protect d4.", vec![
                                op("e6", "Black prepares to develop the dark bishop and castle.", vec![
                                    pl("Bxc4", "I regain my gambit pawn with active bishop placement eyeing f7.", vec![
                                        op("c5", "Black strikes at my d4 pawn to challenge my central space.", vec![
                                            pl("O-O", "I get my king safe and connect my rooks.", vec![
                                                op("a6", "Black prepares ...b5 to gain queenside space.", vec![
                                                    pl("a4", "I halt Black's queenside expansion with ...b5 before continuing development.", vec![
                                                        op("Nc6", "Black develops the knight to pressure d4.", vec![
                                                            pl("Qe2", "I guard Bc4, free d1 for the rook (Rd1) and prepare Nc3 and dxc5.", vec![]),
                                                        ]),
                                                    ]),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2...c6 (Slav Defense)
                op("c6", "Black supports d5 with the c-pawn, keeping the c8-bishop diagonal open.", vec![
                    pl("Nf3", "I control e5 and develop a minor piece flexibly.", vec![
                        op("Nf6", "Black develops toward the centre and guards e4.", vec![
                            pl("Nc3", "I increase pressure on d5 and fight for central control.", vec![
                                // 4...e6 (Semi-Slav)
                                op("e6", "Black supports d5 with the e-pawn and prepares ...Nbd7: a Semi-Slav setup.", vec![
                                    pl("e3", "I support d4 and open the diagonal for my f1 bishop.", vec![
                                        op("Nbd7", "Black develops the knight and prepares ...e5 or ...dxc4.", vec![
                                            pl("Bd3", "I develop my bishop to a natural square, eyeing h7 and keeping e4 in reserve.", vec![]),
                                        ]),
                                    ]),
                                ]),
                                op("dxc4", "Black captures on c4 aiming to develop the bishop to f5.", vec![
                                    pl("a4", "I prevent ...b5 so I can smoothly recover the c4 pawn with e3 and Bxc4.", vec![
                                        op("Bf5", "Black develops the light-squared bishop outside the pawn chain.", vec![
                                            pl("e3", "I prepare Bxc4 to regain the pawn while securing d4.", vec![
                                                op("e6", "Black opens the diagonal for the dark bishop.", vec![
                                                    pl("Bxc4", "I recapture on c4, controlling key central squares.", vec![
                                                        op("Bb4", "Black pins my knight to contest e4.", vec![
                                                            pl("O-O", "I castle into safety and unpin my knight.", vec![]),
                                                        ]),
                                                    ]),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2...e5 (Albin Countergambit)
                op("e5", "Black sacrifices a central pawn to create an annoying d4 wedge.", vec![
                    pl("dxe5", "I accept the central pawn and look to neutralize Black's d4 outpost.", vec![
                        op("d4", "Black pushes the pawn forward to cramp my queenside development.", vec![
                            pl("Nf3", "I develop with tempo against the overextended d4 pawn.", vec![
                                op("Nc6", "Black defends the d4 pawn with the knight.", vec![
                                    pl("g3", "I prepare Bg2, where my bishop eyes the long diagonal and covers my king after castling.", vec![
                                        op("Be6", "Black develops the bishop and attacks my c4 pawn.", vec![
                                            pl("Nbd2", "I develop my second knight and defend the c4 pawn; it is also ready for Nb3 against the d4 pawn.", vec![
                                                op("Qd7", "Black develops the queen next to the e6 bishop and prepares to castle queenside.", vec![
                                                    pl("Bg2", "I complete the fianchetto and prepare to castle.", vec![]),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2...c5 (Symmetrical Defense)
                op("c5", "Black immediately challenges my d4 pawn with a counter-strike.", vec![
                    pl("cxd5", "I take Black's d5 pawn with my c-pawn. Black can recapture on d5 with the queen or a piece, or open the centre with ...cxd4.", vec![
                        op("Nf6", "Black avoids an early queen recapture and seeks to regain d5 with a piece.", vec![
                            pl("Nf3", "I develop and maintain control over the central squares.", vec![
                                op("cxd4", "Black takes on d4 to open the centre.", vec![
                                    pl("Nxd4", "I recapture with a piece so my queen cannot be hit by ...Nc6, and my knight takes a central square.", vec![
                                        op("Nxd5", "Black regains the d5 pawn with the knight.", vec![
                                            pl("e4", "I attack the knight on d5 with a pawn and gain space in the centre.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2...Bf5 (Baltic Defense)
                op("Bf5", "Black develops the bishop early before playing ...e6.", vec![
                    pl("cxd5", "I take the pawn on d5. If ...Bxb1, I check with Qa4+ and recapture the bishop on b1.", vec![
                        op("Bxb1", "Black takes my knight on b1 with the bishop.", vec![
                            pl("Qa4+", "I check first, so Black must respond before my rook takes the bishop on b1.", vec![
                                op("c6", "Black blocks the check.", vec![
                                    pl("Rxb1", "I recapture with the rook and keep the bishop pair.", vec![
                                        op("Qxd5", "Black recaptures on d5.", vec![
                                            pl("Nf3", "I develop naturally and keep my two bishops.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2...Nc6 (Chigorin Defense)
                op("Nc6", "Black develops quickly and exerts piece pressure against d4.", vec![
                    pl("Nf3", "I defend d4 and keep central control.", vec![
                        op("Bg4", "Black pins my knight to intensify pressure on d4.", vec![
                            pl("cxd5", "I remove Black's central pawn to clarify the centre.", vec![
                                op("Bxf3", "Black trades the bishop for the knight to double my pawns.", vec![
                                    pl("gxf3", "I keep my central pawn mass intact and open the g-file for my rook.", vec![
                                        op("Qxd5", "Black recaptures with the queen.", vec![
                                            pl("e3", "I protect d4 and open lines for both bishops. My f-pawns are doubled, which I accept for the bishop pair.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
            ]),
        ]),

        // 1...Nf6 (Indian Defenses)
        op("Nf6", "Black prevents 2.e4 and prepares flexible Indian defenses.", vec![
            pl("c4", "I claim central space and establish the Queen's Gambit pawn structure.", vec![
                op("e6", "Black prepares ...d5 or ...Bb4+ (Nimzo/Bogo/QGD ideas).", vec![
                    pl("Nf3", "I develop flexibly, controlling e5 and keeping my options open.", vec![
                        // 3...Bb4+ (Bogo-Indian)
                        op("Bb4+", "Black checks with the bishop: the Bogo-Indian.", vec![
                            pl("Bd2", "I block the check with my bishop. If it is traded, I recapture on d2 without doubling my pawns.", vec![
                                op("Bxd2+", "Black trades the bishop for my bishop.", vec![
                                    pl("Qxd2", "I recapture with the queen, keeping my pawn structure intact.", vec![]),
                                ]),
                            ]),
                        ]),
                        // 3...b6 (Queen's Indian)
                        op("b6", "Black plans ...Bb7 to put the bishop on the long diagonal: the Queen's Indian.", vec![
                            pl("g3", "I prepare Bg2 to contest the long diagonal and the e4 square.", vec![
                                op("Bb7", "Black develops the bishop on the long diagonal.", vec![
                                    pl("Bg2", "I put my bishop on the long diagonal opposite Black's, ready to castle.", vec![
                                        op("Be7", "Black develops the bishop and prepares to castle.", vec![
                                            pl("O-O", "I castle to put my king on a safe square and bring my rook toward the centre.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                        op("d5", "Black transposes to the Queen's Gambit Declined.", vec![
                            pl("Nc3", "I develop my knight to its best square to pressure Black's centre.", vec![
                                op("Be7", "Black prepares kingside castling.", vec![
                                    pl("Bg5", "I develop my bishop actively outside the pawn chain before playing e3.", vec![]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
                op("g6", "Black prepares a kingside fianchetto (King's Indian / Grünfeld).", vec![
                    pl("Nc3", "I take control of e4 to build a broad pawn centre.", vec![
                        op("Bg7", "Black places the bishop on the long diagonal.", vec![
                            pl("e4", "I establish classical two-pawn domination of the centre.", vec![
                                op("d6", "Black prevents e5 and prepares counterplay.", vec![
                                    pl("Nf3", "I develop my kingside knight naturally to support my centre.", vec![
                                        op("O-O", "Black castles king to safety.", vec![
                                            pl("Be2", "I develop my bishop solidly, preparing to castle kingside.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
                op("c5", "Black strikes at d4 to initiate a Benoni structure.", vec![
                    pl("d5", "I advance past Black's pawn to seize a space advantage and restrict Black's pieces.", vec![
                        op("e6", "Black undermines my d5 wedge.", vec![
                            pl("Nc3", "I defend d5 and develop toward the centre.", vec![
                                op("exd5", "Black trades pawns on d5.", vec![
                                    pl("cxd5", "I recapture toward the centre, maintaining my spatial wedge on d5.", vec![]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
            ]),
        ]),

        // 1...e6 (Early ...e6)
        op("e6", "Black prepares ...d5 or ...f5.", vec![
            pl("c4", "I establish my standard Queen's Gambit queenside space.", vec![
                op("d5", "Black enters the Queen's Gambit Declined.", vec![
                    pl("Nc3", "I develop my knight to pressure d5 and prepare central e4 expansion.", vec![]),
                ]),
            ]),
        ]),

        // 1...f5 (Dutch Defense)
        op("f5", "Black controls e4 with a flank pawn aiming for kingside counterattack.", vec![
            pl("c4", "I stake out space on the queenside and prepare standard piece development.", vec![
                op("Nf6", "Black develops a knight to control e4.", vec![
                    pl("Nc3", "I develop and control e4 and d5.", vec![
                        op("e6", "Black prepares ...d5 or ...Bb4.", vec![
                            pl("g3", "I prepare Bg2 to pressure the long diagonal toward b7 and to contest e4.", vec![]),
                        ]),
                    ]),
                ]),
            ]),
        ]),

        // 1...c5 (Old Benoni)
        op("c5", "Black attacks d4 immediately with a wing pawn.", vec![
            pl("d5", "I gain space in the centre and push Black into a defensive posture.", vec![
                op("e6", "Black challenges my d5 pawn.", vec![
                    pl("c4", "I defend d5 and keep the Benoni pawn structure.", vec![]),
                ]),
            ]),
        ]),

        // 1...g6 (Modern Defense as Black)
        op("g6", "Black plays a modern flank setup with ...Bg7.", vec![
            pl("c4", "I take central space with my c-pawn.", vec![
                op("Bg7", "Black fianchettoes the bishop.", vec![
                    pl("Nc3", "I develop my knight to prepare e4.", vec![
                        op("d6", "Black controls e5 and keeps a solid King's Indian style set-up.", vec![
                            pl("e4", "I complete my full classical pawn centre with d4, c4, and e4.", vec![]),
                        ]),
                    ]),
                ]),
            ]),
        ]),
    ])
}

// ── 2. Modern Defense Repertoire (Black) ────────────────────────────────────

/// White's replies to a Black ...e5 played after ...Nf6 and ...O-O with White pawns on c4/d4/e4:
/// either White castles (Black develops with ...Nc6) or trades on e5 (Black recaptures and
/// takes the d-file after the queen trade; the king has already castled).
fn e5_replies() -> Vec<RawNode> {
    vec![
        op("O-O", "White castles kingside.", vec![
            pl("Nc6", "I develop the knight and add a second attacker on d4.", vec![]),
        ]),
        op("dxe5", "White trades pawns and opens the d-file.", vec![
            pl("dxe5", "I recapture with the pawn and keep a pawn on e5.", vec![
                op("Qxd8", "White offers a queen trade.", vec![
                    pl("Rxd8", "I recapture with the rook and take the open d-file. My king has already castled, so the queen trade does not cost me castling rights.", vec![]),
                ]),
            ]),
        ]),
    ]
}

fn raw_modern_defense() -> Vec<RawNode> {
    vec![
        // 1.e4
        op("e4", "White occupies the centre and opens diagonals for bishop and queen.", vec![
            pl("g6", "...g6 prepares ...Bg7, which hits d4. Later ...c5 or ...e5 undermines the centre.", vec![
                // 2.d4 (Main response)
                op("d4", "White seizes the full centre with d4 and e4.", vec![
                    pl("Bg7", "I fianchetto my dark-squared bishop onto the long diagonal, eyeing d4.", vec![
                        // 3.Nc3 (Austrian / Classical / 150)
                        op("Nc3", "White develops a knight to protect e4 and control d5.", vec![
                            pl("d6", "I prevent White from pushing e5 and secure key dark squares in my camp.", vec![
                                // 4.f4 (Austrian Attack)
                                op("f4", "White threatens e5 to gain space.", vec![
                                    pl("Nf6", "I develop my knight toward the centre and prepare kingside castling.", vec![
                                        op("Nf3", "White develops the knight to cover d4 and support the e5 push.", vec![
                                            pl("O-O", "I put my king in safety before striking at White's overextended pawn centre.", vec![
                                                op("Bd3", "White develops the bishop and protects e4.", vec![
                                                    pl("Na6", "...Na6 supports ...c5 and can go to c7 or b4; the ...c5 break is the main plan.", vec![]),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),

                                // 4.Nf3 (Classical System)
                                op("Nf3", "White develops harmoniously and controls central squares.", vec![
                                    pl("Nf6", "I attack e4 and reach a Pirc setup, ready to castle.", vec![
                                        op("Be2", "White prepares kingside castling.", vec![
                                            pl("O-O", "I castle to put my king in safety.", vec![
                                                op("O-O", "White castles too.", vec![
                                                    pl("c6", "I prepare ...Nbd7 and a later ...e5; the pawn on c6 also supports ...b5.", vec![]),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),

                                // 4.Be3 (150 Attack)
                                op("Be3", "White prepares Qd2 and Bh6 to trade off my prized dark-squared bishop.", vec![
                                    pl("a6", "I prepare ...b5 and queenside counterplay, which matters most if White castles long.", vec![
                                        op("Qd2", "White batteries queen and bishop targeting h6.", vec![
                                            pl("Nd7", "I develop flexibly, guarding e5 and c5. ...b5 is backed by the a6-pawn.", vec![
                                                op("O-O-O", "White castles queenside to launch a kingside pawn storm.", vec![
                                                    pl("b5", "I advance my queenside pawns to open lines against White's castled king.", vec![]),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),

                                // 4.Bc4
                                op("Bc4", "White targets f7 directly with the bishop.", vec![
                                    pl("Nf6", "I counterattack White's e4 pawn and prepare to castle.", vec![
                                        op("Qe2", "White defends e4 with the queen.", vec![
                                            pl("O-O", "I tuck my king into safety.", vec![]),
                                        ]),
                                    ]),
                                ]),

                                // 4.g3 (Fianchetto)
                                op("g3", "White mirrors my fianchetto to fortify the centre.", vec![
                                    pl("Nf6", "I develop with pressure against e4.", vec![
                                        op("Bg2", "White places the bishop on the long diagonal.", vec![
                                            pl("O-O", "I secure my king before striking at the centre with ...c5 or ...e5.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),

                        // 3.Nf3
                        op("Nf3", "White develops kingside pieces calmly.", vec![
                            pl("d6", "I establish my defensive pawn wedge on d6.", vec![
                                op("c3", "White reinforces d4 with a solid pawn chain.", vec![
                                    pl("Nf6", "I attack e4 and prepare kingside castling.", vec![
                                        op("Bd3", "White protects e4 and eyes the kingside.", vec![
                                            pl("O-O", "I castle into safety.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),

                        // 3.c4 (Maróczy Bind / Averbakh)
                        op("c4", "White clamps down on d5 with pawns on c4 and e4.", vec![
                            pl("d6", "I control e5 and prepare ...Nf6 and ...O-O before striking with ...e5.", vec![
                                op("Nc3", "White develops toward the centre.", vec![
                                    pl("Nf6", "I attack e4 and develop toward castling.", vec![
                                        op("Nf3", "White develops and protects the d4 pawn.", vec![
                                            pl("O-O", "I castle to put my king in safety before striking in the centre.", vec![
                                                op("Be2", "White prepares to castle.", vec![
                                                    pl("e5", "My king is safe, so I strike at d4 with ...e5 to fight for the centre.", e5_replies()),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),

                        // 3.c3 (Sniper / c3 system)
                        op("c3", "White creates a solid pawn centre.", vec![
                            pl("d6", "I control e5 and prepare ...Nf6.", vec![
                                op("Nf3", "White develops toward the centre.", vec![
                                    pl("Nf6", "I attack e4 and prepare kingside castling.", vec![
                                        op("Bd3", "White protects e4 and eyes the kingside.", vec![
                                            pl("O-O", "I castle into safety.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),

                        // 3.f4
                        op("f4", "White plays an early f4 to dominate the centre.", vec![
                            pl("d6", "I stop e5 and control central squares.", vec![
                                op("Nf3", "White supports the centre.", vec![
                                    pl("Nf6", "I attack e4 and prepare castling.", vec![
                                        op("Bd3", "White guards e4.", vec![
                                            pl("O-O", "I castle to safety.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2.c4
                op("c4", "White adds c4 to e4. Expect d4 or Nc3 next, with Pirc/KID-style play for us.", vec![
                    pl("Bg7", "I develop my bishop to the long diagonal.", vec![
                        op("Nc3", "White controls d5 and e4.", vec![
                            pl("d6", "I control e5 and prepare ...Nf6 and ...O-O before striking with ...e5.", vec![
                                op("d4", "White establishes a big pawn centre.", vec![
                                    pl("Nf6", "I attack e4 and develop toward castling.", vec![
                                        op("Nf3", "White develops and protects the d4 pawn.", vec![
                                            pl("O-O", "I castle to put my king in safety before striking in the centre.", vec![
                                                op("Be2", "White prepares to castle.", vec![
                                                    pl("e5", "My king is safe, so I strike at d4 with ...e5 to fight for the centre.", e5_replies()),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2.Nf3
                op("Nf3", "White develops flexibly before deciding on the pawn structure.", vec![
                    pl("Bg7", "I continue my standard Modern setup with ...Bg7.", vec![
                        op("d4", "White takes the centre.", vec![
                            pl("d6", "I establish my defensive pawn wedge on d6.", vec![
                                op("c3", "White reinforces d4 with a solid pawn chain.", vec![
                                    pl("Nf6", "I attack e4 and prepare kingside castling.", vec![]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),

                // 2.Bc4
                op("Bc4", "White targets f7.", vec![
                    pl("Bg7", "I develop my bishop to the long diagonal, aiming at b2 and the centre.", vec![
                        op("Nf3", "White develops toward the centre.", vec![
                            pl("d6", "I stop e5 and prepare ...Nf6.", vec![
                                op("d4", "White occupies the centre.", vec![
                                    pl("Nf6", "I attack e4 and prepare to castle.", vec![]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
            ]),
        ]),

        // 1.d4
        op("d4", "White claims central space with d4.", vec![
            pl("g6", "I play the Modern Defense against 1.d4, aiming for a King's Indian / Modern setup with ...Bg7, ...d6 and ...e5.", vec![
                op("c4", "White grabs extra space on the queenside and takes more control of d5.", vec![
                    pl("Bg7", "I put my bishop on the long diagonal.", vec![
                        op("Nc3", "White develops and prepares to build the big centre with e4.", vec![
                            pl("d6", "I control e5 and prepare ...Nf6 and ...O-O before striking with ...e5.", vec![
                                op("e4", "White establishes the full pawn centre.", vec![
                                    pl("Nf6", "I attack e4 and develop toward castling.", vec![
                                        op("Nf3", "White develops and protects the d4 pawn.", vec![
                                            pl("O-O", "I castle to put my king in safety before striking in the centre.", vec![
                                                op("Be2", "White prepares to castle.", vec![
                                                    pl("e5", "My king is safe, so I strike at d4 with ...e5 to fight for the centre.", e5_replies()),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
                op("e4", "White transposes to 1.e4 Modern Defense.", vec![
                    pl("Bg7", "I fianchetto my dark-squared bishop onto the long diagonal, eyeing d4.", vec![
                        op("Nc3", "White develops a knight to protect e4 and control d5.", vec![
                            pl("d6", "I prevent White from pushing e5 and secure key dark squares in my camp.", vec![]),
                        ]),
                    ]),
                ]),
                op("Nf3", "White develops calmly.", vec![
                    pl("Bg7", "I fianchetto my bishop.", vec![
                        op("c4", "White takes queenside space.", vec![
                            pl("d6", "I control e5 and prepare ...Nf6 and ...O-O before striking with ...e5.", vec![
                                op("Nc3", "White prepares e4.", vec![
                                    pl("Nf6", "I attack e4 before White can play it and develop toward castling.", vec![
                                        op("e4", "White establishes the full pawn centre.", vec![
                                            pl("O-O", "I castle to put my king in safety before striking in the centre.", vec![
                                                op("Be2", "White prepares to castle.", vec![
                                                    pl("e5", "My king is safe, so I strike at d4 with ...e5 to fight for the centre.", e5_replies()),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
                op("Bf4", "White aims for a London System setup.", vec![
                    pl("Bg7", "I fianchetto my bishop targeting d4 and b2.", vec![
                        op("e3", "White fortifies d4 with pawns.", vec![
                            pl("d6", "I prepare ...e5 to kick White's London bishop.", vec![
                                op("Nf3", "White develops toward the centre.", vec![
                                    pl("Nd7", "I support the immediate ...e5 pawn thrust.", vec![]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
            ]),
        ]),

        // 1.c4
        op("c4", "White begins with the English Opening.", vec![
            pl("g6", "I steer the English Opening into my familiar Modern Defense structure.", vec![
                op("Nc3", "White controls d5 and e4.", vec![
                    pl("Bg7", "I fianchetto my dark-squared bishop.", vec![
                        op("g3", "White fianchettoes their king's bishop.", vec![
                            pl("d6", "I prepare ...e5 to establish a solid central pawn.", vec![
                                op("Bg2", "White completes the kingside fianchetto.", vec![
                                    pl("e5", "I establish my central pawn on e5, securing dark-square control.", vec![
                                        op("d3", "White creates a solid pawn structure.", vec![
                                            pl("f5", "I expand on the kingside with ...f5 to fight for central space and kingside initiative.", vec![
                                                op("e3", "White prepares Ne2.", vec![
                                                    pl("Nf6", "I develop my knight toward the centre.", vec![
                                                        op("Nge2", "White develops the knight.", vec![
                                                            pl("O-O", "I castle into safety with a strong kingside presence.", vec![]),
                                                        ]),
                                                    ]),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
                op("d4", "White transposes to 1.d4 Modern.", vec![
                    pl("Bg7", "I put my bishop on the long diagonal.", vec![]),
                ]),
            ]),
        ]),

        // 1.Nf3
        op("Nf3", "White starts with the Réti Opening.", vec![
            pl("g6", "I answer the Réti Opening with the flexible Modern Defense setup.", vec![
                op("d4", "White transposes to 1.d4.", vec![
                    pl("Bg7", "I fianchetto my bishop.", vec![
                        op("c4", "White takes queenside space.", vec![
                            pl("d6", "I control e5 and prepare ...Nf6 and ...O-O before striking with ...e5.", vec![
                                op("Nc3", "White prepares e4.", vec![
                                    pl("Nf6", "I attack e4 before White can play it and develop toward castling.", vec![
                                        op("e4", "White establishes the full pawn centre.", vec![
                                            pl("O-O", "I castle to put my king in safety before striking in the centre.", vec![
                                                op("Be2", "White prepares to castle.", vec![
                                                    pl("e5", "My king is safe, so I strike at d4 with ...e5 to fight for the centre.", e5_replies()),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
                op("c4", "White transposes to the English Opening.", vec![
                    pl("Bg7", "I develop my bishop to g7.", vec![
                        op("Nc3", "White controls central squares.", vec![
                            pl("d6", "I prepare ...e5.", vec![
                                op("e4", "White builds a pawn centre.", vec![
                                    pl("e5", "I strike at the centre with ...e5.", vec![]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
                op("g3", "White plays a double-fianchetto Réti setup.", vec![
                    pl("Bg7", "I fianchetto my bishop.", vec![
                        op("Bg2", "White completes the kingside fianchetto.", vec![
                            pl("d6", "I prepare ...e5.", vec![
                                op("O-O", "White castles kingside.", vec![
                                    pl("e5", "I establish my pawn on e5.", vec![
                                        op("d3", "White supports e4/c4.", vec![
                                            pl("f5", "I seize kingside space with ...f5.", vec![]),
                                        ]),
                                    ]),
                                ]),
                            ]),
                        ]),
                    ]),
                ]),
            ]),
        ]),
    ]
}

// ── Public Accessors ────────────────────────────────────────────────────────

/// Raw White tree: the hand-nested 17 original lines plus the expanded lines.
pub fn raw_white_roots(strict: bool) -> (Vec<RawNode>, Vec<(&'static str, Vec<String>)>) {
    let mut roots = vec![raw_queens_gambit()];
    let report = crate::repertoire_extra::merge_all(&mut roots, Color::White, crate::repertoire_extra::WHITE_EXTRA, strict);
    (roots, report)
}

/// Raw Black tree: the hand-nested 26 original lines plus the expanded lines.
pub fn raw_black_roots(strict: bool) -> (Vec<RawNode>, Vec<(&'static str, Vec<String>)>) {
    let mut roots = raw_modern_defense();
    let report = crate::repertoire_extra::merge_all(&mut roots, Color::Black, crate::repertoire_extra::BLACK_EXTRA, strict);
    (roots, report)
}

/// Returns the compiled Queen's Gambit repertoire for White (built once, then cloned).
pub fn queens_gambit_repertoire() -> Repertoire {
    static CACHE: std::sync::OnceLock<Repertoire> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            let (raw, _) = raw_white_roots(true);
            Repertoire {
                color: Color::White,
                name: "Queen's Gambit",
                roots: raw.iter().map(|r| compile_node(r, "", Chess::default(), 1)).collect(),
            }
        })
        .clone()
}

/// Returns the compiled Modern Defense repertoire for Black (built once, then cloned).
pub fn modern_defense_repertoire() -> Repertoire {
    static CACHE: std::sync::OnceLock<Repertoire> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            let (raw, _) = raw_black_roots(true);
            Repertoire {
                color: Color::Black,
                name: "Modern Defense",
                roots: raw.iter().map(|r| compile_node(r, "", Chess::default(), 1)).collect(),
            }
        })
        .clone()
}

/// Returns the repertoire corresponding to the given colour.
pub fn repertoire_for_color(color: Color) -> Repertoire {
    match color {
        Color::White => queens_gambit_repertoire(),
        Color::Black => modern_defense_repertoire(),
    }
}

// ── Stable line IDs ─────────────────────────────────────────────────────────

// Every study/drill line has a fixed, speakable ID. The table is keyed by the line's move text
// (`RepertoireLine::title()`), NOT by its position, so reordering the tree never renames a line.
// NEVER renumber or reuse an ID. A new line gets the next free number (W43.., B64..).

pub const WHITE_LINE_IDS: &[(&str, &str)] = &[
    ("1.d4 d5 2.c4 e6 3.Nc3 Nf6 4.cxd5 exd5 5.Bg5 Be7 6.e3 c6 7.Bd3 O-O 8.Qc2 Nbd7 9.Nge2 Re8 10.O-O", "W01"),
    ("1.d4 d5 2.c4 dxc4 3.Nf3 Nf6 4.e3 e6 5.Bxc4 c5 6.O-O a6 7.a4 Nc6 8.Qe2", "W02"),
    ("1.d4 d5 2.c4 c6 3.Nf3 Nf6 4.Nc3 e6 5.e3 Nbd7 6.Bd3", "W03"),
    ("1.d4 d5 2.c4 c6 3.Nf3 Nf6 4.Nc3 dxc4 5.a4 Bf5 6.e3 e6 7.Bxc4 Bb4 8.O-O", "W04"),
    ("1.d4 d5 2.c4 e5 3.dxe5 d4 4.Nf3 Nc6 5.g3 Be6 6.Nbd2 Qd7 7.Bg2", "W05"),
    ("1.d4 d5 2.c4 c5 3.cxd5 Nf6 4.Nf3 cxd4 5.Nxd4 Nxd5 6.e4", "W06"),
    ("1.d4 d5 2.c4 Bf5 3.cxd5 Bxb1 4.Qa4+ c6 5.Rxb1 Qxd5 6.Nf3", "W07"),
    ("1.d4 d5 2.c4 Nc6 3.Nf3 Bg4 4.cxd5 Bxf3 5.gxf3 Qxd5 6.e3", "W08"),
    ("1.d4 Nf6 2.c4 e6 3.Nf3 Bb4+ 4.Bd2 Bxd2+ 5.Qxd2", "W09"),
    ("1.d4 Nf6 2.c4 e6 3.Nf3 b6 4.g3 Bb7 5.Bg2 Be7 6.O-O", "W10"),
    ("1.d4 Nf6 2.c4 e6 3.Nf3 d5 4.Nc3 Be7 5.Bg5", "W11"),
    ("1.d4 Nf6 2.c4 g6 3.Nc3 Bg7 4.e4 d6 5.Nf3 O-O 6.Be2", "W12"),
    ("1.d4 Nf6 2.c4 c5 3.d5 e6 4.Nc3 exd5 5.cxd5", "W13"),
    ("1.d4 e6 2.c4 d5 3.Nc3", "W14"),
    ("1.d4 f5 2.c4 Nf6 3.Nc3 e6 4.g3", "W15"),
    ("1.d4 c5 2.d5 e6 3.c4", "W16"),
    ("1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4", "W17"),
    ("1.d4 e5 2.dxe5 Nc6 3.Nf3 Qe7 4.Bf4 Qb4+ 5.Bd2 Qxb2 6.Nc3", "W18"),
    ("1.d4 Nf6 2.c4 e5 3.dxe5 Ng4 4.Bf4 Nc6 5.Nf3 Bb4+ 6.Nbd2", "W19"),
    ("1.d4 Nf6 2.c4 g6 3.Nc3 d5 4.cxd5 Nxd5 5.e4 Nxc3 6.bxc3 Bg7", "W20"),
    ("1.d4 Nf6 2.c4 c5 3.d5 b5 4.cxb5 a6 5.bxa6 Bxa6 6.Nc3 d6", "W21"),
    ("1.d4 Nf6 2.c4 c5 3.d5 e5 4.Nc3 d6 5.e4 Be7 6.Nf3 O-O", "W22"),
    ("1.d4 Nf6 2.c4 d6 3.Nc3 Nbd7 4.e4 e5 5.Nf3 Be7 6.Be2", "W23"),
    ("1.d4 d5 2.c4 Nf6 3.cxd5 Nxd5 4.Nf3 Bf5 5.Nbd2", "W24"),
    ("1.d4 d5 2.c4 dxc4 3.Nf3 b5 4.a4 c6 5.e3 e6 6.b3", "W25"),
    ("1.d4 d5 2.c4 dxc4 3.Nf3 e6 4.e3 Nf6 5.Bxc4 c5 6.O-O", "W26"),
    ("1.d4 d5 2.c4 e6 3.Nc3 c5 4.cxd5 exd5 5.Nf3 Nc6 6.g3", "W27"),
    ("1.d4 d5 2.c4 e6 3.Nc3 c6 4.Nf3 Nf6 5.e3 Nbd7 6.Bd3", "W28"),
    ("1.d4 d5 2.c4 c5 3.cxd5 Qxd5 4.Nf3 cxd4 5.Nc3 Qa5 6.Nxd4", "W29"),
    ("1.d4 d6 2.c4 e5 3.Nf3 e4 4.Ng5 f5 5.Nc3", "W30"),
    ("1.d4 c6 2.c4 d5 3.Nf3 Nf6 4.Nc3 e6 5.e3 Nbd7 6.Bd3", "W31"),
    ("1.d4 b6 2.c4 Bb7 3.Nc3 e6 4.e4 Bb4 5.Bd3", "W32"),
    ("1.d4 e6 2.c4 Bb4+ 3.Bd2 Bxd2+ 4.Qxd2 Nf6 5.Nc3", "W33"),
    ("1.d4 e6 2.c4 f5 3.Nc3 Nf6 4.g3 d5 5.Bg2 c6 6.Nf3", "W34"),
    ("1.d4 f5 2.c4 Nf6 3.Nc3 g6 4.g3 Bg7 5.Bg2 O-O 6.Nf3 d6 7.O-O", "W35"),
    ("1.d4 f5 2.c4 Nf6 3.Nc3 e6 4.g3 d5 5.Bg2 c6 6.Nf3 Bd6 7.O-O", "W36"),
    ("1.d4 Nf6 2.c4 Nc6 3.Nc3 e5 4.d5 Ne7 5.e4 Ng6 6.Nf3", "W37"),
    ("1.d4 d5 2.c4 c6 3.Nf3 Nf6 4.Nc3 a6 5.e3 b5 6.b3", "W38"),
    ("1.d4 d5 2.c4 e6 3.Nc3 Be7 4.cxd5 exd5 5.Bf4 c6 6.e3", "W39"),
    ("1.d4 Nf6 2.c4 g6 3.Nc3 Bg7 4.e4 d6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.Ne1", "W40"),
    ("1.d4 Nf6 2.c4 g6 3.Nc3 Bg7 4.e4 d6 5.Nf3 O-O 6.Be2 c5 7.O-O cxd4 8.Nxd4 Nc6 9.Be3", "W41"),
    ("1.d4 c5 2.d5 d6 3.c4 g6 4.Nc3 Bg7 5.e4", "W42"),
];

pub const BLACK_LINE_IDS: &[(&str, &str)] = &[
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.f4 Nf6 5.Nf3 O-O 6.Bd3 Na6", "B01"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.Be2 O-O 6.O-O c6", "B02"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Be3 a6 5.Qd2 Nd7 6.O-O-O b5", "B03"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Bc4 Nf6 5.Qe2 O-O", "B04"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.g3 Nf6 5.Bg2 O-O", "B05"),
    ("1.e4 g6 2.d4 Bg7 3.Nf3 d6 4.c3 Nf6 5.Bd3 O-O", "B06"),
    ("1.e4 g6 2.d4 Bg7 3.c4 d6 4.Nc3 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6", "B07"),
    ("1.e4 g6 2.d4 Bg7 3.c4 d6 4.Nc3 Nf6 5.Nf3 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8", "B08"),
    ("1.e4 g6 2.d4 Bg7 3.c3 d6 4.Nf3 Nf6 5.Bd3 O-O", "B09"),
    ("1.e4 g6 2.d4 Bg7 3.f4 d6 4.Nf3 Nf6 5.Bd3 O-O", "B10"),
    ("1.e4 g6 2.c4 Bg7 3.Nc3 d6 4.d4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6", "B11"),
    ("1.e4 g6 2.c4 Bg7 3.Nc3 d6 4.d4 Nf6 5.Nf3 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8", "B12"),
    ("1.e4 g6 2.Nf3 Bg7 3.d4 d6 4.c3 Nf6", "B13"),
    ("1.e4 g6 2.Bc4 Bg7 3.Nf3 d6 4.d4 Nf6", "B14"),
    ("1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6", "B15"),
    ("1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8", "B16"),
    ("1.d4 g6 2.e4 Bg7 3.Nc3 d6", "B17"),
    ("1.d4 g6 2.Nf3 Bg7 3.c4 d6 4.Nc3 Nf6 5.e4 O-O 6.Be2 e5 7.O-O Nc6", "B18"),
    ("1.d4 g6 2.Nf3 Bg7 3.c4 d6 4.Nc3 Nf6 5.e4 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8", "B19"),
    ("1.d4 g6 2.Bf4 Bg7 3.e3 d6 4.Nf3 Nd7", "B20"),
    ("1.c4 g6 2.Nc3 Bg7 3.g3 d6 4.Bg2 e5 5.d3 f5 6.e3 Nf6 7.Nge2 O-O", "B21"),
    ("1.c4 g6 2.d4 Bg7", "B22"),
    ("1.Nf3 g6 2.d4 Bg7 3.c4 d6 4.Nc3 Nf6 5.e4 O-O 6.Be2 e5 7.O-O Nc6", "B23"),
    ("1.Nf3 g6 2.d4 Bg7 3.c4 d6 4.Nc3 Nf6 5.e4 O-O 6.Be2 e5 7.dxe5 dxe5 8.Qxd8 Rxd8", "B24"),
    ("1.Nf3 g6 2.c4 Bg7 3.Nc3 d6 4.e4 e5", "B25"),
    ("1.Nf3 g6 2.g3 Bg7 3.Bg2 d6 4.O-O e5 5.d3 f5", "B26"),
    ("1.e4 g6 2.d4 Bg7 3.e5 d6 4.f4 dxe5 5.fxe5 c5", "B27"),
    ("1.e4 g6 2.d4 Bg7 3.d5 c6 4.c4 cxd5 5.cxd5 d6", "B28"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.h4 Nf6 5.Be2 h5", "B29"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Bg5 c6 5.Qd2 b5", "B30"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Bf4 Nf6 5.Qd2 O-O", "B31"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.e5 dxe5 5.dxe5 Qxd1+ 6.Nxd1", "B32"),
    ("1.e4 g6 2.d4 Bg7 3.c3 d6 4.Nf3 Nf6 5.e5 dxe5 6.Nxe5 O-O", "B33"),
    ("1.e4 g6 2.d4 Bg7 3.Bc4 d6 4.Nf3 Nf6 5.Qe2 O-O", "B34"),
    ("1.e4 g6 2.d4 Bg7 3.h4 h5 4.Nc3 d6 5.Be3 Nf6", "B35"),
    ("1.e4 g6 2.Bc4 Bg7 3.Qf3 e6 4.Ne2 Ne7 5.O-O O-O", "B36"),
    ("1.e4 g6 2.Nc3 Bg7 3.d4 d6 4.Nf3 Nf6 5.Be2 O-O 6.O-O c6", "B37"),
    ("1.d4 g6 2.Nc3 Bg7 3.Bf4 d6 4.e4 Nf6 5.Qd2 O-O", "B38"),
    ("1.d4 g6 2.e4 Bg7 3.d5 c6 4.c4 cxd5 5.cxd5 d6", "B39"),
    ("1.d4 g6 2.e4 Bg7 3.e5 d6 4.f4 dxe5 5.fxe5 c5", "B40"),
    ("1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.f3 O-O 6.Be3 e5", "B41"),
    ("1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.f4 O-O 6.Nf3 c5", "B42"),
    ("1.d4 g6 2.c4 Bg7 3.Nf3 d6 4.g3 Nf6 5.Bg2 O-O 6.O-O Nc6", "B43"),
    ("1.d4 g6 2.Bf4 Bg7 3.e3 d6 4.Nf3 Nd7 5.h3 e5 6.Bh2 Nh6", "B44"),
    ("1.d4 g6 2.Bf4 Bg7 3.e3 d6 4.Nf3 Nd7 5.Bc4 Ngf6 6.O-O O-O", "B45"),
    ("1.b3 g6 2.Bb2 Nf6 3.e3 Bg7 4.Nf3 O-O 5.Be2 d6", "B46"),
    ("1.f4 g6 2.Nf3 Bg7 3.e3 d6 4.Be2 Nf6 5.O-O O-O", "B47"),
    ("1.g3 g6 2.Bg2 Bg7 3.Nf3 d6 4.O-O e5 5.d3 f5", "B48"),
    ("1.d4 g6 2.Nf3 Bg7 3.Bf4 d6 4.e3 Nd7 5.h3 e5 6.Bh2 Nh6", "B49"),
    ("1.d4 g6 2.Nf3 Bg7 3.Bg5 d6 4.e3 Nf6 5.Nbd2 O-O 6.Be2 Nbd7", "B50"),
    ("1.d4 g6 2.Nf3 Bg7 3.e3 d6 4.Bd3 Nd7 5.O-O e5", "B51"),
    ("1.d4 g6 2.Nf3 Bg7 3.g3 d6 4.Bg2 Nf6 5.O-O O-O 6.c4 Nc6", "B52"),
    ("1.e4 g6 2.f4 Bg7 3.Nf3 d6 4.d4 Nf6 5.Bd3 O-O", "B53"),
    ("1.e4 g6 2.h4 h5 3.d4 Bg7 4.Nc3 d6 5.Be3 Nf6", "B54"),
    ("1.e4 g6 2.c3 Bg7 3.d4 d6 4.Nf3 Nf6 5.Bd3 O-O", "B55"),
    ("1.e4 g6 2.d3 Bg7 3.Nf3 d6 4.g3 e5 5.Bg2 Ne7 6.O-O O-O", "B56"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.f3 a6 5.Be3 Nd7 6.Qd2 b5", "B57"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.Bc4 O-O 6.O-O c6", "B58"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.h3 O-O 6.Be3 c6", "B59"),
    ("1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.Bg5 O-O 6.Qd2 c6", "B60"),
    ("1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.Ne1 Nd7", "B61"),
    ("1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.Be3 Re8 9.d5 Nd4", "B62"),
    ("1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.b4 Nh5", "B63"),
];

/// The fixed ID of the line whose move text is `title` for the repertoire of `color`.
pub fn line_id_for(color: Color, title: &str) -> Option<&'static str> {
    let table = if color == Color::White { WHITE_LINE_IDS } else { BLACK_LINE_IDS };
    table.iter().find(|(t, _)| *t == title).map(|(_, id)| *id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn validate_node(node: &RepertoireNode, player_color: Color, visited_ids: &mut HashSet<String>) {
        // Unique IDs
        assert!(
            visited_ids.insert(node.id.clone()),
            "Duplicate node id detected: {}",
            node.id
        );

        // Text <= 300 chars
        assert!(
            node.because.len() <= 300,
            "Node '{}' because text too long ({} chars): {}",
            node.id,
            node.because.len(),
            node.because
        );
        assert!(
            node.what_trying.len() <= 300,
            "Node '{}' what_trying text too long ({} chars): {}",
            node.id,
            node.what_trying.len(),
            node.what_trying
        );

        // Player node must have non-empty because
        if node.color == player_color {
            assert!(
                !node.because.is_empty(),
                "Player node '{}' has empty because text!",
                node.id
            );
            // Exactly ONE answer for player node (each child must be an opponent move or empty)
            for child in &node.children {
                assert_ne!(
                    child.color, player_color,
                    "Player node '{}' has player-colored child '{}'!",
                    node.id, child.id
                );
            }
        } else {
            // Opponent node must have non-empty what_trying
            assert!(
                !node.what_trying.is_empty(),
                "Opponent node '{}' has empty what_trying text!",
                node.id
            );
            // Opponent node has at most one player response
            let player_children = node.children.iter().filter(|c| c.color == player_color).count();
            assert!(
                player_children <= 1,
                "Opponent node '{}' has {} player responses (expected <= 1)!",
                node.id, player_children
            );
        }

        // Opponent branch SANs must be distinct
        let mut child_sans = HashSet::new();
        for child in &node.children {
            assert!(
                child_sans.insert(child.san),
                "Node '{}' has duplicate child SAN '{}'",
                node.id, child.san
            );
        }

        for child in &node.children {
            validate_node(child, player_color, visited_ids);
        }
    }

    #[test]
    fn test_queens_gambit_repertoire_validity_and_counts() {
        let qg = queens_gambit_repertoire();
        assert_eq!(qg.color, Color::White);
        assert_eq!(qg.roots.len(), 1);
        assert_eq!(qg.roots[0].san, "d4");
        assert_eq!(qg.roots[0].color, Color::White);

        let mut visited = HashSet::new();
        for root in &qg.roots {
            validate_node(root, Color::White, &mut visited);
        }

        let player_count = qg.player_moves_count();
        let total_count = qg.total_nodes();
        println!(
            "Queen's Gambit Repertoire: {} player moves, {} total nodes",
            player_count, total_count
        );
        assert!(player_count >= 15, "QG should have at least 15 player moves, got {}", player_count);
    }

    #[test]
    fn test_modern_defense_repertoire_validity_and_counts() {
        let md = modern_defense_repertoire();
        assert_eq!(md.color, Color::Black);
        assert_eq!(md.roots.len(), 7, "MD answers 1.e4, 1.d4, 1.c4, 1.Nf3, 1.b3, 1.f4 and 1.g3");

        let mut visited = HashSet::new();
        for root in &md.roots {
            assert_eq!(root.color, Color::White, "MD roots are White's first move");
            assert_eq!(root.children.len(), 1, "Black has exactly 1 reply per White 1st move");
            assert_eq!(root.children[0].color, Color::Black);
            assert_eq!(root.children[0].san, "g6");
            validate_node(root, Color::Black, &mut visited);
        }

        let player_count = md.player_moves_count();
        let total_count = md.total_nodes();
        println!(
            "Modern Defense Repertoire: {} player moves, {} total nodes",
            player_count, total_count
        );
        assert!(player_count >= 20, "MD should have at least 20 player moves, got {}", player_count);
    }

    #[test]
    fn test_find_player_move_by_fen() {
        let qg = queens_gambit_repertoire();
        let start_fen = position_to_fen(&Chess::default());
        let first_move = qg.find_player_move(&start_fen).expect("Should find 1.d4");
        assert_eq!(first_move.san, "d4");
        assert_eq!(first_move.color, Color::White);
    }
}
