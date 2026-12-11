//! "General ideas": a short plain-words checklist (plan, king safety, bishops, knights,
//! pawn structure, watch-outs) for EVERY free-play line, however short.
//!
//! Pure content, no UI. One curated set per pack and structure (Exchange QGD vs Slav, Giuoco vs
//! Evans, Advance vs Classical Caro-Kann ...) chosen from the pack, the entry name and the SAN
//! moves played so far, plus a neutral fallback when the pack is unknown.
//!
//! For the two Learn repertoires (Queen's Gambit as White, Modern Defense as Black) the sets
//! follow `repertoire.rs`: Black castles short before striking with ...c5 / ...e5, White plays
//! Bg5 before e3 in the Exchange and then the b4-b5 minority attack or the e3/Nge2/f3/e4 break.
//! `theory::tests` pins the key phrases.

use crate::families::GroupKey;

/// What a general idea is about. The label is shown as TEXT (never colour or emoji only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdeaCategory {
    Plan,
    KingSafety,
    Bishops,
    Knights,
    Structure,
    WatchOut,
}

impl IdeaCategory {
    pub const ALL: [IdeaCategory; 6] = [
        IdeaCategory::Plan,
        IdeaCategory::KingSafety,
        IdeaCategory::Bishops,
        IdeaCategory::Knights,
        IdeaCategory::Structure,
        IdeaCategory::WatchOut,
    ];

    /// Badge text.
    pub fn label(self) -> &'static str {
        match self {
            IdeaCategory::Plan => "Plan",
            IdeaCategory::KingSafety => "King safety",
            IdeaCategory::Bishops => "Bishops",
            IdeaCategory::Knights => "Knights & trades",
            IdeaCategory::Structure => "Pawn structure",
            IdeaCategory::WatchOut => "Watch out",
        }
    }
}

/// One line of the checklist: a category badge and one short sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Idea {
    pub category: IdeaCategory,
    pub text: &'static str,
}

/// Most bullets a list may have, and the longest text of one bullet.
pub const MAX_IDEAS: usize = 6;
pub const MAX_IDEA_CHARS: usize = 140;

use IdeaCategory::{Bishops, KingSafety, Knights, Plan, Structure, WatchOut};

const fn i(category: IdeaCategory, text: &'static str) -> Idea {
    Idea { category, text }
}

// ── Neutral fallback (no pack known) ───────────────────────────────────────

static GENERIC: &[Idea] = &[
    i(Plan, "Fight for the centre with pawns on d4/e4 (or d5/e5), then play on the wing where you have more space."),
    i(KingSafety, "Castle early, usually short, and connect your rooks before starting any attack."),
    i(Bishops, "Point each bishop at the centre or a long diagonal and do not block it with your own pawns."),
    i(Knights, "Knights belong near the centre (c3, f3, d2); trade them for bishops only if it helps your plan."),
    i(Structure, "Avoid isolated, doubled or backward pawns of your own and aim at the ones your opponent has."),
    i(WatchOut, "Do not move the same piece twice without a reason, and check every capture and check before you move."),
];

// ── Queen's Gambit (White; follows the Learn repertoire) ───────────────────

static QG_EXCHANGE: &[Idea] = &[
    i(Plan, "Minority attack: play b4-b5 against Black's c6 pawn. The other plan is e3, Nge2, f3 and the e4 break."),
    i(KingSafety, "Castle short after e3, Bd3 and Nge2; the b-pawn attack is on the other wing, so your king stays safe."),
    i(Bishops, "Bg5 before e3, then Bd3 on the b1-h7 diagonal; Bxf6 removes a defender of d5 when it helps."),
    i(Knights, "Keep a knight on e2 or f3 to back up e4, and do not let a Black knight settle on e4 for free."),
    i(Structure, "The half-open c-file is yours: after b5 and bxc6, Black's c6 pawn is a backward target for your rooks."),
    i(WatchOut, "Do not play e3 before the c1-bishop is out, and do not push e4 until your pieces support it."),
];

static QG_SLAV: &[Idea] = &[
    i(Plan, "Build with Nf3, Nc3 and e3, win back c4 with Bxc4, then prepare e4. Stop ...b5 with a4."),
    i(KingSafety, "Castle short once e3 and your light bishop are out; do not leave the king in the centre."),
    i(Bishops, "Light bishop to c4 (if Black takes) or d3, aimed at the kingside; the c1-bishop comes out via d2 after e3."),
    i(Knights, "Knights on f3 and c3 control e5 and d5; keep both until the e4 break is ready."),
    i(Structure, "Black's c6/d5 chain is solid; your trumps are the extra central space and the e4 break."),
    i(WatchOut, "Stop ...b5 with a4 in the Slav; in the Semi-Slav watch ...dxc4 and ...b5 (the Meran plan)."),
];

static QG_ACCEPTED: &[Idea] = &[
    i(Plan, "Win the c4 pawn back at once with e3 and Bxc4, then use your central pawns; stop ...b5 with a4."),
    i(KingSafety, "Castle short right after Bxc4, before Black's ...c5 hits your d4 pawn."),
    i(Bishops, "The light bishop on c4 eyes f7 along a2-g8; if it is hit, drop back to e2 or b3 and keep it."),
    i(Knights, "Knights on f3 and c3 support d4 and the e4 push; keep both until the centre is settled."),
    i(Structure, "You get the central pawn majority; Black's counterplay is ...c5 and ...b5 on the queenside."),
    i(WatchOut, "Black's ...b5 gains space and holds the pawn: meet it with a4 before it takes hold."),
];

static QG_DEFAULT: &[Idea] = &[
    i(Plan, "Keep pressure on d5 with c4, Nc3 and Bg5, then choose the b4-b5 minority attack or the e4 break."),
    i(KingSafety, "Castle short and leave the king there; your play is in the centre and on the queenside."),
    i(Bishops, "Develop the dark bishop (Bg5 or Bf4) before e3, then the light bishop to d3 or e2."),
    i(Knights, "Knights to c3 and f3 pressure d5 and e5; trading Black's f6 knight weakens d5 and e4."),
    i(Structure, "If Black plays ...c5 and trades on d4, recapture with a piece and blockade the isolated d5 pawn."),
    i(WatchOut, "Elephant Trap: after Bg5 Nbd7 cxd5 exd5, Nxd5?? Nxd5! Bxd8 Bb4+ wins back the queen and a piece."),
];

// ── Modern Defense (Black; follows the Learn repertoire) ───────────────────

static MODERN_E4: &[Idea] = &[
    i(Plan, "Play ...g6, ...Bg7, ...d6 and ...Nf6, castle, then strike the centre with ...c5 or ...e5."),
    i(KingSafety, "Castle short early (...O-O) before you open the centre; the g7 bishop and g6 pawn shield the king."),
    i(Bishops, "The g7 bishop on the long diagonal a1-h8 is your key piece; do not trade it off cheaply."),
    i(Knights, "Knights go to f6 and d7 (or a6), heading for c5 or e5; trading White's c3 knight eases the centre."),
    i(Structure, "White has more central space; your d6 and g6 pawns stay flexible until ...c5 or ...e5 challenges d4/e4."),
    i(WatchOut, "Do not wait forever: without ...c5 or ...e5, White's big centre and the e4-e5 push will cramp you."),
];

static MODERN_AUSTRIAN: &[Idea] = &[
    i(Plan, "Against f4 play ...Nf6 and ...O-O, then ...Na6 and ...c5 to hit d4 before White's e5 push."),
    i(KingSafety, "Castle short first, then strike at White's overextended pawn centre."),
    i(Bishops, "The g7 bishop pressures d4; a pawn trade there opens its long diagonal toward b2."),
    i(Knights, "...Na6 supports ...c5 and can go to c7 or b4; ...Nf6 pressures the e4 pawn."),
    i(Structure, "White's pawns on e4 and f4 are far advanced and need protecting, which ties his pieces down."),
    i(WatchOut, "Watch for e4-e5, which gains space and kicks the f6 knight before you are coordinated."),
];

static MODERN_150: &[Idea] = &[
    i(Plan, "Against Be3 and Qd2 play ...a6 and ...b5 for queenside counterplay, above all if White castles long."),
    i(KingSafety, "Castle short once ready; if White castles long, your ...a6 and ...b5 advance is aimed at his king."),
    i(Bishops, "Bh6 aims to trade your g7 bishop; if you allow it, have your ...b5 counterplay already going."),
    i(Knights, "...Nd7 guards e5 and c5 and backs up ...b5; ...Ngf6 can follow to hit e4."),
    i(Structure, "Pawns on a6 and b5 gain space and hit White's c3 knight, which is a defender of e4."),
    i(WatchOut, "If White castles long and pushes h4-h5, answer ...h5 to freeze the kingside and keep counterplay."),
];

static MODERN_D4: &[Idea] = &[
    i(Plan, "Set up ...Bg7, ...d6, ...Nf6 and ...O-O, then strike with ...e5, King's Indian style."),
    i(KingSafety, "Castle short before ...e5; then even a queen trade on d8 does not cost you castling rights."),
    i(Bishops, "The g7 bishop targets d4 and b2; against Bf4 (London) hit the bishop with ...e5."),
    i(Knights, "Nf6 hits e4, and a second knight on c6 or d7 adds pressure on d4 and e5."),
    i(Structure, "After ...e5, dxe5 dxe5 the d-file opens and your rook takes it (...Rxd8) with a healthy pawn on e5."),
    i(WatchOut, "Do not play ...e5 before you are castled and developed, or White opens the centre against your king."),
];

static MODERN_FLANK: &[Idea] = &[
    i(Plan, "Answer 1.c4 or 1.Nf3 with ...g6, ...Bg7, ...d6 and ...e5, and take the centre if White has not."),
    i(KingSafety, "Castle short once ...Nf6 is out, then play ...e5 or ...f5."),
    i(Bishops, "If White fianchettoes too, the long-diagonal bishops face each other; do not trade yours cheaply."),
    i(Knights, "Develop ...Nf6 and ...Nc6 (or ...Nd7); a knight on e5 or d4 is strong if White has not played d4."),
    i(Structure, "Without a White pawn on d4, ...e5 gives you a firm central pawn and control of the dark squares."),
    i(WatchOut, "If White plays d4 later, the game transposes to your 1.d4 Modern lines: keep ...d6 and ...Bg7 flexible."),
];

// ── Pirc Defense (Black) ───────────────────────────────────────────────────

static PIRC_CLASSICAL: &[Idea] = &[
    i(Plan, "Castle, then ...c6 and ...Nbd7 prepare ...e5 (or ...b5); ...c5 is the other way to hit d4."),
    i(KingSafety, "Castle short early (...O-O); the g7 bishop and g6 pawn shield the king."),
    i(Bishops, "The g7 bishop watches the a1-h8 diagonal; the c8 bishop goes to g4 or b7 depending on your pawns."),
    i(Knights, "Nf6 pressures e4; ...Nbd7 supports ...e5. Trading White's e4-defending knight eases your game."),
    i(Structure, "White's e4/d4 centre is big; attack it with ...c5 or ...e5 before it can advance."),
    i(WatchOut, "Watch e4-e5 kicking the f6 knight, and h4-h5 storms if White plays Be3 and Qd2."),
];

static PIRC_AUSTRIAN: &[Idea] = &[
    i(Plan, "Against f4 castle, then ...Na6 or ...Nc6 and ...c5 to hit d4 before White consolidates."),
    i(KingSafety, "Castle short at once, before the centre opens."),
    i(Bishops, "Keep the g7 bishop; a pawn trade on d4 opens its long diagonal."),
    i(Knights, "...Nf6 pressures e4 and ...Na6 or ...Nc6 backs up ...c5; trade White's e4 defenders."),
    i(Structure, "White's centre of e4, f4 and d4 is wide but overextended: undermine d4 and e4."),
    i(WatchOut, "Watch for e4-e5, which kicks the f6 knight and gains space; answer it with ...dxe5 and active pieces."),
];

static PIRC_150: &[Idea] = &[
    i(Plan, "Against Be3 and Qd2 play ...c6 and ...b5 (or ...a6) for queenside counterplay, with ...Nbd7 and ...e5 in reserve."),
    i(KingSafety, "If White castles long, race with ...b5; if he castles short, castle short too and play ...c5 or ...e5."),
    i(Bishops, "Bh6 aims to trade your g7 bishop; make sure your counterplay is quick before you allow it."),
    i(Knights, "...Nbd7 supports ...e5 and ...b5; trading White's c3 knight loosens his hold on e4."),
    i(Structure, "White's f3, e4 and d4 pawns form a wall; your pawn breaks ...b5 and ...c5 open it."),
    i(WatchOut, "Watch for h4-h5 pawn storms after White castles long; do not play passively."),
];

// ── King's Indian Defense (Black) ──────────────────────────────────────────

static KID_CLASSICAL: &[Idea] = &[
    i(Plan, "Strike with ...e5 after castling; once White locks the centre with d5, attack the kingside with ...f5 and ...g5."),
    i(KingSafety, "Castle short early; the king is safe behind g6 until your own ...f5 pawn storm begins."),
    i(Bishops, "Keep the g7 bishop: behind the e5 pawn it backs ...f5-f4 and guards your king."),
    i(Knights, "Reroute the f6 knight (d7, e8 or h5) to free the f-pawn; c5 and f4 are good outposts."),
    i(Structure, "In the locked centre White attacks on the queenside (c5, b4) and you on the kingside; speed decides."),
    i(WatchOut, "Do not play ...f5 before it is prepared, and do not ignore White's queenside pawn storm."),
];

static KID_FIANCHETTO: &[Idea] = &[
    i(Plan, "Castle, then fight for the centre with ...e5 or ...c5 (or ...c6, ...Nbd7, ...e5)."),
    i(KingSafety, "Castle short at once; the king is safe behind g6 while you prepare the centre break."),
    i(Bishops, "White's g2 bishop contests the long diagonal and d5; your g7 bishop answers it, so keep it."),
    i(Knights, "...Nbd7 (or ...Nc6) backs ...e5; trade White's c3 knight if it helps the break."),
    i(Structure, "Attack d4 with pawns and pieces: the d4/c4 pair against your d6/g6 set-up decides who has the space."),
    i(WatchOut, "Do not get cramped by d4-d5 and a later c5: meet it with ...e5 or ...c6 in time."),
];

static KID_SAMISCH: &[Idea] = &[
    i(Plan, "Against f3 and Be3 play ...c5 or ...e5 with ...Nc6; if White castles long, add ...a6 and ...b5."),
    i(KingSafety, "Castle short; if White castles long it is a race, so your attack must be quicker."),
    i(Bishops, "White's pawns blunt the g7 bishop; open it with ...c5 or ...e5."),
    i(Knights, "...Nc6 pressures d4 and e5; keep your knights flexible before choosing ...f5 or ...a6 plans."),
    i(Structure, "White's f3 pawn blocks his own knight on f3, so he has fewer piece plans: hit his centre."),
    i(WatchOut, "Watch for h4-h5 pawn storms after White castles long; open the centre before they land."),
];

static KID_FOUR_PAWNS: &[Idea] = &[
    i(Plan, "Attack White's big centre at once with ...c5, then ...Na6 or ...Nc6 and ...e5, before he consolidates."),
    i(KingSafety, "Castle short quickly; White's pawn mass could roll forward with e5 or d5."),
    i(Bishops, "The g7 bishop pressures d4; trade pawns on d4 to open its diagonal."),
    i(Knights, "...Na6 or ...Nc6 supports ...c5 and ...e5; ...Nh5 can hit the f4 pawn."),
    i(Structure, "White's four pawns (c4, d4, e4, f4) give space but are also targets; undermine d4 first."),
    i(WatchOut, "Watch the e4-e5 and d4-d5 pushes that gain space with tempo; have ...dxe5 or ...Nc6 ready."),
];

// ── Italian Game (White) ───────────────────────────────────────────────────

static ITALIAN_GIUOCO: &[Idea] = &[
    i(Plan, "Build with c3 and d3 (quiet) or c3 and d4 (main line); play d4 when your pieces are ready."),
    i(KingSafety, "Castle short early, then Re1 and the knight reroute."),
    i(Bishops, "Keep the c4 bishop on the a2-g8 diagonal (retreat to b3); the dark bishop goes to g5 or e3."),
    i(Knights, "Reroute the b1 knight with Nbd2, then f1 and g3, so your f3 knight and bishop have room."),
    i(Structure, "The e4/e5 centre is balanced; the d4 break opens it where your better development counts."),
    i(WatchOut, "Watch for ...Nxe4 and ...d5 shots if e4 is loose, and for a ...Bg4 pin on your f3 knight."),
];

static ITALIAN_EVANS: &[Idea] = &[
    i(Plan, "Evans Gambit: b4 gives a pawn for time. Follow with c3 and d4, then attack e5 and f7."),
    i(KingSafety, "Castle short quickly: once the centre opens, a king stuck in the middle is a target."),
    i(Bishops, "The c4 bishop keeps the a2-g8 diagonal aimed at f7; the dark bishop can use b2 or a3."),
    i(Knights, "Knights to f3 and g5 or e5 add pressure on f7 and the centre."),
    i(Structure, "Black has an extra pawn; you have a big d4/e4 centre and the lead in development."),
    i(WatchOut, "Do not drift: if you fail to build the c3-d4 centre quickly, Black simply keeps the extra pawn."),
];

static ITALIAN_TWO_KNIGHTS: &[Idea] = &[
    i(Plan, "Against ...Nf6 either play the calm d3 and c3, or d4 and Ng5 to hit f7 with a clear idea."),
    i(KingSafety, "Castle short early; Ng5 raids are risky while your own king is still in the centre."),
    i(Bishops, "Keep the bishop on the a2-g8 diagonal at f7; retreat to b3 or d3 if it is attacked."),
    i(Knights, "Ng5 targets f7 but costs time; do not repeat knight moves unless it wins something."),
    i(Structure, "After ...d5 and exd5 the position opens; play for piece activity and the d4 strike."),
    i(WatchOut, "Watch the ...Nxe4 and ...d5 counter-strike, and Fried Liver tricks when Black recaptures wrongly."),
];

static ITALIAN_DEFAULT: &[Idea] = &[
    i(Plan, "Develop with Nf3 and Bc4, play c3 and d4, and aim your pieces at f7."),
    i(KingSafety, "Castle short early; do not start a kingside attack with the king still in the centre."),
    i(Bishops, "Bishop on the a2-g8 diagonal at f7; the dark bishop to g5 or e3; retreat to b3 if hit."),
    i(Knights, "Bring both knights out (f3, then Nbd2 or c3) before pushing the pawns."),
    i(Structure, "The e4/e5 centre is open to a d4 break; keep your pawns on e4, d3 or d4 solid."),
    i(WatchOut, "Do not play d4 before your kingside is developed, or the central pawn falls."),
];

// ── Caro-Kann Defense (Black) ──────────────────────────────────────────────

static CARO_ADVANCE: &[Idea] = &[
    i(Plan, "Challenge White's e5/d4 chain: ...c5 hits d4, ...Qb6 adds pressure, and ...Nc6 follows."),
    i(KingSafety, "Castle short once ...e6 and ...Ne7 are in; the closed centre gives you time."),
    i(Bishops, "Develop the c8 bishop to f5 (or g4) BEFORE ...e6; it is your best piece here."),
    i(Knights, "Knights go to e7 (then f5) and c6 or d7, aimed at d4."),
    i(Structure, "White's e5/d4 chain gains space; its base d4 is the target of ...c5 and ...Nc6."),
    i(WatchOut, "Do not play ...e6 before the bishop is out, and watch h4-h5 ideas against a bishop on f5."),
];

static CARO_CLASSICAL: &[Idea] = &[
    i(Plan, "After ...dxe4 Nxe4 develop ...Bf5, then ...e6, ...Nd7 and ...Ngf6; ...c5 frees the position later."),
    i(KingSafety, "Castle short once your pieces are out, and play ...h6 early to keep the f5 bishop safe."),
    i(Bishops, "Light bishop to f5 (or g4) before ...e6; it is your good bishop, so trade it only on your terms."),
    i(Knights, "Trade White's strong e4 knight with ...Nd7 and ...Ngf6 so it cannot stay in the centre."),
    i(Structure, "Compact c6/e6 pawns give White few weaknesses; aim for solid piece play and a safe endgame."),
    i(WatchOut, "After ...Nd7 and Qe2, ...Ngf6?? loses to Nd6# (smothered mate); h4-h5 can trap the f5 bishop."),
];

static CARO_EXCHANGE: &[Idea] = &[
    i(Plan, "Develop with ...Nf6, ...Nc6 and ...e6; hit d4 and, in the Panov, aim at an isolated d-pawn."),
    i(KingSafety, "Castle short quickly; your king is safe while you pressure d4."),
    i(Bishops, "Get the c8 bishop out (f5 or g4) before ...e6 when you can; otherwise ...Be7 and castle."),
    i(Knights, "Knights on f6 and c6 hit d4; blockade an isolated White d-pawn with a knight on d5."),
    i(Structure, "In the Panov White's d-pawn can become isolated after c4xd5: it is the long-term target."),
    i(WatchOut, "Watch Qb3 and Bf4 pressure in the Exchange; keep b7 and c6 covered."),
];

static CARO_DEFAULT: &[Idea] = &[
    i(Plan, "Challenge the centre with ...c6 and ...d5; later ...c5 or ...e5 frees the position."),
    i(KingSafety, "Castle short after ...e6 and ...Be7; the solid pawns keep your king safe."),
    i(Bishops, "Get the light bishop out (f5 or g4) BEFORE ...e6; the dark bishop goes to e7."),
    i(Knights, "Knights to f6 and d7 (or c6); trade White's central knight to keep things simple."),
    i(Structure, "A solid c6/d5/e6 chain has few weaknesses; your plans are ...c5 or a safe endgame."),
    i(WatchOut, "Do not play ...e6 before the c8 bishop is out, or you drift into a passive French-style game."),
];

// ── Selection ──────────────────────────────────────────────────────────────

/// Does White (even plies) or Black (odd plies) play `san` in `history`?
fn played_by(history: &[&str], white: bool, san: &str) -> bool {
    history.iter().enumerate().any(|(ply, &m)| (ply % 2 == 0) == white && m == san)
}

fn has(history: &[&str], san: &str) -> bool {
    history.contains(&san)
}

/// The curated set for a pack, entry name and SAN moves played so far.
fn select(group: GroupKey, name: &str, h: &[&str]) -> &'static [Idea] {
    match group {
        GroupKey::QueensGambit => {
            if name.starts_with("Slav") || name.starts_with("Semi-Slav") || h.get(3) == Some(&"c6") {
                QG_SLAV
            } else if name.starts_with("Queen's Gambit Accepted") || h.get(3) == Some(&"dxc4") {
                QG_ACCEPTED
            } else if name.contains("Exchange") || (has(h, "cxd5") && has(h, "exd5")) {
                QG_EXCHANGE
            } else {
                QG_DEFAULT
            }
        }
        GroupKey::ModernDefense => {
            if h.first() == Some(&"e4") || h.is_empty() {
                if played_by(h, true, "f4") {
                    MODERN_AUSTRIAN
                } else if played_by(h, true, "Be3") {
                    MODERN_150
                } else {
                    MODERN_E4
                }
            } else if h.first() == Some(&"d4") {
                MODERN_D4
            } else {
                MODERN_FLANK
            }
        }
        GroupKey::PircDefense => {
            if played_by(h, true, "f4") {
                PIRC_AUSTRIAN
            } else if played_by(h, true, "Be3") || (played_by(h, true, "Bg5") && played_by(h, true, "f3")) {
                PIRC_150
            } else {
                PIRC_CLASSICAL
            }
        }
        GroupKey::KingsIndian => {
            if name.contains("misch") || played_by(h, true, "f3") {
                KID_SAMISCH
            } else if name.contains("Four Pawns") || played_by(h, true, "f4") {
                KID_FOUR_PAWNS
            } else if name.contains("Fianchetto") || played_by(h, true, "g3") {
                KID_FIANCHETTO
            } else {
                KID_CLASSICAL
            }
        }
        GroupKey::ItalianGame => {
            if name.contains("Evans") || played_by(h, true, "b4") {
                ITALIAN_EVANS
            } else if name.contains("Two Knights") || (h.get(3) == Some(&"Nf6") && has(h, "Bc4")) {
                ITALIAN_TWO_KNIGHTS
            } else if name.contains("Giuoco") {
                ITALIAN_GIUOCO
            } else {
                ITALIAN_DEFAULT
            }
        }
        GroupKey::CaroKann => {
            if name.contains("Advance") || h.get(4) == Some(&"e5") {
                CARO_ADVANCE
            } else if name.contains("Exchange") || name.contains("Panov") || h.get(4) == Some(&"exd5") {
                CARO_EXCHANGE
            } else if name.contains("Classical") || has(h, "dxe4") {
                CARO_CLASSICAL
            } else {
                CARO_DEFAULT
            }
        }
    }
}

/// The compact "General ideas" checklist for a free-play line.
///
/// - `group`: the pack being played (`None`: a neutral checklist).
/// - `entry_name`: the dataset name of the line ("" if unknown).
/// - `history`: the SAN moves played so far (the book line when it has ended).
///
/// Always 3 to [`MAX_IDEAS`] bullets, one per category at most, each at most
/// [`MAX_IDEA_CHARS`] characters.
pub fn general_ideas(group: Option<GroupKey>, entry_name: &str, history: &[&str]) -> Vec<Idea> {
    match group {
        Some(g) => select(g, entry_name, history).to_vec(),
        None => GENERIC.to_vec(),
    }
}

/// Every curated set (for tests and audits).
pub fn all_idea_sets() -> Vec<(&'static str, &'static [Idea])> {
    vec![
        ("generic", GENERIC),
        ("qg-exchange", QG_EXCHANGE),
        ("qg-slav", QG_SLAV),
        ("qg-accepted", QG_ACCEPTED),
        ("qg-default", QG_DEFAULT),
        ("modern-e4", MODERN_E4),
        ("modern-austrian", MODERN_AUSTRIAN),
        ("modern-150", MODERN_150),
        ("modern-d4", MODERN_D4),
        ("modern-flank", MODERN_FLANK),
        ("pirc-classical", PIRC_CLASSICAL),
        ("pirc-austrian", PIRC_AUSTRIAN),
        ("pirc-150", PIRC_150),
        ("kid-classical", KID_CLASSICAL),
        ("kid-fianchetto", KID_FIANCHETTO),
        ("kid-samisch", KID_SAMISCH),
        ("kid-four-pawns", KID_FOUR_PAWNS),
        ("italian-giuoco", ITALIAN_GIUOCO),
        ("italian-evans", ITALIAN_EVANS),
        ("italian-two-knights", ITALIAN_TWO_KNIGHTS),
        ("italian-default", ITALIAN_DEFAULT),
        ("caro-advance", CARO_ADVANCE),
        ("caro-classical", CARO_CLASSICAL),
        ("caro-exchange", CARO_EXCHANGE),
        ("caro-default", CARO_DEFAULT),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::entry_in_group;
    use crate::openings::OpeningEntry;
    use crate::repertoire::{repertoire_for_color, RepertoireNode};
    use shakmaty::Color;
    use std::collections::HashSet;

    /// Every dataset entry, parsed like `openings::parse_tsv`.
    fn entries() -> Vec<OpeningEntry> {
        let mut out = Vec::new();
        for tsv in [
            include_str!("../assets/openings/a.tsv"),
            include_str!("../assets/openings/b.tsv"),
            include_str!("../assets/openings/c.tsv"),
            include_str!("../assets/openings/d.tsv"),
            include_str!("../assets/openings/e.tsv"),
        ] {
            for (i, line) in tsv.lines().skip(1).enumerate() {
                let mut p = line.splitn(3, '\t');
                if let (Some(eco), Some(name), Some(pgn)) = (p.next(), p.next(), p.next()) {
                    out.push(OpeningEntry { row: i + 1, eco: eco.into(), name: name.into(), pgn: pgn.into() });
                }
            }
        }
        out
    }

    fn sans(pgn: &str) -> Vec<&str> {
        pgn.split_whitespace()
            .filter(|t| !t.ends_with('.') && !matches!(*t, "*" | "1-0" | "0-1" | "1/2-1/2"))
            .collect()
    }

    fn check_list(label: &str, list: &[Idea]) {
        assert!((3..=MAX_IDEAS).contains(&list.len()), "{label}: {} ideas", list.len());
        let mut texts = HashSet::new();
        let mut cats = HashSet::new();
        for idea in list {
            assert!(!idea.text.trim().is_empty(), "{label}: empty text");
            assert!(idea.text.chars().count() <= MAX_IDEA_CHARS, "{label}: too long: {}", idea.text);
            assert!(texts.insert(idea.text), "{label}: duplicate text {}", idea.text);
            assert!(cats.insert(idea.category.label()), "{label}: category repeated");
            assert!(!idea.category.label().is_empty());
        }
    }

    #[test]
    fn every_curated_set_is_well_formed() {
        for (label, set) in all_idea_sets() {
            check_list(label, set);
            assert_eq!(set.len(), 6, "{label}: curated sets cover all six categories");
        }
        let labels: HashSet<_> = IdeaCategory::ALL.iter().map(|c| c.label()).collect();
        assert_eq!(labels.len(), IdeaCategory::ALL.len());
    }

    #[test]
    fn every_dataset_line_of_every_pack_gets_general_ideas() {
        let all = entries();
        let mut per_pack = std::collections::HashMap::new();
        for &g in GroupKey::ALL {
            for e in all.iter().filter(|e| entry_in_group(g, e)) {
                let h = sans(&e.pgn);
                // Whole line, and every prefix: the panel is shown from move 1 on.
                for n in 0..=h.len() {
                    let list = general_ideas(Some(g), &e.name, &h[..n]);
                    check_list(&format!("{g:?} {} after {n}", e.name), &list);
                }
                *per_pack.entry(g).or_insert(0usize) += 1;
            }
        }
        assert!(per_pack.values().sum::<usize>() > 600, "swept too few lines: {per_pack:?}");
        assert_eq!(per_pack.len(), GroupKey::ALL.len());
        // The fallback is used when no pack is known, also for an empty line.
        check_list("none", &general_ideas(None, "", &[]));
        check_list("empty", &general_ideas(Some(GroupKey::CaroKann), "", &[]));
    }

    #[test]
    fn structure_selection_picks_the_expected_set() {
        let g = |k, name, line: &str| general_ideas(Some(k), name, &sans(line))[0].text;
        let set = |s: &'static [Idea]| s[0].text;
        assert_eq!(g(GroupKey::QueensGambit, "", "1. d4 d5 2. c4 e6 3. Nc3 Nf6 4. cxd5 exd5"), set(QG_EXCHANGE));
        assert_eq!(g(GroupKey::QueensGambit, "Slav Defense: Exchange Variation", "1. d4 d5 2. c4 c6 3. cxd5 cxd5"), set(QG_SLAV));
        assert_eq!(g(GroupKey::QueensGambit, "Queen's Gambit Accepted", "1. d4 d5 2. c4 dxc4"), set(QG_ACCEPTED));
        assert_eq!(g(GroupKey::QueensGambit, "", "1. d4 d5 2. c4 e6"), set(QG_DEFAULT));
        assert_eq!(g(GroupKey::ModernDefense, "", "1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4"), set(MODERN_AUSTRIAN));
        assert_eq!(g(GroupKey::ModernDefense, "", "1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. Be3"), set(MODERN_150));
        assert_eq!(g(GroupKey::ModernDefense, "", "1. e4 g6"), set(MODERN_E4));
        assert_eq!(g(GroupKey::ModernDefense, "", "1. d4 g6"), set(MODERN_D4));
        assert_eq!(g(GroupKey::ModernDefense, "", "1. c4 g6"), set(MODERN_FLANK));
        assert_eq!(g(GroupKey::ItalianGame, "Italian Game: Evans Gambit", "1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. b4"), set(ITALIAN_EVANS));
        assert_eq!(g(GroupKey::CaroKann, "Caro-Kann Defense: Advance Variation", "1. e4 c6 2. d4 d5 3. e5"), set(CARO_ADVANCE));
        assert_eq!(g(GroupKey::KingsIndian, "King's Indian Defense: Sämisch Variation", "1. d4 Nf6"), set(KID_SAMISCH));
    }

    #[test]
    fn every_curated_set_is_used_by_some_line() {
        let all = entries();
        let mut seen: HashSet<&'static str> = HashSet::new();
        for &g in GroupKey::ALL {
            for e in all.iter().filter(|e| entry_in_group(g, e)) {
                let h = sans(&e.pgn);
                for n in 0..=h.len() {
                    seen.insert(general_ideas(Some(g), &e.name, &h[..n])[0].text);
                }
            }
        }
        // No dataset line has White's Be3 against the Modern; the set is for a player who
        // leaves the book there (the end panel also shows after "You left the book").
        let off_book_only = ["generic", "modern-150"];
        let dead: Vec<_> = all_idea_sets()
            .iter()
            .filter(|(l, s)| !off_book_only.contains(l) && !seen.contains(s[0].text))
            .map(|(l, _)| *l)
            .collect();
        assert!(dead.is_empty(), "sets no dataset line selects: {dead:?}");
    }

    /// Every `because` / `what_trying` text of a Learn repertoire, lower-cased.
    fn repertoire_corpus(color: Color) -> String {
        fn walk(n: &RepertoireNode, out: &mut String) {
            out.push_str(n.because);
            out.push(' ');
            out.push_str(n.what_trying);
            out.push(' ');
            for c in &n.children {
                walk(c, out);
            }
        }
        let mut s = String::new();
        for r in &repertoire_for_color(color).roots {
            walk(r, &mut s);
        }
        s.to_lowercase()
    }

    fn joined(set: &[Idea]) -> String {
        set.iter().map(|i| i.text).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn queens_gambit_ideas_agree_with_the_white_repertoire() {
        let rep = repertoire_corpus(Color::White);
        // The plans the Learn text teaches for the Exchange QGD ...
        for phrase in ["minority attack", "b4-b5", "nge2", "f3-e4", "outside the pawn chain", "castle"] {
            assert!(rep.contains(phrase), "Learn no longer says {phrase:?}: update ideas.rs");
        }
        // ... are the ones the free-play checklist names.
        let ex = joined(QG_EXCHANGE);
        for phrase in ["Minority attack", "b4-b5", "Nge2", "f3", "e4 break", "Bg5 before e3", "Bd3", "Castle short"] {
            assert!(ex.contains(phrase), "QG Exchange ideas lost {phrase:?}");
        }
        // Learn castles short and plays a4 against ...b5 in the Slav and QGA.
        for phrase in ["bxc4", "halt black's queenside expansion", "castle"] {
            assert!(rep.contains(phrase), "Learn no longer says {phrase:?}");
        }
        for (label, set) in [("slav", QG_SLAV), ("accepted", QG_ACCEPTED), ("default", QG_DEFAULT), ("exchange", QG_EXCHANGE)] {
            let all = joined(set);
            assert!(!all.contains("O-O-O") && !all.to_lowercase().contains("castle long"), "{label}: White castles short in Learn");
            let king = set.iter().find(|i| i.category == IdeaCategory::KingSafety).unwrap();
            assert!(king.text.contains("short"), "{label}: {}", king.text);
        }
        assert!(joined(QG_SLAV).contains("a4") && joined(QG_ACCEPTED).contains("a4"));
    }

    #[test]
    fn modern_ideas_agree_with_the_black_repertoire() {
        let rep = repertoire_corpus(Color::Black);
        for phrase in ["...c5", "...e5", "...b5", "...na6", "queenside counterplay", "castle", "...bg7"] {
            assert!(rep.contains(phrase), "Learn no longer says {phrase:?}: update ideas.rs");
        }
        for (label, set) in [
            ("e4", MODERN_E4), ("austrian", MODERN_AUSTRIAN), ("150", MODERN_150),
            ("d4", MODERN_D4), ("flank", MODERN_FLANK),
        ] {
            let king = set.iter().find(|i| i.category == IdeaCategory::KingSafety).unwrap();
            assert!(king.text.to_lowercase().contains("castle short"), "{label}: Learn castles short: {}", king.text);
            let plan = set.iter().find(|i| i.category == IdeaCategory::Plan).unwrap();
            assert!(["...c5", "...e5", "...b5"].iter().any(|p| plan.text.contains(p)), "{label}: {}", plan.text);
            assert!(joined(set).contains("g7") || label == "flank", "{label}: names the g7 bishop");
        }
        assert!(joined(MODERN_E4).contains("...c5 or ...e5"));
        assert!(joined(MODERN_AUSTRIAN).contains("...Na6") && joined(MODERN_AUSTRIAN).contains("...c5"));
        assert!(joined(MODERN_150).contains("...a6 and ...b5"));
        assert!(joined(MODERN_D4).contains("...e5") && joined(MODERN_D4).contains("...O-O"));
    }

    #[test]
    fn pack_texts_do_not_contradict_the_curated_plans() {
        use crate::families::family_for_group;
        use crate::theory::family_theory;
        use crate::theory_view::theory_id;
        for &g in GroupKey::ALL {
            let fam = family_for_group(g);
            let theory = family_theory(theory_id(g)).expect("theory");
            let text = format!("{} {} {}", fam.blurb, fam.description, theory.plans_for_player.join(" ")).to_lowercase();
            // Nothing in the pack text asks for a long castle where the checklist says short.
            assert!(!text.contains("castle queenside") && !text.contains("o-o-o"), "{g:?}: {text}");
        }
        // The Modern family theory asks for ...b5 only together with White castling long.
        let modern = family_theory("modern").unwrap();
        assert!(modern.plans_for_player.iter().any(|p| p.contains("...b5") && p.contains("long")));
        assert!(modern.plans_for_player.iter().any(|p| p.contains("...c5") || p.contains("...e5")));
        // The QG theory names the same two Exchange plans as the checklist.
        let qg = family_theory("queens-gambit").unwrap();
        let plans = qg.plans_for_player.join(" ");
        assert!(plans.contains("b4-b5") && plans.contains("Nge2") && plans.contains("e4"));
    }
}
