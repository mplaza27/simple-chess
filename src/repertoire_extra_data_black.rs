//! Expanded Black lines (see `repertoire_extra.rs`). Texts only for moves not already in the tree.

use crate::repertoire_extra::{x, ExtraLine};

pub const BLACK_EXTRA: &[ExtraLine] = &[
    // B27
    x(
        "1.e4 g6 2.d4 Bg7 3.e5 d6 4.f4 dxe5 5.fxe5 c5",
        &[
            "White pushes e5 at once, gaining space and trying to cramp my pieces.",
            "I attack the e5 pawn right away: it must be supported or traded, and I open the g7 bishop's diagonal.",
            "White supports e5 with the f-pawn and builds a big pawn centre.",
            "I take the pawn: the exchange opens the d-file and leaves White with a pawn on e5.",
            "White recaptures with the f-pawn, keeping a pawn on e5 but loosening the king's side.",
            "I attack the d4 pawn, the base of White's centre; my bishop already pressures e5.",
        ],
    ),
    // B28
    x(
        "1.e4 g6 2.d4 Bg7 3.d5 c6 4.c4 cxd5 5.cxd5 d6",
        &[
            "White gains space with d5 and stops ...Nf6 from using the d5 square.",
            "I challenge the d5 pawn at once so White's space does not become a clamp.",
            "White supports d5 with the c-pawn and builds a big pawn centre.",
            "I trade on d5 to open the c-file for my rook and weaken White's grip on the centre.",
            "White recaptures and keeps a space-gaining pawn on d5.",
            "I stop e5, open the c8 bishop and prepare ...Nf6.",
        ],
    ),
    // B29
    x(
        "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.h4 Nf6 5.Be2 h5",
        &[
            "White starts a kingside pawn push: h5 would open the h-file against my king.",
            "I develop the knight and attack the e4 pawn before dealing with the h-pawn.",
            "White develops and ignores the h-pawn for the moment.",
            "I stop h4-h5 and keep the h-file closed; the h5 pawn is protected by my knight.",
        ],
    ),
    // B30
    x(
        "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Bg5 c6 5.Qd2 b5",
        &[
            "White develops the bishop to g5, preparing Qd2 and Bh6 to trade off my g7 bishop.",
            "I prepare ...b5 and ...Qb6 with queenside play, and take the b5 square away from White's knight.",
            "White prepares Bh6 to trade off my dark-squared bishop.",
            "I start my queenside play: ...b5-b4 will chase the c3 knight.",
        ],
    ),
    // B31
    x(
        "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Bf4 Nf6 5.Qd2 O-O",
        &[
            "White develops the bishop outside the pawn chain, eyeing d6 and c7.",
            "I develop my knight and attack the e4 pawn.",
            "White prepares Bh6 to trade my g7 bishop.",
            "I castle to bring my king to safety and connect my rooks; if White trades on h6, I recapture and my king is still covered.",
        ],
    ),
    // B32
    x(
        "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.e5 dxe5 5.dxe5 Qxd1+ 6.Nxd1",
        &[
            "White pushes e5, opening the d-file and heading for a queen trade.",
            "I take the pawn.",
            "White recaptures; the queens now face each other on the d-file.",
            "I trade queens with check: my g7 bishop already attacks the loose e5 pawn.",
            "White recaptures with the knight, but the e5 pawn is no longer protected.",
        ],
    ),
    // B33
    x(
        "1.e4 g6 2.d4 Bg7 3.c3 d6 4.Nf3 Nf6 5.e5 dxe5 6.Nxe5 O-O",
        &[
            "White pushes e5 to attack my knight and gain space.",
            "The knight is attacked, so I take the pawn that attacks it.",
            "White recaptures with the knight, which is centralised, and keeps d4 and c3 intact.",
            "I castle to bring my king to safety and plan ...Nc6 to challenge the knight on e5.",
        ],
    ),
    // B34
    x(
        "1.e4 g6 2.d4 Bg7 3.Bc4 d6 4.Nf3 Nf6 5.Qe2 O-O",
        &[
            "White develops the bishop to attack f7 and aim at the centre.",
            "I play my usual ...d6: it controls e5, opens the c8 bishop and keeps the structure solid.",
            "White develops the knight and supports the e4 pawn.",
            "White protects the bishop and the e4 pawn.",
            "I castle to bring my king to safety.",
        ],
    ),
    // B35
    x(
        "1.e4 g6 2.d4 Bg7 3.h4 h5 4.Nc3 d6 5.Be3 Nf6",
        &[
            "White starts an early h-pawn push to attack my kingside.",
            "I stop the h-pawn with ...h5, keeping the h-file closed.",
            "White develops a knight and keeps building the centre.",
            "I solidify the centre and prepare ...Nf6; ...d6 keeps e5 under control.",
            "White develops the bishop, preparing Qd2 and long castling.",
            "I develop the knight and attack e4; the h5 pawn is protected by the knight.",
        ],
    ),
    // B36
    x(
        "1.e4 g6 2.Bc4 Bg7 3.Qf3 e6 4.Ne2 Ne7 5.O-O O-O",
        &[
            "White brings the queen out early to f3, aiming it and the bishop at f7.",
            "I shut the diagonal of the c4 bishop and protect f7 with a pawn.",
            "White develops the knight and prepares to castle.",
            "I develop the knight without blocking the g7 bishop; it covers d5 and c6.",
            "White castles.",
            "I castle too: my position is solid and I can follow with ...d5 or ...c5.",
        ],
    ),
    // B37
    x(
        "1.e4 g6 2.Nc3 Bg7 3.d4 d6 4.Nf3 Nf6 5.Be2 O-O 6.O-O c6",
        &[
            "White develops first and keeps the choice between d4, f4 and other set-ups.",
            "I put my bishop on its long diagonal against the centre.",
            "White takes the centre, heading for the Classical lines.",
        ],
    ),
    // B38
    x(
        "1.d4 g6 2.Nc3 Bg7 3.Bf4 d6 4.e4 Nf6 5.Qd2 O-O",
        &[
            "White develops the knight first; this can transpose to e4 set-ups later.",
            "I put my bishop on the long diagonal as usual.",
            "White develops the bishop outside the pawn chain, eyeing d6.",
            "I control e5 and prepare ...Nf6.",
            "White builds the pawn centre; this transposes to the lines against 4.Bf4 that I already know.",
        ],
    ),
    // B39
    x(
        "1.d4 g6 2.e4 Bg7 3.d5 c6 4.c4 cxd5 5.cxd5 d6",
        &[
        ],
    ),
    // B40
    x(
        "1.d4 g6 2.e4 Bg7 3.e5 d6 4.f4 dxe5 5.fxe5 c5",
        &[
        ],
    ),
    // B41
    x(
        "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.f3 O-O 6.Be3 e5",
        &[
            "White supports e4 with f3 (the Samisch set-up) and prepares Be3, Qd2 and long castling.",
            "I castle to bring my king to safety and prepare ...e5 or ...c5.",
            "White develops the bishop and prepares Qd2 and a kingside pawn storm.",
            "I challenge White's centre with ...e5 to claim space and stop White's pieces from getting a free hand.",
        ],
    ),
    // B42
    x(
        "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.f4 O-O 6.Nf3 c5",
        &[
            "White plays the Four Pawns Attack: c4, d4, e4 and f4 make a huge centre but leave weaknesses.",
            "I castle and prepare to attack the big centre with ...c5 and ...Nc6.",
            "White develops the king's knight, protecting d4 and e5.",
            "I attack the d4 pawn: the centre is White's strength, so I strike at its base.",
        ],
    ),
    // B43
    x(
        "1.d4 g6 2.c4 Bg7 3.Nf3 d6 4.g3 Nf6 5.Bg2 O-O 6.O-O Nc6",
        &[
            "White develops the knight and keeps Nc3 and g3 options open.",
            "White prepares a fianchetto so that the bishop will face mine on the long diagonal.",
            "I develop the knight and prepare to castle; it also controls e4 and d5.",
            "White completes the fianchetto.",
            "I castle to bring my king to safety.",
            "White castles too.",
            "I develop my knight to pressure d4 and prepare ...e5.",
        ],
    ),
    // B44
    x(
        "1.d4 g6 2.Bf4 Bg7 3.e3 d6 4.Nf3 Nd7 5.h3 e5 6.Bh2 Nh6",
        &[
            "White plays h3 to give the f4 bishop a retreat on h2 and to control g4.",
            "I attack the f4 bishop and challenge d4: the fight for the centre starts.",
            "White retreats the bishop to h2, keeping it on the diagonal.",
            "I route the knight via h6 toward f5, where it eyes d4 and e3.",
        ],
    ),
    // B45
    x(
        "1.d4 g6 2.Bf4 Bg7 3.e3 d6 4.Nf3 Nd7 5.Bc4 Ngf6 6.O-O O-O",
        &[
            "White develops the bishop to attack f7.",
            "I develop the knight to its natural square; f7 is protected by my king.",
            "White castles.",
            "I castle, completing my kingside development.",
        ],
    ),
    // B46
    x(
        "1.b3 g6 2.Bb2 Nf6 3.e3 Bg7 4.Nf3 O-O 5.Be2 d6",
        &[
            "White fianchettoes the queen's bishop to pressure the long diagonal.",
            "I start my Modern set-up: the bishop will contest the long diagonal.",
            "White puts the bishop on the long diagonal aimed at my kingside.",
            "I develop my knight and control e4 and d5.",
            "White solidifies and prepares to develop the kingside bishop.",
            "My bishop contests the long diagonal against White's bishop on b2.",
            "White develops the king's knight.",
            "I castle to bring my king to safety.",
            "White develops the bishop and prepares to castle.",
            "I control e5 and complete my set-up; a later ...e5 fits well here.",
        ],
    ),
    // B47
    x(
        "1.f4 g6 2.Nf3 Bg7 3.e3 d6 4.Be2 Nf6 5.O-O O-O",
        &[
            "White plays the Bird Opening: the f-pawn takes control of e5.",
            "I stay with my Modern set-up: fianchetto and aim at the long diagonal.",
            "White develops the knight.",
            "My bishop takes the long diagonal.",
            "White opens the bishop and builds a solid pawn structure.",
            "I prepare ...e5 and ...Nf6, claiming the centre that White left.",
            "White develops the bishop to castle.",
            "I develop the knight and control e4 and d5.",
            "White castles.",
            "I castle, completing development before I take the centre.",
        ],
    ),
    // B48
    x(
        "1.g3 g6 2.Bg2 Bg7 3.Nf3 d6 4.O-O e5 5.d3 f5",
        &[
            "White fianchettoes the king's bishop first, a flexible set-up.",
            "I mirror White with a king's fianchetto of my own.",
            "White develops the bishop on the long diagonal.",
            "My bishop takes the same diagonal.",
            "White develops the knight; this may transpose to the Reti lines.",
        ],
    ),
    // B49
    x(
        "1.d4 g6 2.Nf3 Bg7 3.Bf4 d6 4.e3 Nd7 5.h3 e5 6.Bh2 Nh6",
        &[
            "White develops the bishop outside the pawn chain, a London-style set-up.",
            "I control e5 and keep a flexible set-up, ready to meet the bishop with ...Nd7 and ...e5.",
            "White solidifies the position of the bishop and prepares Be2 or h3.",
        ],
    ),
    // B50
    x(
        "1.d4 g6 2.Nf3 Bg7 3.Bg5 d6 4.e3 Nf6 5.Nbd2 O-O 6.Be2 Nbd7",
        &[
            "White develops the bishop to g5, hoping to trade it for a knight or pin the f6 square.",
            "I keep a solid set-up: ...d6 controls e5 and prepares ...Nf6.",
            "White supports d4 and opens the king's bishop.",
            "I develop the knight; if White trades on f6, I recapture with the bishop and keep a healthy position.",
            "White develops the second knight, preparing e4.",
            "I castle to bring my king to safety.",
            "White develops the bishop and prepares to castle.",
            "I develop my last minor piece and prepare ...e5.",
        ],
    ),
    // B51
    x(
        "1.d4 g6 2.Nf3 Bg7 3.e3 d6 4.Bd3 Nd7 5.O-O e5",
        &[
            "White plays a solid set-up with e3 and Bd3.",
            "I control e5 and prepare ...Nd7 and ...e5.",
            "White develops the bishop to d3, aimed at my kingside.",
            "I develop the knight so that ...e5 is supported.",
            "White castles.",
            "I strike the centre with ...e5 now that my knight and bishop support it.",
        ],
    ),
    // B52
    x(
        "1.d4 g6 2.Nf3 Bg7 3.g3 d6 4.Bg2 Nf6 5.O-O O-O 6.c4 Nc6",
        &[
            "White fianchettoes the king's bishop (a Reti or King's Indian Attack set-up).",
            "I control e5 and keep my compact Modern set-up.",
            "White develops the bishop on the long diagonal.",
            "I develop the knight, controlling e4 and d5.",
            "White castles.",
            "I castle too.",
            "White takes space on the queenside; this transposes to a line I already know.",
        ],
    ),
    // B53
    x(
        "1.e4 g6 2.f4 Bg7 3.Nf3 d6 4.d4 Nf6 5.Bd3 O-O",
        &[
            "White plays f4 at once: a big pawn centre with e4 and f4.",
            "I develop my bishop on the long diagonal.",
            "White develops the knight.",
            "I control e5 and prepare ...Nf6.",
            "White completes the centre with d4, like an Austrian Attack without the knight on c3.",
        ],
    ),
    // B54
    x(
        "1.e4 g6 2.h4 h5 3.d4 Bg7 4.Nc3 d6 5.Be3 Nf6",
        &[
            "White starts the h-pawn push at move 2.",
            "I stop the h-pawn with ...h5, keeping the h-file closed.",
            "White builds the centre.",
            "I develop my bishop on the long diagonal.",
        ],
    ),
    // B55
    x(
        "1.e4 g6 2.c3 Bg7 3.d4 d6 4.Nf3 Nf6 5.Bd3 O-O",
        &[
            "White prepares d4 with a solid c3/d4/e4 set-up.",
            "I develop my bishop on the long diagonal.",
            "White takes the centre.",
        ],
    ),
    // B56
    x(
        "1.e4 g6 2.d3 Bg7 3.Nf3 d6 4.g3 e5 5.Bg2 Ne7 6.O-O O-O",
        &[
            "White plays a King's Indian Attack set-up: d3, g3, Bg2, Nf3 and castling.",
            "I develop my bishop on the long diagonal.",
            "White develops the knight.",
            "I control e5.",
            "White prepares the fianchetto.",
            "I build my own centre with ...e5, which fits well against a slow set-up.",
            "White develops the bishop on the long diagonal.",
            "I develop the knight to e7 so that the f-pawn stays free and the knight can go to c6 or g6.",
            "White castles.",
            "I castle to bring my king to safety.",
        ],
    ),
    // B57
    x(
        "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.f3 a6 5.Be3 Nd7 6.Qd2 b5",
        &[
            "White supports e4 with f3 and prepares Be3, Qd2 and long castling (the Samisch set-up).",
            "I prepare ...b5, a queenside advance that suits White's long-castling plan.",
            "White develops the bishop and prepares Qd2.",
            "I develop the knight toward the centre; it supports ...e5 and ...c5.",
            "White connects and prepares to castle long.",
            "I gain queenside space and start my counterplay against White's king.",
        ],
    ),
    // B58
    x(
        "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.Bc4 O-O 6.O-O c6",
        &[
            "White develops the bishop to attack f7.",
            "I castle to bring my king to safety.",
            "White castles too.",
            "I prepare ...b5 to hit the bishop and gain queenside space, and ...Nbd7 and ...e5.",
        ],
    ),
    // B59
    x(
        "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.h3 O-O 6.Be3 c6",
        &[
            "White plays h3 to take g4 away from my pieces.",
            "I castle to bring my king to safety.",
            "White develops the bishop and prepares Qd2 and long castling.",
            "I prepare ...b5 and ...Nbd7; the c6 pawn also supports ...d5 ideas.",
        ],
    ),
    // B60
    x(
        "1.e4 g6 2.d4 Bg7 3.Nc3 d6 4.Nf3 Nf6 5.Bg5 O-O 6.Qd2 c6",
        &[
            "White pins my knight on f6 to the queen and may trade it for my bishop's partner.",
            "I castle; if White trades on f6, I recapture with the bishop and keep a good position.",
            "White prepares Bh6 to trade off my g7 bishop.",
            "I prepare ...b5 and ...Nbd7 with queenside counterplay.",
        ],
    ),
    // B61
    x(
        "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.Ne1 Nd7",
        &[
            "White closes the centre with d5, attacking my knight and gaining space.",
            "I retreat the knight to e7; it supports ...f5, my main kingside plan.",
            "White rearranges the knight to prepare f3 and Nd3, and queenside play with c5.",
            "I move the knight off f6 so that my f-pawn can advance: ...f5 is my main plan.",
        ],
    ),
    // B62
    x(
        "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.Be3 Re8 9.d5 Nd4",
        &[
            "White develops the bishop to support d4 and keep the centre.",
            "I place the rook on the e-file against the e4 pawn, which supports the ...exd4 break.",
            "White closes the centre with d5, attacking my knight on c6.",
            "I jump into d4: White has no c-pawn or e-pawn left to attack the knight, so it can only be traded off.",
        ],
    ),
    // B63
    x(
        "1.d4 g6 2.c4 Bg7 3.Nc3 d6 4.e4 Nf6 5.Nf3 O-O 6.Be2 e5 7.O-O Nc6 8.d5 Ne7 9.b4 Nh5",
        &[
            "White starts queenside play with b4 while my pieces turn to the kingside.",
            "I swing the knight toward f4 and clear f6 for my f-pawn: the usual kingside counterplay.",
        ],
    ),
];
