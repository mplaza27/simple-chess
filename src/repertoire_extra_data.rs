//! Expanded White lines (see `repertoire_extra.rs`). Texts only for moves not already in the tree.

use crate::repertoire_extra::{x, ExtraLine};

pub const WHITE_EXTRA: &[ExtraLine] = &[
    // W18
    x(
        "1.d4 e5 2.dxe5 Nc6 3.Nf3 Qe7 4.Bf4 Qb4+ 5.Bd2 Qxb2 6.Nc3",
        &[
            "Black offers the Englund Gambit: a pawn for quick development and a lead in the centre. It is risky and not fully sound.",
            "I accept the pawn. I will develop calmly and not grab more than I can safely hold.",
            "Black attacks the e5 pawn with a knight.",
            "I defend e5 by developing my knight to its natural square.",
            "Black adds a second attacker on e5 and starts queen raids on the queenside.",
            "My bishop adds a defender of e5 and develops outside the pawn chain.",
            "Black checks; the queen also eyes the b2 pawn.",
            "I block with the bishop. Black may take on b2, but then I get a lead in development against a queen far from home.",
            "Black takes the b2 pawn. The queen is far from its other pieces and attacks my rook on a1.",
            "I bring out my last knight. Now my queen guards a1 along the first rank, and I can harass the queen on b2 (for example with Rb1).",
        ],
    ),
    // W19
    x(
        "1.d4 Nf6 2.c4 e5 3.dxe5 Ng4 4.Bf4 Nc6 5.Nf3 Bb4+ 6.Nbd2",
        &[
            "Black plays the Budapest Gambit: ...e5 gives a pawn for quick piece play and pressure on e5.",
            "I accept the pawn. I will develop safely and keep it, or give it back when I must.",
            "Black attacks the e5 pawn again, this time with the knight.",
            "I add a defender of e5 and develop my bishop outside the pawn chain.",
            "Black attacks e5 a second time.",
            "I add another defender of e5 by developing my king's knight.",
            "Black checks to disturb my development.",
            "I block with the knight: Nc3 would allow ...Bxc3+ and doubled pawns, so this keeps my pawn structure intact.",
        ],
    ),
    // W20
    x(
        "1.d4 Nf6 2.c4 g6 3.Nc3 d5 4.cxd5 Nxd5 5.e4 Nxc3 6.bxc3 Bg7",
        &[
            "Black plays the Grunfeld: instead of ...Bg7 and ...d6, Black hits my centre at once with ...d5.",
            "I trade on d5 (the Exchange Variation): Black's knight must recapture, and I can build a big pawn centre with tempo.",
            "Black recaptures with the knight, attacking my knight on c3.",
            "I attack the knight on d5 with a pawn and claim the full centre.",
            "Black trades knights so my pawn centre is under pressure.",
            "I recapture with the b-pawn: I keep pawns on c3, d4 and e4 and a half-open b-file for my rook.",
            "Black puts the bishop on the long diagonal to attack my centre, especially d4 and c3.",
        ],
    ),
    // W21
    x(
        "1.d4 Nf6 2.c4 c5 3.d5 b5 4.cxb5 a6 5.bxa6 Bxa6 6.Nc3 d6",
        &[
            "Black offers the Benko Gambit: a pawn for open files and long-term pressure on the queenside.",
            "I accept the gambit pawn; Black's compensation is real, so I will develop soundly and be ready to give material back.",
            "Black attacks the b5 pawn and opens the a-file.",
            "I take the second pawn: Black's rooks gain open files, but I stay a pawn up and develop carefully.",
            "Black recaptures with the bishop, eyeing f1 and e2 and making my kingside development awkward.",
            "I develop the knight to guard e4 and d5, preparing e4 and Nf3.",
            "Black prepares ...g6 and ...Bg7 with compensation along the half-open a and b files.",
        ],
    ),
    // W22
    x(
        "1.d4 Nf6 2.c4 c5 3.d5 e5 4.Nc3 d6 5.e4 Be7 6.Nf3 O-O",
        &[
            "Black plays the Czech Benoni: ...e5 closes the centre and gives up the d5 square.",
            "I develop my knight to cover d5 and e4.",
            "Black supports the e5 pawn and opens the bishop on c8.",
            "I take the full pawn centre; the structure is locked and I keep my space advantage.",
            "Black develops the bishop and prepares to castle.",
            "I develop my king's knight, adding control of e5 and g5, and prepare Be2 and castling.",
            "Black castles to safety and prepares ...Ne8 and a later ...f5 break.",
        ],
    ),
    // W23
    x(
        "1.d4 Nf6 2.c4 d6 3.Nc3 Nbd7 4.e4 e5 5.Nf3 Be7 6.Be2",
        &[
            "Black plays a flexible ...d6, heading for a King's Indian or Old Indian set-up with ...e5.",
            "I develop the knight to control e4 and d5.",
            "Black prepares ...e5 and keeps the c8 bishop's diagonal open.",
            "I take the centre with e4, supported by my knight on c3.",
            "Black strikes in the centre.",
            "I develop and attack the e5 pawn.",
            "Black develops the bishop and prepares to castle.",
            "I develop my bishop and prepare to castle, keeping a solid centre.",
        ],
    ),
    // W24
    x(
        "1.d4 d5 2.c4 Nf6 3.cxd5 Nxd5 4.Nf3 Bf5 5.Nbd2",
        &[
            "Black develops the knight first and plans to recapture on d5 with it.",
            "I take on d5: this removes Black's central pawn and gives me the larger share of the centre.",
            "Black recaptures with the knight.",
            "I develop and control d4 and e5, keeping Nc3 and e3 options open.",
            "Black develops the bishop outside the pawn chain.",
            "I develop the knight to d2: it supports an e4 break and keeps the c3 square free for later.",
        ],
    ),
    // W25
    x(
        "1.d4 d5 2.c4 dxc4 3.Nf3 b5 4.a4 c6 5.e3 e6 6.b3",
        &[
            "Black tries to keep the extra pawn with ...b5.",
            "I attack the b5 pawn at once: if Black cannot hold it, I win back c4 under good conditions.",
            "Black supports the b5 pawn with ...c6.",
            "I support d4 and open the diagonal for my king's bishop.",
            "Black solidifies the centre and opens the bishop on f8.",
            "I attack the pawn on c4 with b3 to undermine Black's grip on the queenside.",
        ],
    ),
    // W26
    x(
        "1.d4 d5 2.c4 dxc4 3.Nf3 e6 4.e3 Nf6 5.Bxc4 c5 6.O-O",
        &[
            "Black plays a solid ...e6 to free the f8 bishop and prepare ...c5.",
            "I support d4 and open the diagonal for my bishop to take back on c4.",
            "Black develops the knight; the position now transposes to the main Queen's Gambit Accepted line.",
        ],
    ),
    // W27
    x(
        "1.d4 d5 2.c4 e6 3.Nc3 c5 4.cxd5 exd5 5.Nf3 Nc6 6.g3",
        &[
            "Black strikes at the d4 pawn at once, heading for a Tarrasch-style position.",
            "I take on d5 to clarify the centre and make Black recapture.",
            "Black recaptures, keeping pawns on c5 and d5 side by side.",
            "I develop and support my d4 pawn, which Black's c5 pawn attacks.",
            "Black adds a second attacker on d4.",
            "I prepare Bg2, where the bishop will pressure Black's d5 pawn.",
        ],
    ),
    // W28
    x(
        "1.d4 d5 2.c4 e6 3.Nc3 c6 4.Nf3 Nf6 5.e3 Nbd7 6.Bd3",
        &[
            "Black plays ...c6 as well: it supports d5 with both pawns, a Semi-Slav set-up.",
            "I develop and control e5, keeping my options open.",
            "Black develops the knight, reaching the Semi-Slav; my plan is the same as in my other Slav lines: e3 and Bd3.",
        ],
    ),
    // W29
    x(
        "1.d4 d5 2.c4 c5 3.cxd5 Qxd5 4.Nf3 cxd4 5.Nc3 Qa5 6.Nxd4",
        &[
            "Black recaptures with the queen, which comes out early and can be hit with tempo.",
            "I develop a piece and prepare Nc3, which will attack the queen on d5.",
            "Black takes on d4, opening the c-file and relieving the pressure on c5.",
            "I develop with tempo: the knight attacks the queen on d5.",
            "The queen moves away and pins my c3 knight to my king.",
            "I win back the d4 pawn with my centralised knight.",
        ],
    ),
    // W30
    x(
        "1.d4 d6 2.c4 e5 3.Nf3 e4 4.Ng5 f5 5.Nc3",
        &[
            "Black plays ...d6, preparing ...e5 with an Old Indian type of centre.",
            "I take space on the queenside and keep my usual Queen's Gambit pawn structure.",
            "Black strikes in the centre; if I take, the position opens quickly.",
            "I develop with an attack on e5, so Black must decide what to do with the pawn.",
            "Black pushes the pawn to attack my knight; the pawn can become a target.",
            "I attack the e4 pawn with the knight and force Black to defend it.",
            "Black defends e4 with ...f5, which loosens the kingside.",
            "I add a second attacker on e4: Nxe4 becomes a threat.",
        ],
    ),
    // W31
    x(
        "1.d4 c6 2.c4 d5 3.Nf3 Nf6 4.Nc3 e6 5.e3 Nbd7 6.Bd3",
        &[
            "Black plays the Slav move first: ...c6 prepares ...d5.",
            "I take central space with c4, keeping my usual Queen's Gambit structure.",
            "Black completes the Slav set-up with ...d5, transposing to the Slav lines I already know.",
        ],
    ),
    // W32
    x(
        "1.d4 b6 2.c4 Bb7 3.Nc3 e6 4.e4 Bb4 5.Bd3",
        &[
            "Black fianchettoes the queen's bishop, preparing to pressure e4.",
            "I take central space with the c-pawn.",
            "The bishop eyes e4 and the long diagonal.",
            "I develop my knight to control e4 and d5.",
            "Black prepares ...Bb4 and opens the f8 bishop.",
            "I build a full pawn centre, supported by my knight and soon my bishop.",
            "Black pins my c3 knight to the king, which weakens my control of e4.",
            "I defend the e4 pawn with the bishop, so it does not depend on the pinned knight.",
        ],
    ),
    // W33
    x(
        "1.d4 e6 2.c4 Bb4+ 3.Bd2 Bxd2+ 4.Qxd2 Nf6 5.Nc3",
        &[
            "Black checks at once, aiming for a Bogo-Indian type of set-up.",
            "I block with the bishop so that a trade does not double my pawns.",
            "Black trades bishops.",
            "I recapture with the queen and keep my pawn structure intact.",
            "Black develops the knight and controls e4.",
            "I develop my knight to its best square and prepare e4 or Nf3.",
        ],
    ),
    // W34
    x(
        "1.d4 e6 2.c4 f5 3.Nc3 Nf6 4.g3 d5 5.Bg2 c6 6.Nf3",
        &[
            "Black plays the Dutch with ...f5, taking control of e4 with the f-pawn.",
            "I develop my knight to control e4 and d5.",
            "Black adds control of e4 with the knight.",
            "Black plays ...d5, heading for the Stonewall set-up with pawns on d5, e6 and f5.",
            "I complete the fianchetto: my bishop pressures the long diagonal and d5.",
            "Black completes the Stonewall: the c8 bishop is hemmed in and e5 is a hole.",
            "I develop my king's knight toward e5, the weak square in Black's Stonewall, before castling.",
        ],
    ),
    // W35
    x(
        "1.d4 f5 2.c4 Nf6 3.Nc3 g6 4.g3 Bg7 5.Bg2 O-O 6.Nf3 d6 7.O-O",
        &[
            "Black chooses the Leningrad Dutch: a fianchetto behind the f5 pawn.",
            "I prepare Bg2 to pressure the long diagonal and the centre.",
            "Black puts the bishop on the long diagonal against my centre.",
            "I develop my bishop and prepare to castle.",
            "Black castles and prepares ...d6 and ...Qe8.",
            "I develop my last minor piece and control e5 and d4.",
            "Black supports the ...e5 break and prepares ...Qe8.",
            "I castle: my king is safe and my rooks can join the centre.",
        ],
    ),
    // W36
    x(
        "1.d4 f5 2.c4 Nf6 3.Nc3 e6 4.g3 d5 5.Bg2 c6 6.Nf3 Bd6 7.O-O",
        &[
            "Black develops the bishop to d6, strengthening control of e5 and aiming at my kingside.",
            "I castle to bring my king to safety before I challenge the centre.",
        ],
    ),
    // W37
    x(
        "1.d4 Nf6 2.c4 Nc6 3.Nc3 e5 4.d5 Ne7 5.e4 Ng6 6.Nf3",
        &[
            "Black plays the offbeat Black Knights' Tango (...Nc6), hitting d4 and inviting me to push.",
            "I develop my knight and keep a solid centre.",
            "Black strikes at the d4 pawn.",
            "I push to d5, attacking the knight on c6 and gaining space.",
            "The knight retreats and heads for g6.",
            "I build a full pawn centre with c4, d5 and e4.",
            "Black re-routes the knight to g6, eyeing f4 and h4.",
            "I develop my king's knight and attack the e5 pawn.",
        ],
    ),
    // W38
    x(
        "1.d4 d5 2.c4 c6 3.Nf3 Nf6 4.Nc3 a6 5.e3 b5 6.b3",
        &[
            "Black plays the Chebanenko Slav: ...a6 prepares ...b5 so that ...dxc4 can be held.",
            "I keep my pieces compact: e3 supports d4 and prepares Bd3.",
            "Black expands on the queenside and hits the c4 pawn.",
            "I support the c4 pawn with b3 so my centre stays solid.",
        ],
    ),
    // W39
    x(
        "1.d4 d5 2.c4 e6 3.Nc3 Be7 4.cxd5 exd5 5.Bf4 c6 6.e3",
        &[
            "Black prepares to castle and keeps the structure flexible.",
            "I clarify the centre with the exchange on d5.",
            "Black recaptures toward the centre.",
            "I develop the bishop outside the pawn chain before playing e3.",
            "Black supports d5 and keeps the position solid.",
            "I support d4 and open the diagonal for my king's bishop.",
        ],
    ),
    // W40
    x(
        "1.d4 Nf6 2.c4 g6 3.Nc3 Bg7 4.e4 d6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.Ne1",
        &[
            "Black strikes in the centre with the main King's Indian break.",
            "I castle to bring my king to safety before the centre tension is resolved.",
            "Black adds a second attacker on d4.",
            "I close the centre with d5, attacking the knight and gaining space.",
            "The knight retreats; Black will aim for ...f5 and kingside play.",
            "I free the f-pawn, ready to meet ...f5 with f3, and head for d3 with the knight.",
        ],
    ),
    // W41
    x(
        "1.d4 Nf6 2.c4 g6 3.Nc3 Bg7 4.e4 d6 5.Nf3 O-O 6.Be2 c5 7.O-O cxd4 8.Nxd4 Nc6 9.Be3",
        &[
            "Black challenges d4 from the side.",
            "I castle and let Black decide: if ...cxd4 I recapture with a knight and keep my e4 pawn strong.",
            "Black takes on d4, opening the c-file and the long diagonal for the g7 bishop.",
            "I recapture with the knight, so my pieces stay active and my e4 pawn is untouched.",
            "Black attacks my centralised knight.",
            "I develop the bishop and add a protector to the d4 knight.",
        ],
    ),
    // W42
    x(
        "1.d4 c5 2.d5 d6 3.c4 g6 4.Nc3 Bg7 5.e4",
        &[
            "Black plays the Old Benoni set-up with ...d6, supporting ...e5.",
            "I take the c4 square to complete my pawn wedge.",
            "Black prepares to fianchetto the bishop.",
            "I develop my knight to support e4.",
            "The bishop eyes the long diagonal and my queenside.",
            "I occupy the centre with c4, d5 and e4: a big space advantage.",
        ],
    ),
];
