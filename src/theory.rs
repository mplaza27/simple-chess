//! Chess opening theory, annotations, and post-book strategic advice.
//!
//! Provides curated explanations and strategic principles for club-level learners
//! across major opening families: Queen's Gambit, King's Indian Defense, Modern Defense,
//! Pirc Defense, Italian Game, and Caro-Kann Defense.
//!
//! For the two Learn repertoires (Queen's Gambit as White, Modern Defense as Black) the
//! per-move explanations come from `repertoire.rs` (see `annotate`); this file does not keep a
//! second wording for those positions.

use std::collections::HashMap;
use std::sync::OnceLock;

use shakmaty::Color;

use crate::repertoire::{repertoire_for_color, RepertoireNode};
pub use crate::ideas::{general_ideas, Idea, IdeaCategory};

/// Categorization of strategic advice given after the book line concludes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdviceKind {
    /// Advice on which pieces to trade or keep on the board.
    Trade,
    /// Advice on maintaining closed pawn structures or avoiding opening lines.
    KeepClosed,
    /// Advice on executing key pawn breaks to challenge the center or open files.
    Break,
    /// Concrete threats, opponent counterplay, or traps to watch out for.
    Watch,
    /// Long-term endgame considerations, pawn majorities, or piece activity.
    Endgame,
}

/// A single piece of strategic advice tagged with its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdviceItem {
    pub kind: AdviceKind,
    pub text: &'static str,
}

/// Post-book strategic guidance for navigating the transition to the middlegame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AfterBook {
    /// Overall character of the position (e.g., open, closed, semi-open, space distribution).
    pub position_character: &'static str,
    /// Summary of the main strategic plan for the player.
    pub plan_summary: &'static str,
    /// Concrete strategic advice items (trades, pawn breaks, warnings, endgame notes).
    pub advice: &'static [AdviceItem],
}

/// Overarching theory and pedagogical overview for an opening family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyTheory {
    pub id: &'static str,
    pub title: &'static str,
    pub big_idea: &'static str,
    pub pawn_structure: &'static str,
    pub plans_for_player: &'static [&'static str],
    pub plans_for_opponent: &'static [&'static str],
    pub typical_piece_placement: &'static str,
    pub common_mistakes: &'static [&'static str],
    pub key_traps_or_tactics: &'static [&'static str],
    pub when_to_choose_it: &'static str,
}

/// Annotation for a specific move within an opening line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annotation {
    /// Why the last move is played, what it threatens, or what it prepares.
    pub explanation: &'static str,
    /// Alternative options or what happens if the move is not played.
    pub alternative: Option<&'static str>,
}

struct LineAnnotation {
    family_id: &'static str,
    moves: &'static [&'static str],
    annotation: Annotation,
}

struct LineAfterBook {
    family_id: &'static str,
    moves: &'static [&'static str],
    after_book: AfterBook,
}

// ---------------------------------------------------------------------------
// 1. Queen's Gambit
// ---------------------------------------------------------------------------

static QUEENS_GAMBIT_THEORY: FamilyTheory = FamilyTheory {
    id: "queens-gambit",
    title: "Queen's Gambit",
    big_idea: "White offers a side pawn (c4) to challenge Black's central d5-pawn and seize control of the center with d4 and e4. Unlike a true gambit where a pawn is lost, White can almost always regain the c4-pawn with active piece play. White aims for long-term space, queenside pressure, and central dominance.",
    pawn_structure: "Typical Carlsbad structure with White's c-pawn exchanged for Black's e-pawn, leaving a half-open c-file for White and Black's c6-pawn as a backward target for a queenside minority attack (b4-b5).",
    plans_for_player: &[
        "Undermine Black's d5-pawn using the c4 lever and establish a strong pawn center.",
        "Launch the minority attack (b4-b5) in the Exchange Variation to create a backward pawn on c6.",
        "Occupy the open or semi-open c-file with rooks to pressure the queenside.",
        "Prepare the central break with e3, Nge2, f3 and e4 when the position calls for it (the other Exchange plan besides the minority attack).",
    ],
    plans_for_opponent: &[
        "Hold the central d5 stronghold using pawns on e6 or c6.",
        "Free cramped pieces by exchanging minor pieces or achieving the ...c5 or ...e5 pawn breaks.",
        "Activate the light-squared bishop, which often gets locked behind the e6-pawn.",
        "Counterattack on the queenside or kingside before White consolidates a space advantage.",
    ],
    typical_piece_placement: "Knights develop to c3 and f3 (or e2 when you plan f3 and e4, as in the Learn Exchange line). The dark-squared bishop develops actively to g5 or f4 before e3 is played. The light-squared bishop goes to d3 (eyeing h7) or e2. The queen sits comfortably on c2 or b3, and rooks occupy c1 and d1.",
    common_mistakes: &[
        "In the Exchange QGD, playing e3 before the dark-squared bishop is out locks it behind the pawn chain (the Slav and QGA lines of Learn do play e3 first).",
        "Desperately trying to protect the c4-pawn early instead of developing naturally.",
        "Allowing Black to comfortably execute the ...c5 break without punishment.",
        "Overextending in the center with an unprepared e4 push that leaves d4 vulnerable.",
    ],
    key_traps_or_tactics: &[
        "Elephant Trap in the QGD: 1.d4 d5 2.c4 e6 3.Nc3 Nf6 4.Bg5 Nbd7 5.cxd5 exd5 6.Nxd5?? Nxd5! 7.Bxd8 Bb4+ winning the queen back with an extra piece.",
        "Queen's Gambit Accepted traps where Black tries to hold c4 with ...b5, allowing White to blast open the queenside with a4 and win the a8-rook.",
    ],
    when_to_choose_it: "Choose the Queen's Gambit if you enjoy strategic maneuvering, building long-term positional pressure, controlling the center, and grinding down opponents without high early tactical risk.",
};

static QUEENS_GAMBIT_AFTER_BOOK_DEFAULT: AfterBook = AfterBook {
    position_character: "Semi-open center where White usually has more central space and easy piece development.",
    plan_summary: "Consolidate central control, bring the rooks to the d-file and c-file, and choose between a queenside minority attack (if Black has c6 and d5 pawns) and an e3-e4 central push.",
    advice: &[
        AdviceItem {
            kind: AdviceKind::Break,
            text: "In Carlsbad structures, push b4 and b5 (the minority attack) to force Black's pawn on c6 into a weak, backward target on the half-open c-file.",
        },
        AdviceItem {
            kind: AdviceKind::Trade,
            text: "Avoid unnecessary piece trades that ease Black's cramped defense; trade pieces only if it damages Black's pawn structure.",
        },
        AdviceItem {
            kind: AdviceKind::Watch,
            text: "Watch out for Black's freeing pawn breaks ...c5 and ...e5. Keep sufficient tactical control over those critical squares.",
        },
    ],
};

// ---------------------------------------------------------------------------
// 2. King's Indian Defense
// ---------------------------------------------------------------------------

static KINGS_INDIAN_THEORY: FamilyTheory = FamilyTheory {
    id: "kings-indian",
    title: "King's Indian Defense",
    big_idea: "Black allows White to build an imposing pawn center with d4, c4, and e4, then attacks it dynamically with pieces and the crucial pawn break ...e5 (or ...c5). Once the center locks with d5, Black launches an all-out kingside attack with ...f5 while White attacks on the queenside.",
    pawn_structure: "Typically a locked center with White pawns on c4/d5/e4 facing Black pawns on c7/d6/e5. The locked pawn chain points toward Black's kingside and White's queenside, dictating each side's attack direction.",
    plans_for_player: &[
        "Strike the center with ...e5 to force White to either close the center with d5 or concede central tension.",
        "Reroute the f6-knight to d7, e8, or h5 to free the f-pawn for the thematic ...f5 push.",
        "Storm the kingside with ...f5-f4 and ...g5-g4 to breach White's king defenses.",
        "Keep the dark-squared bishop active on g7 to support kingside breakthroughs and protect the king.",
    ],
    plans_for_opponent: &[
        "Expand rapidly on the queenside with c5 and b4 to break open files and penetrate with rooks.",
        "Pry open the c-file with cxd6 to create weaknesses on c7 and d6.",
        "Reroute the f3-knight to d3 via e1 to prepare and support the queenside c5 pawn break.",
        "Crash through Black's queenside before Black's kingside attack delivers checkmate.",
    ],
    typical_piece_placement: "Pawns on d6, e5, and g6. The dark-squared bishop fianchettoes on g7. Knights go to f6 (later rerouted) and d7 or c6. The queen sits on e8 or e7, and the f8-rook supports the f-pawn push from f7.",
    common_mistakes: &[
        "Playing ...f5 before adequately preparing it, leaving the e5-pawn weak and losing control of e4.",
        "Hesitating on the kingside while White's queenside attack rolls forward unchecked.",
        "Allowing White to trade the dark-squared bishop without getting active piece counterplay.",
        "Blocking the f-pawn with pieces instead of rerouting knights out of the way.",
    ],
    key_traps_or_tactics: &[
        "In the locked-center Mar del Plata system, Black executes a thematic ...f5-f4 and ...g5 pawn storm accompanied by ...Nf6-h5-f4 piece play against White's castled king.",
        "In Classical lines where the center is not yet locked (before White plays d5), ...exd4 followed by ...Re8 puts pressure on White's e4 pawn.",
    ],
    when_to_choose_it: "Choose the King's Indian if you relish fighting, asymmetrical, double-edged games where you are happy to absorb queenside pressure in exchange for a direct mating attack on White's king.",
};

static KINGS_INDIAN_AFTER_BOOK_DEFAULT: AfterBook = AfterBook {
    position_character: "Dynamic, asymmetrical position where White holds central territory and Black aims for piece activity and central breaks with ...e5 or ...c5.",
    plan_summary: "Challenge White's pawn center with the thematic ...e5 or ...c5 pawn breaks, coordinate minor pieces, and activate the g7 bishop.",
    advice: &[
        AdviceItem {
            kind: AdviceKind::Break,
            text: "Prepare the central counter-strike with ...e5 or ...c5 to challenge White's spatial dominance in the center.",
        },
        AdviceItem {
            kind: AdviceKind::Trade,
            text: "Preserve your dark-squared bishop on g7; it is essential for defending your king and exerting long-range pressure.",
        },
        AdviceItem {
            kind: AdviceKind::Watch,
            text: "Watch for White's central pushes like e4-e5 or d4-d5, and ensure your knights have active retreat or outpost squares.",
        },
    ],
};

// ---------------------------------------------------------------------------
// 3. Modern Defense
// ---------------------------------------------------------------------------

static MODERN_THEORY: FamilyTheory = FamilyTheory {
    id: "modern",
    title: "Modern Defense",
    big_idea: "Black plays 1...g6, immediately conceding the broad pawn center to White while developing the g7 bishop along the long diagonal. Black delays committing the central pawns to react flexibly to White's setup, striking back later with ...c5, ...e5, or queenside pawn advances.",
    pawn_structure: "Fluid and asymmetric. Black usually keeps pawns on d6 and g6, waiting for the right moment to challenge White's d4/e4 center with ...c5 or ...e5.",
    plans_for_player: &[
        "Fianchetto the king's bishop on g7 to exert indirect pressure on White's d4 pawn.",
        "Prepare the central pawn counter-strikes ...c5 or ...e5 depending on White's piece placement.",
        "Expand on the queenside with ...a6 and ...b5 when White castles long (the 150 Attack); otherwise prefer ...c5 or ...e5.",
        "Maneuver knights flexibly to d7, e7, or c6 to avoid early tactical targets.",
    ],
    plans_for_opponent: &[
        "Occupy the center with d4, e4, and c4 to squeeze Black with a large space advantage.",
        "Form an aggressive pawn storm with f4 (Austrian Attack) or castle queenside and push h4-h5.",
        "Trade off Black's key g7 bishop with Be3 and Qd2 followed by Bh6.",
        "Restrict Black's pawn breaks (...c5/...e5) to keep Black cramped.",
    ],
    typical_piece_placement: "The bishop sits on g7. Pawns go to g6, d6, and often a6/b5. Knights develop to f6 (the Learn repertoire plays ...Nf6 in most lines and always castles short), and to d7, e7, h6, c6 or a6 when a setup calls for it (as in the Learn lines against 2.Bf4 (1.d4), 2.Bc4 and the King's Indian Attack set-ups). Black keeps ...c5 and ...e5 in reserve and delays them until the pieces are developed.",
    common_mistakes: &[
        "Playing passively without ever executing a central pawn break, letting White slowly suffocate Black.",
        "Allowing White to trade dark-squared bishops with Bh6 and smash open the h-file with h4-h5.",
        "Pushing queenside pawns without adequate king safety, exposing the king to a central counter-blast.",
        "Prematurely opening the center before finishing basic piece development.",
    ],
    key_traps_or_tactics: &[
        "Long diagonal pressure: once the d4 pawn is exchanged after ...c5, the g7-bishop looks along the long diagonal toward White's queenside (b2 pawn and a1 rook).",
        "Queenside expansion with ...a6, ...b5 and ...b4 harassing White's c3-knight to undermine White's defense of the e4-pawn.",
    ],
    when_to_choose_it: "Choose the Modern Defense if you prefer deep strategic maneuvering, asymmetric positions, psychological flexibility, and counter-punching rather than memorizing rigid move orders.",
};

static MODERN_AFTER_BOOK_DEFAULT: AfterBook = AfterBook {
    position_character: "Semi-open, asymmetrical board with White enjoying more central territory and Black possessing dynamic counter-attacking potential.",
    plan_summary: "Strike at White's extended center with ...c5 or ...e5, play ...a6 and ...b5 if White castles long (as Learn does against the 150 Attack), and use the g7 bishop's long diagonal.",
    advice: &[
        AdviceItem {
            kind: AdviceKind::Break,
            text: "Execute the ...c5 or ...e5 break to challenge White's central pawns and open lines for your pieces.",
        },
        AdviceItem {
            kind: AdviceKind::Watch,
            text: "Be vigilant against White's h4-h5 pawn storm. If White pushes h4, consider answering with ...h5 to freeze the kingside.",
        },
        AdviceItem {
            kind: AdviceKind::Trade,
            text: "If White sets up Be3, Qd2 and Bh6 against your g7 bishop, answer with ...a6 and ...b5 queenside counterplay, as Learn does.",
        },
    ],
};

// ---------------------------------------------------------------------------
// 4. Pirc Defense
// ---------------------------------------------------------------------------

static PIRC_THEORY: FamilyTheory = FamilyTheory {
    id: "pirc",
    title: "Pirc Defense",
    big_idea: "Black begins with 1...d6 and 2...Nf6, tempting White to occupy the center with e4 and d4 before establishing the g7 fianchetto. Black aims to undermine White's broad pawn center through targeted piece pressure and timely central breaks like ...c5 or ...e5.",
    pawn_structure: "Black maintains a solid pawn wedge on d6 and g6. White typically controls d4 and e4, creating a sharp clash between White's classical center and Black's hypermodern counterplay.",
    plans_for_player: &[
        "Pressure White's e4 and d4 pawns using the f6 knight and g7 bishop.",
        "Strike the center with ...e5 or ...c5 to challenge White's spatial dominance.",
        "Gain queenside space with ...a6 and ...b5 to create counterplay on the queenside.",
        "Use outposts like c5 or e5 for knights once central files open up.",
    ],
    plans_for_opponent: &[
        "Build a direct kingside attack with f3, Be3, Qd2, and Bh6 (the 150 Attack).",
        "Overwhelm Black centrally with the three-pawn Austrian Attack (f4, d4, e4).",
        "Maintain calm positional pressure with Classical development (Nf3, Be2, O-O).",
        "Deny Black counterplay on the queenside by controlling the b5 and c5 squares.",
    ],
    typical_piece_placement: "Pawns on d6, g6, and c6/a6. The dark-squared bishop sits on g7. Knights develop on f6 and d7 (or c6). The king castles quickly to safety on g8.",
    common_mistakes: &[
        "Failing to challenge White's center early, allowing White to roll forward with e5 or f5.",
        "Ignoring White's pawn storm on the h-file in opposite-side castling setups.",
        "Playing passively without contesting White's broad pawn center with timely ...c5 or ...e5 breaks.",
        "Misplacing pieces where they obstruct the g7 bishop's long diagonal.",
    ],
    key_traps_or_tactics: &[
        "Tactical shots on e4: removing the c3 defender with ...b4, winning White's e4 pawn with the f6 knight.",
        "Pins along the e1-a5 diagonal with ...Qa5, putting tactical pressure on White's c3-knight.",
    ],
    when_to_choose_it: "Choose the Pirc if you want a reliable, combative defense against 1.e4 that allows you to fight for a win from move one without symmetrical drawish tendencies.",
};

static PIRC_AFTER_BOOK_DEFAULT: AfterBook = AfterBook {
    position_character: "Semi-open with asymmetric pawn structures; White possesses more central space, while Black has rapid development and sharp counter-punching resources.",
    plan_summary: "Break open the center with ...e5 or ...c5 to relieve spatial pressure, or expand on the queenside with ...b5 to distract White's attacking forces.",
    advice: &[
        AdviceItem {
            kind: AdviceKind::Break,
            text: "Prepare the ...c5 or ...e5 break. Timing is everything: strike before White organizes an unstoppable kingside attack.",
        },
        AdviceItem {
            kind: AdviceKind::Watch,
            text: "Watch out for e4-e5 pushes by White that kick your f6 knight and disrupt your piece coordination.",
        },
        AdviceItem {
            kind: AdviceKind::Trade,
            text: "Trade off White's active attacking pieces (especially the c3 knight or d3 bishop) to dampen their kingside initiative.",
        },
        AdviceItem {
            kind: AdviceKind::Endgame,
            text: "If you trade into an endgame, your compact pawn structure gives White few targets to aim at.",
        },
    ],
};

// ---------------------------------------------------------------------------
// 5. Italian Game
// ---------------------------------------------------------------------------

static ITALIAN_THEORY: FamilyTheory = FamilyTheory {
    id: "italian",
    title: "Italian Game",
    big_idea: "White develops the light-squared bishop to c4 on move 3, targeting Black's vulnerable f7 pawn and taking control of the center. White aims for harmonious, classical piece development, preparing to build a full pawn center with c3 and d4 or playing the quiet Giuoco Pianissimo.",
    pawn_structure: "Open or semi-open center with pawns on e4 and e5. In the quiet Giuoco Pianissimo, White establishes pawns on c3 and d3 while Black maintains pawns on d6 and c7 with a knight on c6.",
    plans_for_player: &[
        "Support the center with c3 and prepare the d4 pawn break to seize central control.",
        "Maneuver the b1 knight via d2-f1-g3 to join the kingside attack.",
        "Pressure Black's f7 square and pin Black's f6 knight with Bg5.",
        "Secure the c4 bishop on b3 or a2 to maintain pressure along the a2-g8 diagonal.",
    ],
    plans_for_opponent: &[
        "Counter-attack White's e4 pawn with ...Nf6 (Two Knights Defense) or maintain central balance with ...Bc5.",
        "Neutralize White's c4 bishop by trading it with ...Be6; keep your own bishop safe with ...a6 and ...Ba7.",
        "Achieve the central counter-break ...d5 to contest the center on equal terms.",
        "Maneuver knights to e7 and g6 to support kingside defense and central control.",
    ],
    typical_piece_placement: "Bishop on c4 (retreated to b3 or a2). Pawns on e4, c3, and d3. Knights on f3 and d2 (heading to g3). Castled king on g1, rook on e1, and dark bishop on g5 or e3.",
    common_mistakes: &[
        "Pushing d4 too quickly before completing kingside development, losing the central pawn.",
        "Allowing Black to pin the f3 knight with ...Bg4 without a ready answer like h3 or Nbd2.",
        "Leaving the c4 bishop exposed to tactics with ...Nxe4 followed by ...d5.",
        "Neglecting the b1 knight's development while maneuvering on the wings.",
    ],
    key_traps_or_tactics: &[
        "Center Fork Trick: 1.e4 e5 2.Nf3 Nc6 3.Bc4 Nf6 4.Nc3?! Nxe4! 5.Nxe4 d5, where Black forks bishop and knight to regain the piece with central equality.",
        "Fried Liver Attack: 1.e4 e5 2.Nf3 Nc6 3.Bc4 Nf6 4.Ng5 d5 5.exd5 Nxd5?! 6.Nxf7! Kxf7 7.Qf3+ exposing the Black king to a deadly attack.",
        "Legal's Mate trap when Black prematurely pins White's f3 knight with ...Bg4.",
    ],
    when_to_choose_it: "Choose the Italian Game if you want classical, principled chess with clear strategic goals, fluid piece play, and both quiet positional and sharp tactical options.",
};

static ITALIAN_AFTER_BOOK_DEFAULT: AfterBook = AfterBook {
    position_character: "Semi-open classical center with balanced pawn structures and rich maneuvering possibilities for both sides.",
    plan_summary: "If you have reached the quiet Giuoco Pianissimo setup (pawns on c3 and d3, bishop on c4), complete knight maneuvers (Nbd2-f1-g3), safeguard the c4 bishop on b3, and prepare d4 or Bg5.",
    advice: &[
        AdviceItem {
            kind: AdviceKind::Break,
            text: "In the quiet Giuoco Pianissimo setup, prepare the d3-d4 central push once your pieces are coordinated and your king is securely castled.",
        },
        AdviceItem {
            kind: AdviceKind::Trade,
            text: "Avoid allowing Black to exchange your active light-squared bishop on b3 for a knight without significant positional compensation.",
        },
        AdviceItem {
            kind: AdviceKind::Watch,
            text: "If Black has not yet played ...d5, watch for that freeing break. Be ready to maintain central tension rather than ceding the center prematurely.",
        },
        AdviceItem {
            kind: AdviceKind::Endgame,
            text: "In the endgame, the side with the better bishop and healthier central pawn structure holds the upper hand.",
        },
    ],
};

// ---------------------------------------------------------------------------
// 6. Caro-Kann Defense
// ---------------------------------------------------------------------------

static CARO_KANN_THEORY: FamilyTheory = FamilyTheory {
    id: "caro-kann",
    title: "Caro-Kann Defense",
    big_idea: "Black supports the central ...d5 push with 1...c6, intending to challenge White's e4 pawn on move 2. Unlike the French Defense (1...e6), the Caro-Kann allows Black to freely develop the light-squared bishop outside the pawn chain to f5 or g4 before locking the structure with ...e6.",
    pawn_structure: "Solid and resilient pawn chain with pawns on c6, e6, and f7. In the Classical Variation, White obtains a 4 vs 3 queenside pawn majority while Black possesses a 4 vs 3 kingside majority.",
    plans_for_player: &[
        "Develop the light-squared bishop to f5 or g4 before playing ...e6.",
        "Break open White's center later in the middlegame with the thematic ...c5 pawn strike.",
        "Solidify the center and trade pieces toward a favorable, solid endgame.",
        "Use open files (c-file or d-file) for heavy piece counterplay.",
    ],
    plans_for_opponent: &[
        "Gain space in the center with the Advance Variation (3.e5) and restrict Black's queenside.",
        "Open lines with the Panov-Botvinnik Attack (3.exd5 cxd5 4.c4) to create active piece play, sometimes at the cost of an isolated d-pawn.",
        "Attack Black's kingside before Black consolidates their ultra-solid pawn structure.",
    ],
    typical_piece_placement: "Pawns on c6 and e6. Light-squared bishop on f5 or g4 (often exchanged for White's bishop on d3). Dark-squared bishop on e7. Knights on d7 and f6. King castled to g8.",
    common_mistakes: &[
        "Playing ...e6 before developing the light-squared bishop, turning the position into an inferior French Defense.",
        "Letting White trap the bishop with h4-h5 because ...h6 was not played.",
        "Neglecting the ...c5 break in the Advance Variation, allowing White to maintain an unshakeable space bind.",
        "Allowing White's knight to settle uncontested on the e5 outpost.",
    ],
    key_traps_or_tactics: &[
        "Smothered mate trap: 1.e4 c6 2.d4 d5 3.Nc3 dxe4 4.Nxe4 Nd7 5.Qe2 Ngf6?? 6.Nd6# smothered checkmate.",
        "Bishop hunt tactic: in the 4...Bf5 line, White pushes h4 and h5, trapping Black's bishop if Black forgets to create an escape square with ...h6.",
        "Panov Attack: dynamic piece play in which White's d-pawn can become isolated after c4xd5.",
    ],
    when_to_choose_it: "Choose the Caro-Kann if you value rock-solid pawn structures, clear plans, bishop activity, and grinding out endgame advantages with minimal tactical vulnerability.",
};

static CARO_KANN_AFTER_BOOK_DEFAULT: AfterBook = AfterBook {
    position_character: "Solid semi-open position; White holds central space while Black keeps a compact pawn structure with few early weaknesses.",
    plan_summary: "Complete development and challenge White's center. If your c-pawn is still on c6, the ...c5 break is the way to do it.",
    advice: &[
        AdviceItem {
            kind: AdviceKind::Break,
            text: "If your c-pawn is still on c6, play the ...c5 pawn break to challenge White's d4 pawn.",
        },
        AdviceItem {
            kind: AdviceKind::Endgame,
            text: "In an endgame, Black's compact pawn structure gives White few weaknesses to attack, so play for piece activity.",
        },
    ],
};

// ---------------------------------------------------------------------------
// Move-by-Move Annotations Table
// ---------------------------------------------------------------------------

static ANNOTATIONS: &[LineAnnotation] = &[
    // --- Queen's Gambit: Main Trunk ---
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4"],
        annotation: Annotation {
            explanation: "White stakes a claim in the center, controls e5 and c5, and opens the diagonal for the dark-squared bishop.",
            alternative: Some("1.e4 is the main alternative, leading to open and tactical positions."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5"],
        annotation: Annotation {
            explanation: "Black establishes a solid central pawn, preventing White from playing e4 and taking full central domination.",
            alternative: Some("1...Nf6 prevents e4 flexibly, often leading to Indian defenses."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4"],
        annotation: Annotation {
            explanation: "The Queen's Gambit: White attacks Black's d5 pawn from the flank, aiming to remove it and build a dominant e4/d4 center.",
            alternative: Some("2.Nf3 or 2.Bf4 lead to quieter setups like the London System."),
        },
    },

    // --- Queen's Gambit Declined (QGD) Main Line & Tartakower ---
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6"],
        annotation: Annotation {
            explanation: "The Queen's Gambit Declined: Black solidly reinforces d5 with a pawn, maintaining a strong point in the center.",
            alternative: Some("2...c6 leads to the Slav Defense, keeping the light-squared bishop unblocked."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3"],
        annotation: Annotation {
            explanation: "White develops the queen's knight to its most active square, increasing pressure against d5 and preparing e4.",
            alternative: Some("3.Nf3 is also very popular, delaying the knight commitment on c3."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6"],
        annotation: Annotation {
            explanation: "Black develops naturally, adding a crucial defender to the d5 stronghold and controlling e4.",
            alternative: Some("3...c5 enters the Tarrasch Defense, immediately counter-attacking White's center."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5"],
        annotation: Annotation {
            explanation: "White pins Black's f6 knight against the queen, indirectly undermining Black's defense of the d5 pawn.",
            alternative: Some("4.Nf3 or 4.cxd5 (Exchange Variation) are major positional alternatives."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7"],
        annotation: Annotation {
            explanation: "Black breaks the pin on the f6 knight, prepares kingside castling, and keeps the position compact.",
            alternative: Some("4...Nbd7 invites the Elephant Trap if White greedily takes on d5."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7", "e3"],
        annotation: Annotation {
            explanation: "White solidifies the d4 pawn and opens the path for the light-squared bishop to develop to d3 or e2.",
            alternative: Some("5.Nf3 is often played first before committing the e-pawn."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7", "e3", "O-O"],
        annotation: Annotation {
            explanation: "Black tucks the king into safety and brings the rook closer to the center.",
            alternative: Some("5...h6 forces White's bishop to declare its intentions immediately."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7", "e3", "O-O", "Nf3"],
        annotation: Annotation {
            explanation: "White develops the king's knight to control e5 and complete kingside minor piece development.",
            alternative: Some("6.Rc1 prepares to use the c-file once it opens."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7", "e3", "O-O", "Nf3", "h6"],
        annotation: Annotation {
            explanation: "Black puts the question to White's bishop, asking it to either capture on f6 or retreat to h4.",
            alternative: Some("6...Nbd7 or 6...b6 are also standard classical continuations."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7", "e3", "O-O", "Nf3", "h6", "Bh4"],
        annotation: Annotation {
            explanation: "White retreats while keeping the bishop on the h4-d8 diagonal, where it still eyes the f6 knight.",
            alternative: Some("7.Bxf6 gives up the bishop pair but simplifies the pawn struggle."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7", "e3", "O-O", "Nf3", "h6", "Bh4", "b6"],
        annotation: Annotation {
            explanation: "The Tartakower Defense: Black prepares to fianchetto the light-squared bishop to b7, solving its passive placement.",
            alternative: Some("7...Ne4 enters the Lasker Defense, exchanging minor pieces to relieve cramped space."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7", "e3", "O-O", "Nf3", "h6", "Bh4", "b6", "Bd3"],
        annotation: Annotation {
            explanation: "White develops the bishop aggressively towards the kingside and prepares castling.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "Bg5", "Be7", "e3", "O-O", "Nf3", "h6", "Bh4", "b6", "Bd3", "Bb7"],
        annotation: Annotation {
            explanation: "Black places the bishop on the long diagonal, where it backs up d5 and looks toward e4 once the d5 pawn moves, and prepares the ...c5 counter-strike.",
            alternative: Some("8...dxc4 9.Bxc4 c5 is another standard plan."),
        },
    },

    // --- QGD Exchange Variation (Carlsbad Structure) ---
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5"],
        annotation: Annotation {
            explanation: "The Exchange Variation: White clarifies the central structure, creating the asymmetrical Carlsbad pawn formation.",
            alternative: Some("4.Bg5 maintains tension in the center."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5"],
        annotation: Annotation {
            explanation: "Black recaptures toward the center, opening the c8-h3 diagonal for the light-squared bishop.",
            alternative: Some("4...Nxd5 is playable but allows White to build an ideal center with e4."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5", "Bg5"],
        annotation: Annotation {
            explanation: "White pins the f6 knight, reducing Black's control over the key e4 square and developing actively.",
            alternative: Some("5.Bf4 develops the bishop to an active diagonal without pinning."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5", "Bg5", "c6"],
        annotation: Annotation {
            explanation: "Black reinforces d5, creating the Carlsbad pawn setup (pawns on c6 and d5 against White's d4).",
            alternative: Some("5...Be7 breaks the pin immediately."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5", "Bg5", "c6", "e3"],
        annotation: Annotation {
            explanation: "White solidifies d4 and prepares to develop the light-squared bishop and queen.",
            alternative: Some("6.Qc2 prevents Black's light-squared bishop from reaching f5."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5", "Bg5", "c6", "e3", "Be7"],
        annotation: Annotation {
            explanation: "Black unpins the knight and prepares to castle.",
            alternative: Some("6...Bf5 is possible if White has not played Qc2."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5", "Bg5", "c6", "e3", "Be7", "Bd3"],
        annotation: Annotation {
            explanation: "White places the bishop on its most aggressive diagonal, pointing directly at Black's kingside.",
            alternative: Some("7.Qc2 prepares Bd3 and a battery against h7."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5", "Bg5", "c6", "e3", "Be7", "Bd3", "O-O"],
        annotation: Annotation {
            explanation: "Black castles kingside into safety.",
            alternative: Some("7...Nbd7 prepares a flexible knight maneuver to f8."),
        },
    },

    // --- Slav Defense ---
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6"],
        annotation: Annotation {
            explanation: "The Slav Defense: Black supports d5 with the c-pawn, keeping the c8-bishop's diagonal completely open.",
            alternative: Some("2...e6 blocks in Black's light-squared bishop."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6", "Nf3"],
        annotation: Annotation {
            explanation: "White develops naturally, preventing Black's ...e5 break and maintaining central control.",
            alternative: Some("3.Nc3 is the other natural developing move."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6", "Nf3", "Nf6"],
        annotation: Annotation {
            explanation: "Black develops the knight to f6, keeping maximum flexibility.",
            alternative: Some("3...dxc4 immediately accepts the pawn."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6", "Nf3", "Nf6", "Nc3"],
        annotation: Annotation {
            explanation: "White applies pressure to d5 and controls the key e4 square.",
            alternative: Some("4.e3 prepares to recapture on c4 with the bishop and enters the Slow Slav."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6", "Nf3", "Nf6", "Nc3", "dxc4"],
        annotation: Annotation {
            explanation: "The Main Line Slav: Black captures on c4 and plans to bring the light-squared bishop to f5 before playing ...e6.",
            alternative: Some("4...e6 enters the Semi-Slav Defense."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6", "Nf3", "Nf6", "Nc3", "dxc4", "a4"],
        annotation: Annotation {
            explanation: "White stops Black from protecting the c4 pawn with ...b5, securing the future recapture Bxc4.",
            alternative: Some("5.e4 b5 allows Black to cling to the extra pawn with sharp play."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6", "Nf3", "Nf6", "Nc3", "dxc4", "a4", "Bf5"],
        annotation: Annotation {
            explanation: "Black activates the light-squared bishop to f5 before the e-pawn moves to e6.",
            alternative: Some("5...Bg4 develops the bishop to the other side, attacking the f3 knight."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6", "Nf3", "Nf6", "Nc3", "dxc4", "a4", "Bf5", "e3"],
        annotation: Annotation {
            explanation: "White prepares to recapture on c4 with the bishop while cementing control over d4.",
            alternative: Some("6.Ne5 prepares to regain the c4 pawn with Nxc4."),
        },
    },

    // --- Tarrasch Defense ---
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "c5"],
        annotation: Annotation {
            explanation: "The Tarrasch Defense: Black immediately counter-strikes in the center with ...c5, aiming for active piece play and accepting that the d-pawn may become isolated later.",
            alternative: Some("3...Nf6 is the solid classical QGD."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "c5", "cxd5"],
        annotation: Annotation {
            explanation: "White captures on d5 to clarify Black's central pawn structure.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "c5", "cxd5", "exd5"],
        annotation: Annotation {
            explanation: "Black recaptures toward the center, opening the c8-h3 diagonal for the light-squared bishop and accepting potential pawn isolation after later central exchanges.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "c5", "cxd5", "exd5", "Nf3"],
        annotation: Annotation {
            explanation: "White develops the knight to support d4 and control e5.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "c5", "cxd5", "exd5", "Nf3", "Nc6"],
        annotation: Annotation {
            explanation: "Black develops the queen's knight to pressure White's d4 pawn and control e5.",
            alternative: Some("5...Nf6 develops the other knight first."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "c5", "cxd5", "exd5", "Nf3", "Nc6", "g3"],
        annotation: Annotation {
            explanation: "White prepares to fianchetto the bishop on g2, aiming it along the long diagonal toward d5.",
            alternative: Some("6.e3 is quieter and puts less pressure on d5."),
        },
    },

    // --- Queen's Gambit Accepted (QGA) ---
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "dxc4"],
        annotation: Annotation {
            explanation: "The Queen's Gambit Accepted: Black gives up the center temporarily, aiming for active piece play and queenside counterplay.",
            alternative: Some("2...e6 or 2...c6 are the main solid declines."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "dxc4", "Nf3"],
        annotation: Annotation {
            explanation: "White develops and prevents Black from playing an immediate ...e5 freeing strike.",
            alternative: Some("3.e4 seizes the entire center immediately."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "dxc4", "Nf3", "Nf6"],
        annotation: Annotation {
            explanation: "Black develops smoothly and prepares ...e6 and ...c5.",
            alternative: Some("3...a6 prepares ...b5 to challenge White's recapture."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "dxc4", "Nf3", "Nf6", "e3"],
        annotation: Annotation {
            explanation: "White opens the diagonal for the light-squared bishop to recapture on c4.",
            alternative: Some("4.Qa4+ is a less common way to go after the c4 pawn."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "dxc4", "Nf3", "Nf6", "e3", "e6"],
        annotation: Annotation {
            explanation: "Black prepares to develop the dark-squared bishop and castle.",
            alternative: Some("4...Bg4 pins the knight actively."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "dxc4", "Nf3", "Nf6", "e3", "e6", "Bxc4"],
        annotation: Annotation {
            explanation: "White recaptures the gambit pawn with a well-placed central bishop.",
            alternative: Some("5.Qe2 delays bishop recapture."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "dxc4", "Nf3", "Nf6", "e3", "e6", "Bxc4", "c5"],
        annotation: Annotation {
            explanation: "Black strikes at White's d4 center, ensuring counterplay and open diagonals.",
            alternative: Some("5...a6 prepares ...b5 and ...Bb7."),
        },
    },
    LineAnnotation {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "dxc4", "Nf3", "Nf6", "e3", "e6", "Bxc4", "c5", "O-O"],
        annotation: Annotation {
            explanation: "White castles into safety, completing basic development.",
            alternative: Some("6.Qe2 or 6.Nc3 keep central tension."),
        },
    },

    // -----------------------------------------------------------------------
    // King's Indian Defense Lines
    // -----------------------------------------------------------------------
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6"],
        annotation: Annotation {
            explanation: "Black prevents White from playing 2.e4 immediately while keeping open multiple hypermodern defense choices.",
            alternative: Some("1...d5 enters classical open or semi-open queen's pawn setups."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4"],
        annotation: Annotation {
            explanation: "White expands on the queenside, gaining space and preparing Nc3 to establish a strong center.",
            alternative: Some("2.Nf3 or 2.Bf4 avoid early theory."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6"],
        annotation: Annotation {
            explanation: "Black commits to fianchettoing the king's bishop to g7, the cornerstone of the King's Indian Defense.",
            alternative: Some("2...e6 prepares the Nimzo-Indian or Queen's Indian Defense."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3"],
        annotation: Annotation {
            explanation: "White develops toward the center and prepares to play e4 next move.",
            alternative: Some("3.g3 prepares the Fianchetto Variation."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7"],
        annotation: Annotation {
            explanation: "Black places the bishop on the long a1-h8 diagonal; its pressure on the center grows as the pieces and pawns in front of it move.",
            alternative: Some("3...d5 enters the Grünfeld Defense."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4"],
        annotation: Annotation {
            explanation: "White seizes the full classical pawn center with d4, c4, and e4.",
            alternative: Some("4.Nf3 delays committing the e-pawn."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6"],
        annotation: Annotation {
            explanation: "Black stops White from playing e5, controls e5 and c5, and prepares the ...e5 central break.",
            alternative: Some("4...O-O allows 5.e5 kicking the knight immediately."),
        },
    },

    // Classical / Mar del Plata Line
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3"],
        annotation: Annotation {
            explanation: "The Classical Variation: White develops smoothly and harmoniously toward kingside castling.",
            alternative: Some("5.f3 enters the Sämisch; 5.f4 enters the Four Pawns Attack; 5.Be2 can prepare the Averbakh or Classical lines."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O"],
        annotation: Annotation {
            explanation: "Black secures king safety before launching operations against White's center.",
            alternative: Some("5...c5 invites sharp Benoni-style structures."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2"],
        annotation: Annotation {
            explanation: "White prepares to castle and keeps options open for the dark-squared bishop.",
            alternative: Some("6.Bg5 or 6.h3 are dangerous sideline ideas."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2", "e5"],
        annotation: Annotation {
            explanation: "The critical KID central strike: Black challenges White's d4 pawn and forces White to make a central decision.",
            alternative: Some("6...c5 or 6...Nbd7 are playable alternatives."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2", "e5", "O-O"],
        annotation: Annotation {
            explanation: "White castles calmly, maintaining central tension without rushing to close the center.",
            alternative: Some("7.d5 closes the center; 7.dxe5 opens files with queens off."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2", "e5", "O-O", "Nc6"],
        annotation: Annotation {
            explanation: "Black adds the knight to the pressure on White's d4 pawn.",
            alternative: Some("7...Nbd7 (Old Main Line) or 7...exd4 are other key choices."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2", "e5", "O-O", "Nc6", "d5"],
        annotation: Annotation {
            explanation: "White locks the center with d5, setting up the classic Mar del Plata clash: White attacks the queenside, Black the kingside.",
            alternative: Some("8.Be3 holds the center open a bit longer."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2", "e5", "O-O", "Nc6", "d5", "Ne7"],
        annotation: Annotation {
            explanation: "The d5 pawn attacks the c6 knight, so it steps back to e7, where it guards f5 and supports the coming ...f5 pawn break.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2", "e5", "O-O", "Nc6", "d5", "Ne7", "Ne1"],
        annotation: Annotation {
            explanation: "White moves the knight out of the way to play f3, supporting e4 and clearing the way for Nd3 and c5.",
            alternative: Some("9.b4 (Bayonet Attack) expands on the queenside at top speed."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2", "e5", "O-O", "Nc6", "d5", "Ne7", "Ne1", "Nd7"],
        annotation: Annotation {
            explanation: "Black unblocks the f-pawn to prepare the thematic ...f5 advance.",
            alternative: Some("9...Ne8 is another valid way to prepare ...f5."),
        },
    },

    // Sämisch Variation
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f3"],
        annotation: Annotation {
            explanation: "The Sämisch Variation: White cements e4 with f3, preparing Be3 and Qd2 to castle queenside and storm the kingside with g4/h4.",
            alternative: Some("5.Nf3 enters the Classical lines."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f3", "O-O"],
        annotation: Annotation {
            explanation: "Black castles kingside, trusting piece counterplay against White's slower setup.",
            alternative: Some("5...c5 strikes at d4 before castling."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f3", "O-O", "Be3"],
        annotation: Annotation {
            explanation: "White develops the bishop to prepare the battery with Qd2 and control key dark squares.",
            alternative: Some("6.Bg5 or 6.Nge2 are alternative piece orders."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f3", "O-O", "Be3", "e5"],
        annotation: Annotation {
            explanation: "Black strikes at d4 to force White's hand in the center.",
            alternative: Some("6...c5 strikes at White's center in Benoni fashion; 6...Nc6 prepares the Panno setup."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f3", "O-O", "Be3", "e5", "d5"],
        annotation: Annotation {
            explanation: "White closes the center, preparing opposite-side castling and a pawn assault on Black's king.",
            alternative: Some("7.Nge2 keeps central tension."),
        },
    },

    // Fianchetto Variation
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nf3", "Bg7", "g3"],
        annotation: Annotation {
            explanation: "The Fianchetto Variation: White prepares to fianchetto the bishop to g2 to blunt Black's kingside attack and control the long diagonal.",
            alternative: Some("4.Nc3 allows sharper lines with e4."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nf3", "Bg7", "g3", "O-O"],
        annotation: Annotation {
            explanation: "Black castles quickly to safety.",
            alternative: Some("4...d5 leads to Grünfeld territory."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nf3", "Bg7", "g3", "O-O", "Bg2"],
        annotation: Annotation {
            explanation: "White completes the kingside fianchetto, securing king safety.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nf3", "Bg7", "g3", "O-O", "Bg2", "d6"],
        annotation: Annotation {
            explanation: "Black prepares ...e5 and controls e5 and c5.",
            alternative: Some("5...c5 challenges d4 directly in Benoni style."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nf3", "Bg7", "g3", "O-O", "Bg2", "d6", "O-O"],
        annotation: Annotation {
            explanation: "White castles kingside, entering a solid positional struggle.",
            alternative: Some("6.Nc3 prepares e4."),
        },
    },

    // Four Pawns Attack
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f4"],
        annotation: Annotation {
            explanation: "The Four Pawns Attack: White aggressively mobilizes four central pawns (c4, d4, e4, f4) to overwhelm Black.",
            alternative: Some("5.Nf3 is much safer and more classical."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f4", "O-O"],
        annotation: Annotation {
            explanation: "Black stays calm and castles, preparing to counter-attack White's overextended pawn center.",
            alternative: Some("5...c5 strikes immediately at d4."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f4", "O-O", "Nf3"],
        annotation: Annotation {
            explanation: "White develops a piece to support the vast pawn center.",
            alternative: Some("6.Be2 is quieter."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "f4", "O-O", "Nf3", "c5"],
        annotation: Annotation {
            explanation: "The thematic counter-strike: Black detonates the center with ...c5, exploiting White's lack of development.",
            alternative: None,
        },
    },

    // Averbakh Variation
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Be2", "O-O", "Bg5"],
        annotation: Annotation {
            explanation: "The Averbakh Variation: the bishop attacks the f6 knight. If Black plays the usual ...e5, White can answer dxe5 dxe5 Qxd8 and the queens come off.",
            alternative: Some("6.Nf3 leads to the Classical Variation."),
        },
    },
    LineAnnotation {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Be2", "O-O", "Bg5", "c5"],
        annotation: Annotation {
            explanation: "Black strikes at d4 with ...c5, circumventing White's intended pressure against an early ...e5 push.",
            alternative: Some("6...h6 7.Be3 e5 is also playable."),
        },
    },

    // -----------------------------------------------------------------------
    // Modern Defense Lines
    // -----------------------------------------------------------------------
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6"],
        annotation: Annotation {
            explanation: "The Modern Defense: Black immediately prepares to fianchetto the bishop on g7 without committing central pawns.",
            alternative: Some("1...e5, 1...c5, or 1...e6 are classical replies to 1.e4."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4"],
        annotation: Annotation {
            explanation: "White claims ideal classical central control with d4 and e4.",
            alternative: Some("2.Nf3 or 2.c4 are playable flexible choices."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7"],
        annotation: Annotation {
            explanation: "Black develops the bishop along the long diagonal, applying pressure against White's d4 pawn.",
            alternative: Some("2...d6 can transpose into the Pirc Defense."),
        },
    },

    // Modern vs e4: Austrian Attack
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3"],
        annotation: Annotation {
            explanation: "White protects e4 and controls key central squares.",
            alternative: Some("3.c4 or 3.Nf3 are major alternatives."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3", "d6"],
        annotation: Annotation {
            explanation: "Black controls e5 and c5 while opening diagonals for the light-squared bishop.",
            alternative: Some("3...c5 or 3...a6 are sharp flank choices."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3", "d6", "f4"],
        annotation: Annotation {
            explanation: "The Austrian Attack: White creates a massive three-pawn center aiming to blast Black off the board.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3", "d6", "f4", "Nf6"],
        annotation: Annotation {
            explanation: "Black develops the knight to challenge White's e4 pawn.",
            alternative: Some("4...a6 prepares queenside counterplay with ...b5."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3", "d6", "f4", "Nf6", "Nf3"],
        annotation: Annotation {
            explanation: "White develops the knight to reinforce the center and prepare kingside castling.",
            alternative: Some("5.Bd3 is also standard."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3", "d6", "f4", "Nf6", "Nf3", "O-O"],
        annotation: Annotation {
            explanation: "Black castles into safety before launching operations against White's center.",
            alternative: Some("5...c5 counter-attacks the d4 pawn directly."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3", "d6", "f4", "Nf6", "Nf3", "O-O", "Bd3"],
        annotation: Annotation {
            explanation: "White develops the bishop to protect e4 and eye the kingside.",
            alternative: Some("6.Be2 is quieter."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3", "d6", "f4", "Nf6", "Nf3", "O-O", "Bd3", "Na6"],
        annotation: Annotation {
            explanation: "Black routes the knight to a6 to support the ...c5 break while avoiding d4-d5 with tempo on a knight on c6.",
            alternative: Some("6...Nc6 pressures d4 immediately."),
        },
    },

    // Modern vs e4: Classical
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nf3"],
        annotation: Annotation {
            explanation: "White develops calmly, controlling e5 and preventing early ...e5 counterplay.",
            alternative: Some("3.Nc3 is more flexible."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nf3", "d6"],
        annotation: Annotation {
            explanation: "Black prepares to strike with ...c5 or ...e5.",
            alternative: Some("3...c5 challenges the d4 pawn at once."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nf3", "d6", "Be2"],
        annotation: Annotation {
            explanation: "White develops solidly and prepares to castle kingside.",
            alternative: Some("4.c3 supports the d4 pawn solidly."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nf3", "d6", "Be2", "Nf6"],
        annotation: Annotation {
            explanation: "Black attacks White's e4 pawn, forcing White to defend it.",
            alternative: Some("4...Nd7 keeps pieces flexible."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nf3", "d6", "Be2", "Nf6", "Nc3"],
        annotation: Annotation {
            explanation: "White develops the knight to defend e4.",
            alternative: Some("5.Nbd2 defends e4 while keeping the c-pawn free."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nf3", "d6", "Be2", "Nf6", "Nc3", "O-O"],
        annotation: Annotation {
            explanation: "Black castles kingside into safety.",
            alternative: Some("5...a6 prepares queenside expansion."),
        },
    },

    // Modern vs d4
    LineAnnotation {
        family_id: "modern",
        moves: &["d4", "g6"],
        annotation: Annotation {
            explanation: "The Modern Defense against 1.d4: Black fianchettoes the bishop to probe White's setup.",
            alternative: Some("1...Nf6 or 1...d5 are standard replies."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["d4", "g6", "c4"],
        annotation: Annotation {
            explanation: "White establishes queenside space and prepares Nc3.",
            alternative: Some("2.e4 transposes to 1.e4 lines."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["d4", "g6", "c4", "Bg7"],
        annotation: Annotation {
            explanation: "Black completes the fianchetto and pressures d4.",
            alternative: Some("2...f5 enters the Dutch Defense."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["d4", "g6", "c4", "Bg7", "Nc3"],
        annotation: Annotation {
            explanation: "White develops toward the center and prepares e4.",
            alternative: Some("3.Nf3 develops smoothly."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["d4", "g6", "c4", "Bg7", "Nc3", "d6"],
        annotation: Annotation {
            explanation: "Black controls e5 and prepares the central break.",
            alternative: Some("3...c5 strikes immediately at d4."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["d4", "g6", "c4", "Bg7", "Nc3", "d6", "e4"],
        annotation: Annotation {
            explanation: "White establishes a commanding pawn center with c4, d4, and e4.",
            alternative: Some("4.Nf3 is also possible."),
        },
    },
    LineAnnotation {
        family_id: "modern",
        moves: &["d4", "g6", "c4", "Bg7", "Nc3", "d6", "e4", "e5"],
        annotation: Annotation {
            explanation: "Black counter-strikes in the center with ...e5, directly contesting White's spatial control.",
            alternative: Some("4...Nc6 pressures d4 directly."),
        },
    },

    // -----------------------------------------------------------------------
    // Pirc Defense Lines
    // -----------------------------------------------------------------------
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6"],
        annotation: Annotation {
            explanation: "The Pirc Defense begins with 1...d6, controlling e5 and preparing ...Nf6 and ...g6.",
            alternative: Some("1...e5, 1...c5, or 1...g6 are standard choices."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4"],
        annotation: Annotation {
            explanation: "White occupies the center with pawns on e4 and d4.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6"],
        annotation: Annotation {
            explanation: "Black attacks White's e4 pawn, forcing White to defend it before continuing development.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3"],
        annotation: Annotation {
            explanation: "White develops the knight to protect the e4 pawn and control d5.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6"],
        annotation: Annotation {
            explanation: "Black prepares to fianchetto the bishop on g7, defining the characteristic Pirc setup.",
            alternative: Some("3...e5 challenges the center directly."),
        },
    },

    // Pirc: Classical Variation
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3"],
        annotation: Annotation {
            explanation: "The Classical Variation: White develops calmly, preparing kingside castling without overextending.",
            alternative: Some("4.f4 (Austrian), 4.Be3 (150 Attack), 4.Bg5 (Byrne)."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3", "Bg7"],
        annotation: Annotation {
            explanation: "Black completes the fianchetto, placing the bishop on the vital long diagonal.",
            alternative: Some("4...c6 prepares queenside expansion."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3", "Bg7", "Be2"],
        annotation: Annotation {
            explanation: "White develops the bishop solidly and prepares to castle.",
            alternative: Some("5.h3 prevents ...Bg4 pins."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3", "Bg7", "Be2", "O-O"],
        annotation: Annotation {
            explanation: "Black castles kingside into safety.",
            alternative: Some("5...c6 is a flexible waiting move."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3", "Bg7", "Be2", "O-O", "O-O"],
        annotation: Annotation {
            explanation: "White castles kingside, maintaining a harmonious positional setup.",
            alternative: Some("6.Bg5 or 6.h3 are active options."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3", "Bg7", "Be2", "O-O", "O-O", "c6"],
        annotation: Annotation {
            explanation: "Black prepares the ...b5 queenside expansion.",
            alternative: Some("6...Nc6 or 6...Bg4 are also common."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3", "Bg7", "Be2", "O-O", "O-O", "c6", "a4"],
        annotation: Annotation {
            explanation: "White clamps down on Black's intended ...b5 queenside push.",
            alternative: Some("7.h3 or 7.Re1 keep developing."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3", "Bg7", "Be2", "O-O", "O-O", "c6", "a4", "a5"],
        annotation: Annotation {
            explanation: "Black stops White from pushing further on the queenside by controlling b4.",
            alternative: Some("7...Nbd7 prepares ...e5."),
        },
    },

    // Pirc: Austrian Attack
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "f4"],
        annotation: Annotation {
            explanation: "The Austrian Attack: White seizes maximum space with pawns on f4, e4, and d4 to overpower Black.",
            alternative: Some("4.Nf3 is the calmer Classical system."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "f4", "Bg7"],
        annotation: Annotation {
            explanation: "Black completes the fianchetto and prepares to castle.",
            alternative: Some("4...c5 challenges d4 immediately."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "f4", "Bg7", "Nf3"],
        annotation: Annotation {
            explanation: "White develops the knight to reinforce the center and prepare e5.",
            alternative: Some("5.Bd3 is also common."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "f4", "Bg7", "Nf3", "O-O"],
        annotation: Annotation {
            explanation: "Black castles before counter-striking in the center.",
            alternative: Some("5...c5 strikes at d4 at once."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "f4", "Bg7", "Nf3", "O-O", "Bd3"],
        annotation: Annotation {
            explanation: "White places the bishop aggressively on d3, preparing e5 breakthroughs.",
            alternative: Some("6.Be3 or 6.Be2 are solid alternatives."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "f4", "Bg7", "Nf3", "O-O", "Bd3", "Na6"],
        annotation: Annotation {
            explanation: "Black develops the knight to a6 to support ...c5 while keeping the diagonal open for the g7 bishop.",
            alternative: Some("6...Nc6 pressures d4 directly."),
        },
    },

    // Pirc: 150 Attack
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Be3"],
        annotation: Annotation {
            explanation: "The 150 Attack: White prepares Qd2, Bh6, and kingside pawn attacks with f3/h4.",
            alternative: Some("4.Nf3 or 4.f4 are the classical options."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Be3", "c6"],
        annotation: Annotation {
            explanation: "Black prepares queenside expansion with ...b5 and keeps piece development flexible.",
            alternative: Some("4...Bg7 is the other common move; 5.Qd2 is then the normal continuation."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Be3", "c6", "Qd2"],
        annotation: Annotation {
            explanation: "White forms a battery on the c1-h6 diagonal, intending Bh6 to trade off Black's bishop once it reaches g7.",
            alternative: Some("5.f3 supports e4 first."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Be3", "c6", "Qd2", "b5"],
        annotation: Annotation {
            explanation: "Black launches rapid queenside counterplay, threatening to harass White's c3 knight with ...b4.",
            alternative: Some("5...Bg7 or 5...Nbd7 are quieter."),
        },
    },

    // Pirc: Byrne Variation
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Bg5"],
        annotation: Annotation {
            explanation: "The Byrne Variation: White develops the bishop actively, attacking Black's f6 knight and preparing Qd2 and queenside castling.",
            alternative: Some("4.Nf3 or 4.Be3."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Bg5", "Bg7"],
        annotation: Annotation {
            explanation: "Black develops naturally and prepares to castle.",
            alternative: Some("4...c6 or 4...h6."),
        },
    },
    LineAnnotation {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Bg5", "Bg7", "Qd2"],
        annotation: Annotation {
            explanation: "White sets up the battery targeting h6 and prepares queenside castling.",
            alternative: None,
        },
    },

    // -----------------------------------------------------------------------
    // Italian Game Lines
    // -----------------------------------------------------------------------
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5"],
        annotation: Annotation {
            explanation: "Black matches White in the center, staking a claim to d4 and f4.",
            alternative: Some("1...c5 enters the Sicilian; 1...e6 enters the French; 1...c6 enters the Caro-Kann."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3"],
        annotation: Annotation {
            explanation: "White develops the knight with tempo by attacking Black's undefended e5 pawn.",
            alternative: Some("2.f4 (King's Gambit) or 2.Nc3 (Vienna Game)."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6"],
        annotation: Annotation {
            explanation: "Black defends the e5 pawn and controls key central squares.",
            alternative: Some("2...Nf6 is Petroff's Defense, counter-attacking White's e4 pawn."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4"],
        annotation: Annotation {
            explanation: "The Italian Game: White develops the bishop to target the fragile f7 square, Black's weakest point.",
            alternative: Some("3.Bb5 is the Ruy Lopez, attacking the defender of e5; 3.d4 is the Scotch Game."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5"],
        annotation: Annotation {
            explanation: "The Giuoco Piano: Black matches White's bishop development, controlling d4 and eyeing f2.",
            alternative: Some("3...Nf6 is the sharp Two Knights Defense."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5", "c3"],
        annotation: Annotation {
            explanation: "White prepares the d4 central pawn break to build an imposing pawn center.",
            alternative: Some("4.d3 enters the Giuoco Pianissimo; 4.b4 is the Evans Gambit."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5", "c3", "Nf6"],
        annotation: Annotation {
            explanation: "Black develops the knight to attack White's e4 pawn and prepare castling.",
            alternative: Some("4...Qe7 defends e5 firmly."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5", "c3", "Nf6", "d3"],
        annotation: Annotation {
            explanation: "The Giuoco Pianissimo (Quiet Italian): White solidly defends e4, choosing long maneuvering over rapid tactical clash.",
            alternative: Some("5.d4 is the sharp classical main line."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5", "c3", "Nf6", "d3", "d6"],
        annotation: Annotation {
            explanation: "Black cements e5 and opens the path for the c8 bishop.",
            alternative: Some("5...a6 creates an escape square for the bishop on a7."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5", "c3", "Nf6", "d3", "d6", "O-O"],
        annotation: Annotation {
            explanation: "White castles kingside, securing the king before beginning knight maneuvers.",
            alternative: Some("6.Bb3 or 6.Nbd2."),
        },
    },

    // Italian: Two Knights Defense
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Nf6"],
        annotation: Annotation {
            explanation: "The Two Knights Defense: Black immediately counter-attacks White's e4 pawn rather than playing passively.",
            alternative: Some("3...Bc5 is the Giuoco Piano."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Nf6", "Ng5"],
        annotation: Annotation {
            explanation: "The Knight Attack: White targets the weak f7 square with both knight and bishop, probing Black's defenses.",
            alternative: Some("4.d3 enters quiet positional waters."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Nf6", "Ng5", "d5"],
        annotation: Annotation {
            explanation: "Black blocks the bishop's diagonal to f7 with the central pawn sacrifice.",
            alternative: Some("4...Bc5 enters the Traxler Counter-Attack."),
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Nf6", "Ng5", "d5", "exd5"],
        annotation: Annotation {
            explanation: "White captures the pawn, maintaining pressure on f7.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "italian",
        moves: &["e4", "e5", "Nf3", "Nc6", "Bc4", "Nf6", "Ng5", "d5", "exd5", "Na5"],
        annotation: Annotation {
            explanation: "The Polerio / Main Line: Black attacks White's c4 bishop, avoiding the deadly 5...Nxd5?! 6.Nxf7! Fried Liver Attack.",
            alternative: Some("5...Nd4 (Fritz Variation) or 5...b5 (Ulvestad Variation)."),
        },
    },

    // -----------------------------------------------------------------------
    // Caro-Kann Defense Lines
    // -----------------------------------------------------------------------
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6"],
        annotation: Annotation {
            explanation: "The Caro-Kann Defense: Black prepares to challenge White's e4 pawn with ...d5 on move 2, keeping the c8 bishop's diagonal free.",
            alternative: Some("1...e5, 1...c5, or 1...e6 are the main alternatives."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4"],
        annotation: Annotation {
            explanation: "White claims full central control with d4 and e4.",
            alternative: Some("2.Nc3 or 2.Nf3 (Two Knights Caro-Kann)."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5"],
        annotation: Annotation {
            explanation: "Black strikes in the center, attacking White's e4 pawn.",
            alternative: Some("2...g6 or 2...d6 transpose into other systems."),
        },
    },

    // Caro-Kann: Classical Variation
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "Nc3"],
        annotation: Annotation {
            explanation: "The Classical / Main Line: White develops the knight to defend e4 and maintain central tension.",
            alternative: Some("3.e5 (Advance), 3.exd5 (Exchange/Panov), 3.f3 (Fantasy)."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "Nc3", "dxe4"],
        annotation: Annotation {
            explanation: "Black captures on e4 to open the diagonal for the light-squared bishop.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "Nc3", "dxe4", "Nxe4"],
        annotation: Annotation {
            explanation: "White recaptures with the knight, establishing an active central piece.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "Nc3", "dxe4", "Nxe4", "Bf5"],
        annotation: Annotation {
            explanation: "The Capablanca Variation: Black develops the light-squared bishop outside the pawn chain before playing ...e6.",
            alternative: Some("4...Nd7 or 4...Nf6 are other ways to develop the knight."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "Nc3", "dxe4", "Nxe4", "Bf5", "Ng3"],
        annotation: Annotation {
            explanation: "White kicks the bishop and frees the e4 square for future piece coordination.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "Nc3", "dxe4", "Nxe4", "Bf5", "Ng3", "Bg6"],
        annotation: Annotation {
            explanation: "Black retreats the bishop safely to g6, maintaining pressure along the h7-b1 diagonal.",
            alternative: None,
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "Nc3", "dxe4", "Nxe4", "Bf5", "Ng3", "Bg6", "h4"],
        annotation: Annotation {
            explanation: "White pushes h4, threatening h5 to trap Black's bishop and gaining kingside space.",
            alternative: Some("6.Nf3 or 6.Bc4."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "Nc3", "dxe4", "Nxe4", "Bf5", "Ng3", "Bg6", "h4", "h6"],
        annotation: Annotation {
            explanation: "Black creates an essential escape square for the bishop on h7.",
            alternative: Some("6...h5 stops White's pawn but weakens the g5 square."),
        },
    },

    // Caro-Kann: Advance Variation
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "e5"],
        annotation: Annotation {
            explanation: "The Advance Variation: White closes the center and claims a space advantage in Black's territory.",
            alternative: Some("3.Nc3 is the Classical; 3.exd5 is the Exchange."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "e5", "Bf5"],
        annotation: Annotation {
            explanation: "Black brings the light-squared bishop outside the pawn chain before locking it with ...e6.",
            alternative: Some("3...c5 challenges White's center immediately."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "e5", "Bf5", "Nf3"],
        annotation: Annotation {
            explanation: "The Short System: White develops smoothly and prepares Be2 and O-O.",
            alternative: Some("4.Nc3 or 4.h4 are sharper."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "e5", "Bf5", "Nf3", "e6"],
        annotation: Annotation {
            explanation: "Black solidifies the center and prepares ...c5 to challenge White's d4 pawn.",
            alternative: Some("4...Nd7 is another way to develop."),
        },
    },

    // Caro-Kann: Exchange / Panov-Botvinnik Attack
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "exd5"],
        annotation: Annotation {
            explanation: "The Exchange Variation: White releases central tension and opens the e-file.",
            alternative: Some("3.Nc3 (Classical) or 3.e5 (Advance)."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "exd5", "cxd5"],
        annotation: Annotation {
            explanation: "Black recaptures with the c-pawn, creating a half-open c-file for future heavy piece pressure.",
            alternative: Some("3...Qxd5 is playable but gives White tempo with Nc3."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "exd5", "cxd5", "c4"],
        annotation: Annotation {
            explanation: "The Panov-Botvinnik Attack: White strikes at d5 with c4, aiming for rapid piece development and attack and accepting that the d-pawn may become isolated after cxd5.",
            alternative: Some("4.Bd3 is the quiet classical Exchange variation."),
        },
    },
    LineAnnotation {
        family_id: "caro-kann",
        moves: &["e4", "c6", "d4", "d5", "exd5", "cxd5", "c4", "Nf6"],
        annotation: Annotation {
            explanation: "Black develops the knight to defend d5 and control e4.",
            alternative: Some("4...e6 supports d5 solidly."),
        },
    },
];

// ---------------------------------------------------------------------------
// Specific Line After-Book Guidance Table
// ---------------------------------------------------------------------------

static SPECIFIC_AFTER_BOOK: &[LineAfterBook] = &[
    // QGD Exchange Variation (Carlsbad structure)
    LineAfterBook {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5", "Bg5", "c6", "e3", "Be7", "Bd3", "O-O"],
        after_book: AfterBook {
            position_character: "Asymmetrical Carlsbad pawn structure. White has a half-open c-file (Black's c6 pawn still stands on it) and can expand with a minority attack on the queenside.",
            plan_summary: "Carry out the minority attack with b4-b5 to create a backward pawn on c6, or prepare central expansion with e4.",
            advice: &[
                AdviceItem {
                    kind: AdviceKind::Break,
                    text: "Play a3, Rab1, and b4-b5 (the minority attack) to exchange on c6 and leave Black with a weak, backward c6 pawn on the half-open c-file.",
                },
                AdviceItem {
                    kind: AdviceKind::Watch,
                    text: "Prevent Black from anchoring a knight permanently on the e4 outpost; challenge it with f3 or piece trades.",
                },
                AdviceItem {
                    kind: AdviceKind::Trade,
                    text: "Trade Black's active light-squared bishop or knight if they attempt to establish counterplay on the kingside.",
                },
                AdviceItem {
                    kind: AdviceKind::Endgame,
                    text: "In the endgame, the c6 pawn can remain a long-term target that Black's pieces have to keep defending.",
                },
            ],
        },
    },
    // Slav Defense Main Line
    LineAfterBook {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "c6", "Nf3", "Nf6", "Nc3", "dxc4", "a4", "Bf5", "e3"],
        after_book: AfterBook {
            position_character: "Open/semi-open center where White has space and pawn structure control, while Black's bishop is active outside the pawn chain.",
            plan_summary: "Recapture Bxc4, castle, and prepare e4 to claim the center.",
            advice: &[
                AdviceItem {
                    kind: AdviceKind::Break,
                    text: "Prepare the e3-e4 central pawn push to claim the full center once Black plays ...e6.",
                },
                AdviceItem {
                    kind: AdviceKind::Watch,
                    text: "Watch for Black's ...Bb4 pin on the c3 knight and timely ...c5 counter-strikes.",
                },
                AdviceItem {
                    kind: AdviceKind::Watch,
                    text: "Do not forget to regain the pawn with Bxc4, and keep control of the key e4 square against Black's f5 bishop.",
                },
                AdviceItem {
                    kind: AdviceKind::Endgame,
                    text: "White's central control provides steady play in the transition to the endgame.",
                },
            ],
        },
    },
    // Tarrasch Defense (IQP structure)
    LineAfterBook {
        family_id: "queens-gambit",
        moves: &["d4", "d5", "c4", "e6", "Nc3", "c5", "cxd5", "exd5", "Nf3", "Nc6", "g3"],
        after_book: AfterBook {
            position_character: "Black has pawns on c5 and d5 against White's d4 pawn. If Black exchanges on d4 and White recaptures with a piece, Black is left with an isolated queen's pawn (IQP) on d5, in return for active pieces.",
            plan_summary: "If Black exchanges on d4, recapture with a piece, blockade d4, trade minor pieces, and target the isolated d5 pawn.",
            advice: &[
                AdviceItem {
                    kind: AdviceKind::Trade,
                    text: "Once an isolated d5 pawn arises, trade off minor pieces to reduce Black's piece activity; the fewer pieces on the board, the weaker the d5 pawn becomes.",
                },
                AdviceItem {
                    kind: AdviceKind::KeepClosed,
                    text: "If Black exchanges on d4, place a knight on d4 in front of the isolated pawn. It blocks the pawn's advance and is a strong central post.",
                },
                AdviceItem {
                    kind: AdviceKind::Watch,
                    text: "Black's compensation for an isolated pawn is active pieces and the chance to push ...d4 at the right moment. If you have not yet blockaded d4, do not let Black play that push for free.",
                },
                AdviceItem {
                    kind: AdviceKind::Endgame,
                    text: "An isolated pawn is usually a small long-term weakness, especially once pieces are traded and White can blockade and pressure it.",
                },
            ],
        },
    },
    // KID Classical / Mar del Plata
    LineAfterBook {
        family_id: "kings-indian",
        moves: &["d4", "Nf6", "c4", "g6", "Nc3", "Bg7", "e4", "d6", "Nf3", "O-O", "Be2", "e5", "O-O", "Nc6", "d5", "Ne7", "Ne1", "Nd7"],
        after_book: AfterBook {
            position_character: "Completely locked center with pawns on c4/d5/e4 vs c7/d6/e5. A classic race: White attacks on the queenside, Black on the kingside.",
            plan_summary: "Launch the kingside pawn storm with ...f5-f4 and ...g5-g4 to attack White's king.",
            advice: &[
                AdviceItem {
                    kind: AdviceKind::Break,
                    text: "Now that the knights are rerouted, push ...f5. When White supports e4 with f3, push ...f4 and follow with ...g5-g4.",
                },
                AdviceItem {
                    kind: AdviceKind::KeepClosed,
                    text: "Maintain the closed center with pawns on e5 and d6. In similar lines where the knights are not yet rerouted, avoid premature pawn trades on f5.",
                },
                AdviceItem {
                    kind: AdviceKind::Watch,
                    text: "After ...f5, once the knights have left the 7th rank and e7, use ...Rf7 and ...Bf8 to defend c7 and d6.",
                },
                AdviceItem {
                    kind: AdviceKind::Trade,
                    text: "Keep your queen and heavy pieces for the attack; avoid queen trades that kill your kingside initiative.",
                },
            ],
        },
    },
    // Modern vs e4 Austrian Attack
    LineAfterBook {
        family_id: "modern",
        moves: &["e4", "g6", "d4", "Bg7", "Nc3", "d6", "f4", "Nf6", "Nf3", "O-O", "Bd3", "Na6"],
        after_book: AfterBook {
            position_character: "Sharp semi-open position where White controls huge central territory and Black prepares counter-strikes on the wings.",
            plan_summary: "Undermine White's center with ...c5, which the a6 knight supports, and keep an eye on White's e4-e5 push.",
            advice: &[
                AdviceItem {
                    kind: AdviceKind::Break,
                    text: "Strike with ...c5 to challenge White's d4 pawn and create queenside counterplay.",
                },
                AdviceItem {
                    kind: AdviceKind::Watch,
                    text: "Watch for e4-e5 pushes from White, which aim to tear open the center before Black is fully coordinated.",
                },
                AdviceItem {
                    kind: AdviceKind::Break,
                    text: "Exchange White's central pawns to expose the overextension in White's pawn structure.",
                },
                AdviceItem {
                    kind: AdviceKind::Watch,
                    text: "If White's attack stalls, White's advanced pawns on e4 and f4 need protecting, which can tie down White's pieces.",
                },
            ],
        },
    },
    // Pirc Classical
    LineAfterBook {
        family_id: "pirc",
        moves: &["e4", "d6", "d4", "Nf6", "Nc3", "g6", "Nf3", "Bg7", "Be2", "O-O", "O-O", "c6", "a4", "a5"],
        after_book: AfterBook {
            position_character: "Quiet semi-open position with White holding more space in the center and Black possessing a rock-solid, harmonious defense.",
            plan_summary: "Prepare the ...e5 central break to challenge White's space advantage in the center.",
            advice: &[
                AdviceItem {
                    kind: AdviceKind::Break,
                    text: "Prepare the ...e5 pawn strike to contest central squares and open diagonals for the pieces.",
                },
                AdviceItem {
                    kind: AdviceKind::Watch,
                    text: "Keep an eye on White's e4-e5 push, which attacks your f6 knight. The ...e5 break is one way to stop it.",
                },
                AdviceItem {
                    kind: AdviceKind::Trade,
                    text: "Exchange minor pieces when White enters your territory to relieve spatial congestion.",
                },
                AdviceItem {
                    kind: AdviceKind::Endgame,
                    text: "In the endgame, play actively with the rooks along open files.",
                },
            ],
        },
    },
];

// ---------------------------------------------------------------------------
// Public API Functions
// ---------------------------------------------------------------------------

/// Returns the overarching pedagogical theory for the specified opening family ID.
///
/// Supported family IDs:
/// - `"queens-gambit"`
/// - `"kings-indian"`
/// - `"modern"`
/// - `"pirc"`
/// - `"italian"`
/// - `"caro-kann"`
pub fn family_theory(id: &str) -> Option<&'static FamilyTheory> {
    match id {
        "queens-gambit" => Some(&QUEENS_GAMBIT_THEORY),
        "kings-indian" => Some(&KINGS_INDIAN_THEORY),
        "modern" => Some(&MODERN_THEORY),
        "pirc" => Some(&PIRC_THEORY),
        "italian" => Some(&ITALIAN_THEORY),
        "caro-kann" => Some(&CARO_KANN_THEORY),
        _ => None,
    }
}

/// Repertoire (Learn mode) that owns the explanations for a theory family, if any.
/// `repertoire.rs` is the single source of truth for the positions it covers: free play's
/// "Why this move" shows the repertoire `because` (the learner's moves) and `what_trying`
/// (the opponent's moves) text, not a second wording.
fn repertoire_color_for(family_id: &str) -> Option<Color> {
    match family_id {
        "queens-gambit" => Some(Color::White),
        "modern" => Some(Color::Black),
        _ => None,
    }
}

/// Repertoire text of every node, keyed by (position before the move, SAN), so a transposition
/// finds the same text as the repertoire's own move order.
fn collect_repertoire_texts(
    node: &RepertoireNode,
    learner: Color,
    pos: &shakmaty::Chess,
    out: &mut HashMap<(String, &'static str), &'static str>,
) {
    use shakmaty::san::San;
    use shakmaty::Position;
    out.insert(
        (crate::repertoire_extra::pos_key(pos), node.san),
        if node.color == learner { node.because } else { node.what_trying },
    );
    let Some(m) = San::from_ascii(node.san.as_bytes()).ok().and_then(|s| s.to_move(pos).ok()) else { return };
    let mut next = pos.clone();
    next.play_unchecked(m);
    for child in &node.children {
        collect_repertoire_texts(child, learner, &next, out);
    }
}

/// `ANNOTATIONS` with the explanation of every position the repertoire also covers (in any move
/// order) replaced by the repertoire's text. Alternatives stay with theory.
fn merged_annotations() -> &'static [LineAnnotation] {
    use shakmaty::san::San;
    use shakmaty::Position;
    static MERGED: OnceLock<Vec<LineAnnotation>> = OnceLock::new();
    MERGED.get_or_init(|| {
        let mut texts: HashMap<&'static str, HashMap<(String, &'static str), &'static str>> = HashMap::new();
        for id in ["queens-gambit", "modern"] {
            let color = repertoire_color_for(id).expect("mapped family");
            let mut map = HashMap::new();
            for root in &repertoire_for_color(color).roots {
                collect_repertoire_texts(root, color, &shakmaty::Chess::default(), &mut map);
            }
            texts.insert(id, map);
        }
        ANNOTATIONS
            .iter()
            .map(|item| {
                let mut explanation = item.annotation.explanation;
                if let (Some(map), Some((last, before))) = (texts.get(item.family_id), item.moves.split_last()) {
                    let mut pos = shakmaty::Chess::default();
                    let mut ok = true;
                    for s in before {
                        match San::from_ascii(s.as_bytes()).ok().and_then(|x| x.to_move(&pos).ok()) {
                            Some(m) => pos.play_unchecked(m),
                            None => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        if let Some(t) = map.get(&(crate::repertoire_extra::pos_key(&pos), *last)) {
                            explanation = t;
                        }
                    }
                }
                LineAnnotation {
                    family_id: item.family_id,
                    moves: item.moves,
                    annotation: Annotation { explanation, alternative: item.annotation.alternative },
                }
            })
            .collect()
    })
}

/// The move the Learn repertoire plays for the learner at the position after `before` (SAN moves
/// from the start), found by position so a transposition counts. `None` when `id` is not a Learn
/// family, the line has left the Learn tree, or the learner is not on move.
pub fn learn_move_at(id: &str, before: &[&str]) -> Option<&'static str> {
    use shakmaty::san::San;
    use shakmaty::{Chess, Position};
    static MAPS: OnceLock<HashMap<&'static str, HashMap<String, &'static str>>> = OnceLock::new();
    fn collect(node: &RepertoireNode, learner: Color, pos: &Chess, out: &mut HashMap<String, &'static str>) {
        if node.color == learner {
            out.entry(crate::repertoire_extra::pos_key(pos)).or_insert(node.san);
        }
        let Some(m) = San::from_ascii(node.san.as_bytes()).ok().and_then(|s| s.to_move(pos).ok()) else { return };
        let mut next = pos.clone();
        next.play_unchecked(m);
        for c in &node.children {
            collect(c, learner, &next, out);
        }
    }
    let maps = MAPS.get_or_init(|| {
        let mut all = HashMap::new();
        for id in ["queens-gambit", "modern"] {
            let color = repertoire_color_for(id).expect("mapped family");
            let mut map = HashMap::new();
            for root in &repertoire_for_color(color).roots {
                collect(root, color, &Chess::default(), &mut map);
            }
            all.insert(id, map);
        }
        all
    });
    let map = maps.get(id)?;
    let mut pos = Chess::default();
    for s in before {
        let m = San::from_ascii(s.as_bytes()).ok()?.to_move(&pos).ok()?;
        pos.play_unchecked(m);
    }
    map.get(&crate::repertoire_extra::pos_key(&pos)).copied()
}

/// Returns move-by-move annotation for the exact sequence of SAN moves within the given family.
/// For positions the Learn repertoire also covers (Queen's Gambit, Modern Defense) the
/// explanation is the repertoire's own text.
pub fn annotate(id: &str, san_line: &[&str]) -> Option<&'static Annotation> {
    merged_annotations()
        .iter()
        .find(|item| item.family_id == id && item.moves == san_line)
        .map(|item| &item.annotation)
}

/// Returns the annotation for the longest annotated prefix of the given move sequence,
/// along with the ply count (number of moves) that matched.
///
/// If no prefix is annotated, returns `None`.
pub fn annotate_nearest(id: &str, san_line: &[&str]) -> Option<(&'static Annotation, usize)> {
    for len in (1..=san_line.len()).rev() {
        let prefix = &san_line[..len];
        if let Some(ann) = annotate(id, prefix) {
            return Some((ann, len));
        }
    }
    None
}

/// Returns post-book strategic advice for a given line within an opening family.
///
/// If a specific piece of advice exists for the exact line (or longest prefix), it is returned;
/// otherwise, the family's general fallback advice is provided. Returns `None` if the family ID is unknown.
pub fn after_book(id: &str, san_line: &[&str]) -> Option<&'static AfterBook> {
    if family_theory(id).is_none() {
        return None;
    }

    // Check specific line matches from longest prefix down to 1
    for len in (1..=san_line.len()).rev() {
        let prefix = &san_line[..len];
        if let Some(entry) = SPECIFIC_AFTER_BOOK
            .iter()
            .find(|item| item.family_id == id && item.moves == prefix)
        {
            return Some(&entry.after_book);
        }
    }

    // Fall back to family general after-book guidance
    match id {
        "queens-gambit" => Some(&QUEENS_GAMBIT_AFTER_BOOK_DEFAULT),
        "kings-indian" => Some(&KINGS_INDIAN_AFTER_BOOK_DEFAULT),
        "modern" => Some(&MODERN_AFTER_BOOK_DEFAULT),
        "pirc" => Some(&PIRC_AFTER_BOOK_DEFAULT),
        "italian" => Some(&ITALIAN_AFTER_BOOK_DEFAULT),
        "caro-kann" => Some(&CARO_KANN_AFTER_BOOK_DEFAULT),
        _ => None,
    }
}

/// Fallback strategic guidance based on the current phase of the game.
pub fn generic_tip(phase: &str) -> &'static str {
    match phase.to_ascii_lowercase().as_str() {
        "opening" => "Control the center with pawns and pieces, develop your minor pieces before moving pieces twice, and castle early to safeguard your king.",
        "middlegame" => "Formulate a concrete plan: identify weak squares or pawns in your opponent's camp, coordinate your pieces, and create pawn breaks on key central or flank files.",
        "endgame" => "Activate your king into the center, push passed pawns, and cut off the opposing king with active rook play.",
        _ => "Maintain piece coordination, calculate forcing checks and captures first, and keep your king secure at all times.",
    }
}

// ---------------------------------------------------------------------------
// Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use shakmaty::san::San;
    use shakmaty::{Chess, Position};

    const PRIORITY_FAMILIES: &[&str] = &["queens-gambit", "kings-indian", "modern", "pirc"];
    const ALL_FAMILIES: &[&str] = &[
        "queens-gambit",
        "kings-indian",
        "modern",
        "pirc",
        "italian",
        "caro-kann",
    ];

    #[test]
    fn test_repertoire_is_the_single_source_for_annotated_positions() {
        use crate::repertoire::repertoire_for_color;
        fn walk(node: &RepertoireNode, learner: Color, id: &str, path: &mut Vec<&'static str>, hits: &mut usize) {
            path.push(node.san);
            if let Some(a) = annotate(id, path) {
                let want = if node.color == learner { node.because } else { node.what_trying };
                assert_eq!(a.explanation, want, "{id} {}: theory and repertoire text differ", path.join(" "));
                *hits += 1;
            }
            for c in &node.children {
                walk(c, learner, id, path, hits);
            }
            path.pop();
        }
        for (color, id) in [(Color::White, "queens-gambit"), (Color::Black, "modern")] {
            let mut hits = 0;
            for root in &repertoire_for_color(color).roots {
                walk(root, color, id, &mut Vec::new(), &mut hits);
            }
            assert!(hits >= 15, "{id}: only {hits} shared positions, the overlap check lost its teeth");
        }
    }

    #[test]
    fn test_annotations_agree_with_learn_across_move_orders() {
        // Same position and move reached by another move order: the text must still be Learn's.
        use crate::repertoire::repertoire_for_color;
        use shakmaty::san::San;
        use shakmaty::{Chess, Position};
        fn collect(node: &RepertoireNode, learner: Color, pos: &Chess, out: &mut HashMap<(String, &'static str), &'static str>) {
            let text = if node.color == learner { node.because } else { node.what_trying };
            out.insert((crate::repertoire_extra::pos_key(pos), node.san), text);
            let m = San::from_ascii(node.san.as_bytes()).unwrap().to_move(pos).unwrap();
            let mut next = pos.clone();
            next.play_unchecked(m);
            for c in &node.children {
                collect(c, learner, &next, out);
            }
        }
        let mut checked = 0;
        for (color, id) in [(Color::White, "queens-gambit"), (Color::Black, "modern")] {
            let mut learn = HashMap::new();
            for root in &repertoire_for_color(color).roots {
                collect(root, color, &Chess::default(), &mut learn);
            }
            for item in ANNOTATIONS.iter().filter(|a| a.family_id == id) {
                let (last, before) = item.moves.split_last().unwrap();
                let mut pos = Chess::default();
                for s in before {
                    let m = San::from_ascii(s.as_bytes()).unwrap().to_move(&pos).unwrap();
                    pos.play_unchecked(m);
                }
                if let Some(text) = learn.get(&(crate::repertoire_extra::pos_key(&pos), *last)) {
                    checked += 1;
                    assert_eq!(annotate(id, item.moves).unwrap().explanation, *text, "{id} {}", item.moves.join(" "));
                }
            }
        }
        assert!(checked >= 30, "only {checked} annotations overlap Learn");
    }

    #[test]
    fn test_every_why_explanation_is_a_real_explanation() {
        // The e2e "Why this move" check requires more than 20 characters of text.
        let short: Vec<String> = merged_annotations()
            .iter()
            .filter(|item| item.annotation.explanation.trim().chars().count() <= 30)
            .map(|item| format!("{} {}: {:?}", item.family_id, item.moves.join(" "), item.annotation.explanation))
            .collect();
        assert!(short.is_empty(), "explanations too short:\n{}", short.join("\n"));
    }

    #[test]
    fn test_all_families_have_theory_and_after_book_fallback() {
        for &id in ALL_FAMILIES {
            let theory = family_theory(id).expect("family_theory must return Some for known family");
            assert_eq!(theory.id, id);
            assert!(!theory.title.is_empty());
            assert!(!theory.big_idea.is_empty());
            assert!(!theory.pawn_structure.is_empty());
            assert!(theory.plans_for_player.len() >= 3);
            assert!(theory.plans_for_opponent.len() >= 3);
            assert!(!theory.typical_piece_placement.is_empty());
            assert!(theory.common_mistakes.len() >= 3);
            assert!(theory.key_traps_or_tactics.len() >= 2);
            assert!(!theory.when_to_choose_it.is_empty());

            // Length sanity
            assert!(theory.big_idea.len() <= 400);
            assert!(theory.pawn_structure.len() <= 400);
            assert!(theory.typical_piece_placement.len() <= 400);
            assert!(theory.when_to_choose_it.len() <= 400);

            for plan in theory.plans_for_player {
                assert!(!plan.is_empty() && plan.len() <= 400);
            }
            for plan in theory.plans_for_opponent {
                assert!(!plan.is_empty() && plan.len() <= 400);
            }
            for mistake in theory.common_mistakes {
                assert!(!mistake.is_empty() && mistake.len() <= 400);
            }
            for trap in theory.key_traps_or_tactics {
                assert!(!trap.is_empty() && trap.len() <= 400);
            }

            // Fallback after-book exists
            let ab = after_book(id, &[]).expect("every family must have after_book fallback");
            assert!(!ab.position_character.is_empty() && ab.position_character.len() <= 400);
            assert!(!ab.plan_summary.is_empty() && ab.plan_summary.len() <= 400);
            assert!(!ab.advice.is_empty());
            for adv in ab.advice {
                assert!(!adv.text.is_empty() && adv.text.len() <= 400);
            }
        }
    }

    #[test]
    fn test_all_annotations_are_legal_chess_moves() {
        for ann in ANNOTATIONS {
            let mut pos = Chess::default();
            for &san_str in ann.moves {
                let san = San::from_ascii(san_str.as_bytes())
                    .unwrap_or_else(|e| panic!("Invalid SAN '{}' in family {}: {:?}", san_str, ann.family_id, e));
                let m = san
                    .to_move(&pos)
                    .unwrap_or_else(|e| panic!("Illegal move '{}' in family {}: {:?}", san_str, ann.family_id, e));
                pos.play_unchecked(m);
            }

            // Text length sanity <= 400
            assert!(!ann.annotation.explanation.is_empty());
            assert!(
                ann.annotation.explanation.len() <= 400,
                "Annotation too long ({} chars): {}",
                ann.annotation.explanation.len(),
                ann.annotation.explanation
            );
            if let Some(alt) = ann.annotation.alternative {
                assert!(!alt.is_empty());
                assert!(
                    alt.len() <= 400,
                    "Alternative too long ({} chars): {}",
                    alt.len(),
                    alt
                );
            }
        }
    }

    #[test]
    fn test_all_specific_after_book_lines_are_legal_chess_moves() {
        for entry in SPECIFIC_AFTER_BOOK {
            let mut pos = Chess::default();
            for &san_str in entry.moves {
                let san = San::from_ascii(san_str.as_bytes()).unwrap_or_else(|e| {
                    panic!("Invalid SAN '{}' in specific after-book: {:?}", san_str, e)
                });
                let m = san.to_move(&pos).unwrap_or_else(|e| {
                    panic!("Illegal move '{}' in specific after-book: {:?}", san_str, e)
                });
                pos.play_unchecked(m);
            }

            let ab = &entry.after_book;
            assert!(!ab.position_character.is_empty() && ab.position_character.len() <= 400);
            assert!(!ab.plan_summary.is_empty() && ab.plan_summary.len() <= 400);
            assert!(!ab.advice.is_empty());
            for adv in ab.advice {
                assert!(!adv.text.is_empty() && adv.text.len() <= 400);
            }
        }
    }

    #[test]
    fn test_no_duplicate_annotations() {
        for i in 0..ANNOTATIONS.len() {
            for j in (i + 1)..ANNOTATIONS.len() {
                let a = &ANNOTATIONS[i];
                let b = &ANNOTATIONS[j];
                if a.family_id == b.family_id && a.moves == b.moves {
                    panic!(
                        "Duplicate annotation for family '{}' and moves '{:?}'",
                        a.family_id, a.moves
                    );
                }
            }
        }
    }

    #[test]
    fn test_annotation_family_first_moves_match() {
        for ann in ANNOTATIONS {
            match ann.family_id {
                "queens-gambit" => {
                    assert_eq!(ann.moves[0], "d4", "QG must start with d4");
                    if ann.moves.len() >= 2 {
                        assert_eq!(ann.moves[1], "d5", "QG sequence must follow with d5");
                    }
                    if ann.moves.len() >= 3 {
                        assert_eq!(ann.moves[2], "c4", "QG sequence must follow with c4");
                    }
                }
                "kings-indian" => {
                    assert_eq!(ann.moves[0], "d4", "KID starts with d4");
                    if ann.moves.len() >= 2 {
                        assert_eq!(ann.moves[1], "Nf6", "KID follows with Nf6");
                    }
                    if ann.moves.len() >= 4 {
                        assert_eq!(ann.moves[3], "g6", "KID has g6 on move 2 for Black");
                    }
                }
                "modern" => {
                    if ann.moves[0] == "e4" {
                        assert_eq!(ann.moves[1], "g6", "Modern vs e4 starts with 1...g6");
                    } else if ann.moves[0] == "d4" {
                        assert_eq!(ann.moves[1], "g6", "Modern vs d4 starts with 1...g6");
                    }
                }
                "pirc" => {
                    assert_eq!(ann.moves[0], "e4", "Pirc starts with 1.e4");
                    assert_eq!(ann.moves[1], "d6", "Pirc starts with 1...d6");
                    if ann.moves.len() >= 4 {
                        assert_eq!(ann.moves[3], "Nf6", "Pirc has 2...Nf6");
                    }
                }
                "italian" => {
                    assert_eq!(ann.moves[0], "e4", "Italian starts with 1.e4");
                    assert_eq!(ann.moves[1], "e5", "Italian starts with 1...e5");
                    if ann.moves.len() >= 3 {
                        assert_eq!(ann.moves[2], "Nf3", "Italian has 2.Nf3");
                    }
                    if ann.moves.len() >= 4 {
                        assert_eq!(ann.moves[3], "Nc6", "Italian has 2...Nc6");
                    }
                    if ann.moves.len() >= 5 {
                        assert_eq!(ann.moves[4], "Bc4", "Italian has 3.Bc4");
                    }
                }
                "caro-kann" => {
                    assert_eq!(ann.moves[0], "e4", "Caro-Kann starts with 1.e4");
                    assert_eq!(ann.moves[1], "c6", "Caro-Kann starts with 1...c6");
                    if ann.moves.len() >= 3 {
                        assert_eq!(ann.moves[2], "d4", "Caro-Kann has 2.d4");
                    }
                    if ann.moves.len() >= 4 {
                        assert_eq!(ann.moves[3], "d5", "Caro-Kann has 2...d5");
                    }
                }
                _ => panic!("Unknown family id: {}", ann.family_id),
            }
        }
    }

    /// Measures real annotation depth per priority family:
    /// - longest annotated line (in plies), and
    /// - unique annotated plies (distinct annotated move sequences, each annotating its
    ///   last ply, so overlapping prefixes are not summed).
    ///
    /// The thresholds equal the values that exist today (human decision in fix round 4:
    /// Modern stays at 12 plies and Pirc at 14; the original 16-ply goal is not required).
    /// They are exact floors so any regression (a deleted or shortened line) fails the test.
    #[test]
    fn test_priority_family_annotation_depth_does_not_regress() {
        // (family id, minimum longest line in plies, minimum unique annotated plies)
        const EXPECTED: &[(&str, usize, usize)] = &[
            ("queens-gambit", 16, 46),
            ("kings-indian", 18, 33),
            ("modern", 12, 24),
            ("pirc", 14, 26),
        ];
        assert_eq!(EXPECTED.len(), PRIORITY_FAMILIES.len());
        for &(id, min_longest, min_unique) in EXPECTED {
            assert!(PRIORITY_FAMILIES.contains(&id));
            let longest = ANNOTATIONS
                .iter()
                .filter(|item| item.family_id == id)
                .map(|item| item.moves.len())
                .max()
                .unwrap_or(0);
            let unique: std::collections::HashSet<&[&str]> = ANNOTATIONS
                .iter()
                .filter(|item| item.family_id == id)
                .map(|item| item.moves)
                .collect();
            assert!(
                longest >= min_longest,
                "Priority family {} longest annotated line is {} plies, expected at least {}",
                id,
                longest,
                min_longest
            );
            assert!(
                unique.len() >= min_unique,
                "Priority family {} has {} unique annotated plies, expected at least {}",
                id,
                unique.len(),
                min_unique
            );
        }
    }

    #[test]
    fn test_annotate_exact_and_nearest_prefix() {
        let exact = annotate("queens-gambit", &["d4", "d5", "c4"]);
        assert!(exact.is_some());
        assert!(exact.unwrap().explanation.contains("Queen's Gambit"));

        // annotate_nearest on exact match
        let nearest_exact = annotate_nearest("queens-gambit", &["d4", "d5", "c4"]);
        assert!(nearest_exact.is_some());
        let (ann, plies) = nearest_exact.unwrap();
        assert_eq!(plies, 3);
        assert!(ann.explanation.contains("Queen's Gambit"));

        // annotate_nearest on extended unannotated line
        let nearest_ext = annotate_nearest("queens-gambit", &["d4", "d5", "c4", "a6", "h3"]);
        assert!(nearest_ext.is_some());
        let (ann2, plies2) = nearest_ext.unwrap();
        assert_eq!(plies2, 3);
        assert_eq!(ann2.explanation, ann.explanation);

        // Unknown family returns None
        assert!(annotate("unknown-opening", &["e4"]).is_none());
        assert!(annotate_nearest("unknown-opening", &["e4"]).is_none());
    }

    #[test]
    fn test_after_book_lookup_and_fallback() {
        // Specific after-book line
        let specific = after_book(
            "queens-gambit",
            &["d4", "d5", "c4", "e6", "Nc3", "Nf6", "cxd5", "exd5", "Bg5", "c6", "e3", "Be7", "Bd3", "O-O"],
        );
        assert!(specific.is_some());
        assert!(specific.unwrap().position_character.contains("Carlsbad"));

        // Fallback after-book
        let fallback = after_book("queens-gambit", &["d4", "d5", "a3"]);
        assert!(fallback.is_some());
        assert_eq!(fallback.unwrap().position_character, QUEENS_GAMBIT_AFTER_BOOK_DEFAULT.position_character);

        // Invalid family
        assert!(after_book("non-existent", &[]).is_none());
    }

    #[test]
    fn test_generic_tips() {
        assert!(generic_tip("opening").contains("center"));
        assert!(generic_tip("middlegame").contains("plan"));
        assert!(generic_tip("endgame").contains("king"));
        assert!(!generic_tip("other").is_empty());
    }

    #[test]
    fn test_no_forbidden_phrases_in_theory_or_annotations() {
        let forbidden = [
            "Noah's Ark",
            "Greek Gift",
            "bites on Granite",
            "bites on granite",
            "Panno/Benoni hybrid",
            "Panno/Benoni",
            "Bronstein Variation",
            "Arkell-Khenkin",
            "Korchnoi",
            "Rubinstein system",
            "Slav Accepted gambit",
            "Sicilian-Modern hybrid",
            "Byrne-Austrian hybrids",
            "tactical tactics",
            "kingside sacrifice on e6",
            "knight on d6",
            "heading for g6 or d7",
            "controls the open c-file",
            "open c-file and d-file",
            "discovered attacks from the g7 bishop",
            "outpost on b5",
            "...Rb8 and ...b5",
            "aiming for checkmate",
            "mating initiative",
            "5.Qxd4 exd5",
            "IQP on d5 for Black",
            "Blockade the d5 pawn",
            "c6-d5-e6",
            // Leading space on purpose: a plain "open c-file" would also match the
            // correct "half-open c-file" and "semi-open c-file".
            " open c-file",
            "Open c-file",
            "Tal Variation",
            "Karpov Variation",
            "Tartakower Variation",
            "6...Na6",
            "bishop pair and open lines",
            "5.Nc5",
            "unstoppable ...f5",
            "a6-b4",
            "backward c6 pawn can remain",
            "side with less space usually",
            "Scotch Gambit",
            "Ng3-h5",
            "5.e4 dxe4",
            "Dragon-style",
            "guards key dark squares",
            "b4 outpost",
            "5...Nd7",
            "2...g6 allows",
            "3...Nf6 are rare",
            "pressure along the semi-open c-file",
            "top-tier master choices",
            "are less aggressive",
            "2.Nf3 or 2.f4 are sidelines",
            "5.Nc3 d6 transposes",
            "execute the ...c5 counter-break",
            "Use Rf7 followed by",
            "blocks the d-pawn",
            "retreating to a7",
            "attacks the f5 bishop",
            "pin or",
            "forms a battery against h7",
            "transposes into complex central tension",
            "allows the famous Traxler",
        ];

        // Check all family overviews
        for &id in ALL_FAMILIES {
            let t = family_theory(id).unwrap();
            let texts: Vec<&str> = vec![
                t.title,
                t.big_idea,
                t.pawn_structure,
                t.typical_piece_placement,
                t.when_to_choose_it,
            ]
            .into_iter()
            .chain(t.plans_for_player.iter().copied())
            .chain(t.plans_for_opponent.iter().copied())
            .chain(t.common_mistakes.iter().copied())
            .chain(t.key_traps_or_tactics.iter().copied())
            .collect();

            for text in texts {
                for &bad in &forbidden {
                    assert!(
                        !text.contains(bad),
                        "Forbidden phrase '{}' found in family {} theory: {}",
                        bad,
                        id,
                        text
                    );
                }
            }

            // Check default after-book
            let ab = after_book(id, &[]).unwrap();
            for text in [ab.position_character, ab.plan_summary] {
                for &bad in &forbidden {
                    assert!(
                        !text.contains(bad),
                        "Forbidden phrase '{}' found in family {} after_book default summary: {}",
                        bad,
                        id,
                        text
                    );
                }
            }
            for adv in ab.advice {
                for &bad in &forbidden {
                    assert!(
                        !adv.text.contains(bad),
                        "Forbidden phrase '{}' found in family {} after_book default: {}",
                        bad,
                        id,
                        adv.text
                    );
                }
            }
        }

        // Check all move annotations
        for ann in ANNOTATIONS {
            for &bad in &forbidden {
                assert!(
                    !ann.annotation.explanation.contains(bad),
                    "Forbidden phrase '{}' in annotation explanation for {:?}: {}",
                    bad,
                    ann.moves,
                    ann.annotation.explanation
                );
                if let Some(alt) = ann.annotation.alternative {
                    assert!(
                        !alt.contains(bad),
                        "Forbidden phrase '{}' in annotation alternative for {:?}: {}",
                        bad,
                        ann.moves,
                        alt
                    );
                }
            }
        }

        // Check specific after-book entries
        for entry in SPECIFIC_AFTER_BOOK {
            for text in [entry.after_book.position_character, entry.after_book.plan_summary] {
                for &bad in &forbidden {
                    assert!(
                        !text.contains(bad),
                        "Forbidden phrase '{}' in specific after_book summary for {:?}: {}",
                        bad,
                        entry.moves,
                        text
                    );
                }
            }
            for adv in entry.after_book.advice {
                for &bad in &forbidden {
                    assert!(
                        !adv.text.contains(bad),
                        "Forbidden phrase '{}' in specific after_book for {:?}: {}",
                        bad,
                        entry.moves,
                        adv.text
                    );
                }
            }
        }
    }

    #[test]
    fn test_alternative_move_numbers_match_the_annotated_move() {
        for ann in ANNOTATIONS {
            let Some(alt) = ann.annotation.alternative else {
                continue;
            };
            let digits: String = alt.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                continue;
            }
            let rest = &alt[digits.len()..];
            let dots = rest.chars().take_while(|&c| c == '.').count();
            if dots != 1 && dots != 3 {
                continue;
            }
            let ply = ann.moves.len();
            let expected_number = ply.div_ceil(2);
            let expected_dots = if ply % 2 == 1 { 1 } else { 3 };
            assert_eq!(
                (digits.parse::<usize>().unwrap(), dots),
                (expected_number, expected_dots),
                "Alternative move number mismatch for {:?} ({}): {}",
                ann.moves,
                ann.family_id,
                alt
            );
        }
    }

    fn role_value(role: shakmaty::Role) -> u32 {
        match role {
            shakmaty::Role::Pawn => 1,
            shakmaty::Role::Knight | shakmaty::Role::Bishop => 3,
            shakmaty::Role::Rook => 5,
            shakmaty::Role::Queen => 9,
            shakmaty::Role::King => 0,
        }
    }

    /// The first move of every annotation `alternative` (the token after a leading
    /// `N.` or `N...`) must be legal in the position before the annotated move, and
    /// the piece it moves must not simply be lost: if the opponent can capture it on
    /// its destination square and the mover cannot recapture there, the alternative
    /// must have at least won back equal material by capturing. Pawn moves are not
    /// checked. This is a cheap one-ply check, not an engine.
    #[test]
    fn test_alternative_first_move_is_legal_and_does_not_hang_a_piece() {
        for ann in ANNOTATIONS {
            let Some(alt) = ann.annotation.alternative else {
                continue;
            };
            let digits: String = alt.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                continue;
            }
            let rest = &alt[digits.len()..];
            let dots = rest.chars().take_while(|&c| c == '.').count();
            if dots != 1 && dots != 3 {
                continue;
            }
            let token = rest[dots..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches([',', '.', ';', ':', ')', '!', '?']);

            let mut pos = Chess::default();
            for &san_str in &ann.moves[..ann.moves.len() - 1] {
                let m = San::from_ascii(san_str.as_bytes()).unwrap().to_move(&pos).unwrap();
                pos.play_unchecked(m);
            }
            let san = San::from_ascii(token.as_bytes())
                .unwrap_or_else(|e| panic!("Alternative '{}' for {:?}: bad SAN '{}': {:?}", alt, ann.moves, token, e));
            let m = san
                .to_move(&pos)
                .unwrap_or_else(|e| panic!("Alternative '{}' for {:?}: illegal '{}': {:?}", alt, ann.moves, token, e));

            let moved_value = role_value(m.role());
            let won_value = m.capture().map_or(0, role_value);
            let to = m.to();
            let is_castle = matches!(m, shakmaty::Move::Castle { .. });
            pos.play_unchecked(m);
            // Pawn moves are skipped: offering a pawn that is regained a move later
            // (e.g. 5...c5 6.dxc5) is a normal opening idea, so only pieces are checked.
            if is_castle || moved_value <= 1 || moved_value <= won_value {
                continue;
            }
            for reply in pos.legal_moves() {
                if reply.to() != to || !reply.is_capture() {
                    continue;
                }
                let mut after = pos.clone();
                after.play_unchecked(reply);
                let recaptured = after.legal_moves().iter().any(|r| r.to() == to && r.is_capture());
                assert!(
                    recaptured,
                    "Alternative '{}' for {:?} ({}) hangs a piece: {} can be taken on {} with no recapture",
                    alt,
                    ann.moves,
                    ann.family_id,
                    token,
                    to
                );
            }
        }
    }
}
