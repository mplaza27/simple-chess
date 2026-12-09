//! # game.rs — Chess Logic Layer
//!
//! This module is the "brain" of the app. It knows everything about chess rules
//! but nothing about the UI. That separation is intentional: if you ever want to
//! add a CLI, a network mode, or tests, you can reuse this file unchanged.
//!
//! ## Key Rust concept: modules
//! A `mod` is just a namespace. Files named `game.rs` are automatically treated
//! as a module called `game` when you declare `pub mod game;` in `lib.rs`.
//!
//! ## Key Rust concept: `//!` vs `///`
//! `//!` documents the *containing* item (this whole file/module).
//! `///` documents the *next* item (a function, struct, etc.).
//! Both render in `cargo doc`.

// ── Imports (called "use" in Rust) ────────────────────────────────────────
//
// `use` brings names into scope so you don't have to write the full path
// every time. Think of it like Python's `from shakmaty import Chess, Color`.
//
// `shakmaty` is an external crate (Rust's word for "library") that handles
// all the complex chess rules for us: legal move generation, check detection, etc.
use shakmaty::{Chess, Color, EnPassantMode, Move, Position, Role, Square};
use shakmaty::fen::Fen;
use shakmaty::san::San;

// ── Re-exports ─────────────────────────────────────────────────────────────
//
// `pub use` means "import AND re-export". Code in `board.rs` can now write
//   `use crate::game::PieceColor;`
// instead of reaching into shakmaty directly. This gives us a stable internal
// API even if we swap out the chess library someday.
//
// The `as` keyword renames on import, like Python's `import X as Y`.
pub use shakmaty::{Color as PieceColor, Role as PieceRole, Square as ChessSquare};

// ── Outcome ────────────────────────────────────────────────────────────────

/// Describes how a game has ended (or whether it is still going).
///
/// ## Key Rust concept: `enum`
/// Unlike enums in many languages, Rust enums can carry *data*. Each variant
/// is its own shape:
///   - `Checkmate` carries a `winner` field (a `Color` value).
///   - `Stalemate` and `InProgress` carry no data at all.
///
/// This pattern (called a "sum type" or "tagged union") is one of Rust's
/// most powerful features for representing state clearly.
///
/// ## Key Rust concept: `#[derive(...)]`
/// This attribute auto-generates trait implementations for us:
/// - `Clone`  → lets you call `.clone()` to make a copy of the value.
/// - `Debug`  → lets you print it with `{:?}` for debugging.
/// - `PartialEq` → lets you compare two values with `==`.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// The game ended in checkmate. The `winner` field tells us which side won.
    Checkmate { winner: Color },
    /// Neither side has legal moves, but the king is not in check. It's a draw.
    Stalemate,
    /// The game is still being played.
    InProgress,
}

// ── TrainingMode ───────────────────────────────────────────────────────────

/// Training mode for opening practice.
///
/// - `Drill`: Only the exact book move is accepted. Wrong moves are rejected,
///   the board stays unchanged, and progressive hints/highlights guide the user.
/// - `Practice`: Any legal move is accepted. Deviations are applied and post-move
///   feedback is given ("You left the book at move N: book was Y").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainingMode {
    Drill,
    Practice,
}

impl Default for TrainingMode {
    fn default() -> Self {
        Self::Drill
    }
}

// ── MoveRecord ─────────────────────────────────────────────────────────────

/// Represents a move played during the game for move list display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveRecord {
    pub from: Square,
    pub to: Square,
    pub san: String,
    pub is_book: bool,
}

/// Groups a flat move history into `(move number, White's move, Black's reply)` rows.
///
/// The history always starts from the initial position, so index 0 is White's
/// first move. The last row has `None` for Black while Black has not replied yet.
pub fn pair_moves(moves: &[MoveRecord]) -> Vec<(usize, &MoveRecord, Option<&MoveRecord>)> {
    moves
        .chunks(2)
        .enumerate()
        .map(|(i, pair)| (i + 1, &pair[0], pair.get(1)))
        .collect()
}

// ── BookEnd ────────────────────────────────────────────────────────────────

/// Full-move number (1-based) of the ply that is about to be played, given the
/// number of plies already played from the initial position.
///
/// Plies 0 and 1 are move 1 (White's and Black's), plies 2 and 3 are move 2, etc.
pub fn fullmove_number(plies_played: usize) -> usize {
    plies_played / 2 + 1
}

/// Why learning stopped. There is no computer reply and no engine after either
/// of these: the UI shows an end-state panel instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BookEnd {
    /// Every move of the book line has been played.
    LineComplete,
    /// The human played a non-book move (Practice mode) at full move `move_num`.
    LeftBook { move_num: usize, book_san: String },
}

impl BookEnd {
    /// Headline shown in the end-state panel.
    pub fn title(&self) -> String {
        match self {
            BookEnd::LineComplete => "Book line complete".into(),
            BookEnd::LeftBook { move_num, book_san } => {
                format!("You left the book at move {move_num} (book was {book_san})")
            }
        }
    }
}

/// Decides whether learning has ended.
///
/// - `left_book`: `Some((move_num, book_san))` once the human deviated.
/// - `idx`: opening moves applied so far; `total`: length of the book line.
///
/// Leaving the book wins over line completion. `total == 0` (no opening) never ends.
pub fn book_end(left_book: Option<(usize, String)>, idx: usize, total: usize) -> Option<BookEnd> {
    if let Some((move_num, book_san)) = left_book {
        Some(BookEnd::LeftBook { move_num, book_san })
    } else if total > 0 && idx >= total {
        Some(BookEnd::LineComplete)
    } else {
        None
    }
}

// ── GameState ──────────────────────────────────────────────────────────────

/// The entire state of a chess game, wrapped in a single struct.
///
/// Leptos will store one of these inside an `RwSignal` (a reactive cell).
/// Whenever the signal changes, the UI automatically re-renders.
///
/// ## Key Rust concept: `struct`
/// A struct groups related data together, like a class with only fields
/// (no methods yet — methods go in `impl` blocks below).
///
/// ## Key Rust concept: field visibility
/// `position` has no `pub` keyword, so it is *private*. Only code in this
/// file can read or write it directly. External code must go through our
/// methods. This is called *encapsulation*.
#[derive(Clone, Debug)]
pub struct GameState {
    position: Chess,
}

// ── Methods on GameState ───────────────────────────────────────────────────
//
// Key Rust concept: `impl`
// An `impl` block attaches methods to a type. Think of it like adding
// methods to a class, but written separately from the struct definition.
//
// Methods that take `&self` only *read* the struct (immutable borrow).
// Methods that take `&mut self` can also *modify* it (mutable borrow).
// Methods that take `self` (no `&`) consume/move the value entirely.
impl GameState {

    /// Creates a new game in the standard starting position.
    ///
    /// ## Key Rust concept: `Self`
    /// Inside an `impl` block, `Self` is a shorthand for the type being
    /// implemented — in this case, `GameState`. It makes renaming easier.
    ///
    /// `Chess::default()` returns shakmaty's built-in starting position.
    pub fn new() -> Self {
        Self {
            position: Chess::default(),
        }
    }

    /// Tries to create a `GameState` from a FEN string.
    ///
    /// FEN (Forsyth–Edwards Notation) is a standard text format for describing
    /// a chess position. Example for the start position:
    /// `"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"`
    ///
    /// ## Key Rust concept: `Option<T>`
    /// `Option<T>` is Rust's way of saying "this might not exist".
    /// - `Some(value)` means "it exists and here it is".
    /// - `None` means "it doesn't exist".
    /// There is no `null` in Rust — you always handle the missing case.
    ///
    /// ## Key Rust concept: the `?` operator
    /// Inside a function returning `Option`, `x?` means:
    /// "If `x` is `None`, return `None` from this function right now.
    ///  If `x` is `Some(v)`, unwrap it and give me `v`."
    /// It's a concise way to propagate "failure" without crashing.
    ///
    /// `.ok()` converts a `Result<T,E>` into `Option<T>`, turning any error
    /// into `None`.
    pub fn from_fen(fen: &str) -> Option<Self> {
        // Try to parse the FEN string. The `?` propagates failure.
        let fen: Fen = fen.parse().ok()?;
        // Try to turn it into a valid chess position.
        let position = fen.into_position(shakmaty::CastlingMode::Standard).ok()?;
        Some(Self { position })
    }

    /// Returns the current position as a FEN string.
    ///
    /// FEN is the standard text format for serializing a chess position.
    /// Used as the cache key for Lichess Explorer API lookups.
    pub fn to_fen(&self) -> String {
        Fen::from_position(&self.position, EnPassantMode::Legal).to_string()
    }

    /// Returns which side (White or Black) is currently to move.
    ///
    /// `&self` means we borrow the `GameState` without taking ownership.
    /// The caller keeps their `GameState` after this call.
    pub fn turn(&self) -> Color {
        self.position.turn()
    }

    /// Returns every legal move available from the current position.
    ///
    /// ## Key Rust concept: `Vec<T>`
    /// A `Vec` (vector) is a growable list — like Python's `list` or
    /// JavaScript's `Array`, but typed. `Vec<Move>` is a list of chess moves.
    ///
    /// `.into_iter()` turns the shakmaty collection into a standard Rust
    /// iterator. `.collect()` gathers iterator items back into a `Vec`.
    pub fn legal_moves(&self) -> Vec<Move> {
        self.position.legal_moves().into_iter().collect()
    }

    /// Returns only the legal moves that start on square `from`.
    ///
    /// ## Key Rust concept: iterator chaining
    /// Rust iterators are lazy — nothing runs until you call `.collect()`.
    /// You can chain adapters like `.filter()` and `.map()` to describe a
    /// pipeline, and they all run together in one pass. Very efficient.
    ///
    /// `.filter(|m| ...)` keeps only items where the closure returns `true`.
    /// `|m|` is a closure (anonymous function) that takes one argument `m`.
    pub fn legal_moves_from(&self, from: Square) -> Vec<Move> {
        self.legal_moves()
            .into_iter()
            // For each move `m`, keep it only if its origin matches `from`.
            // `m.from()` returns `Option<Square>` because some special moves
            // (like dropping a piece) have no origin square.
            .filter(|m| m.from() == Some(from))
            .collect()
    }

    /// Returns the destination squares of all legal moves from `from`.
    ///
    /// The board component calls this to know which squares to highlight
    /// with green dots when the player selects a piece.
    ///
    /// `.map(|m| m.to())` transforms each `Move` into its destination `Square`.
    pub fn reachable_squares(&self, from: Square) -> Vec<Square> {
        self.legal_moves_from(from)
            .into_iter()
            .map(|m| m.to())
            .collect()
    }

    /// Attempts to move a piece from `from` to `to`.
    ///
    /// Returns `true` if the move was legal and applied, `false` otherwise.
    /// Self-checks are automatically rejected because shakmaty only generates
    /// *legal* moves (moves that don't leave your king in check).
    ///
    /// ## Pawn promotion
    /// When a pawn reaches the last rank, chess rules require you to choose
    /// a piece to promote to. We automatically pick Queen (the strongest),
    /// which covers 99% of practical cases.
    ///
    /// ## Key Rust concept: `&mut self`
    /// This method *modifies* the game state (it changes whose turn it is,
    /// updates piece positions, etc.), so it needs `&mut self`.
    pub fn apply_move(&mut self, from: Square, to: Square) -> bool {
        // Collect all legal moves that go from `from` to `to`.
        // There can be more than one only for pawn promotion (you can promote
        // to queen, rook, bishop, or knight — all from the same squares).
        let candidates: Vec<Move> = self
            .legal_moves_from(from)
            .into_iter()
            .filter(|m| m.to() == to)
            .collect();

        // Key Rust concept: `let ... else`
        // This is called a "let-else" pattern. It tries to match the pattern
        // on the left (`Some(chosen)`). If it DOESN'T match (i.e., `candidates`
        // is empty so `.find()` returns `None`), the `else` block runs and we
        // return early with `false`. This avoids deeply nested `if let` chains.
        let Some(chosen) = candidates.into_iter().find(|m| {
            // Prefer queen promotion; accept anything else.
            // `match` in Rust works like `switch` but is exhaustive — the
            // compiler forces you to handle every possible case.
            match m {
                Move::Normal { promotion: Some(r), .. } => *r == Role::Queen,
                // `_` is a wildcard that matches anything not already handled.
                _ => true,
            }
        }) else {
            // No legal move found — the move is illegal.
            return false;
        };

        // We already verified legality, so `play_unchecked` is safe here.
        // It updates `self.position` in place (hence `&mut self` above).
        self.position.play_unchecked(chosen);
        true
    }

    /// Finds the legal move from `from` to `to`, if any (auto-promoting to Queen).
    pub fn find_move(&self, from: Square, to: Square) -> Option<Move> {
        let candidates: Vec<Move> = self
            .legal_moves_from(from)
            .into_iter()
            .filter(|m| m.to() == to)
            .collect();

        candidates.into_iter().find(|m| match m {
            Move::Normal { promotion: Some(r), .. } => *r == Role::Queen,
            _ => true,
        })
    }

    /// Converts a legal move from `from` to `to` into its Standard Algebraic Notation (SAN) string.
    pub fn move_to_san(&self, from: Square, to: Square) -> Option<String> {
        let m = self.find_move(from, to)?;
        let san = San::from_move(&self.position, m);
        Some(san.to_string())
    }

    /// Calculates total material value on the board for a given color.
    ///
    /// Values: Pawn=1, Knight=3, Bishop=3, Rook=5, Queen=9. King=0.
    pub fn material_value(&self, color: Color) -> i32 {
        self.all_pieces()
            .filter(|(_, c, _)| *c == color)
            .map(|(_, _, role)| role_value(role))
            .sum()
    }

    /// Material difference in favor of `color`.
    /// E.g. if White has 39 and Black has 36, White advantage is +3, Black is -3.
    pub fn material_advantage(&self, color: Color) -> i32 {
        let own = self.material_value(color);
        let opp = self.material_value(color.other());
        own - opp
    }

    /// Returns the pieces captured by `capturing_color` (i.e. lost by `capturing_color.other()`).
    ///
    /// Sorted descending by value: Queen, Rook, Bishop, Knight, Pawn.
    pub fn captured_pieces(&self, capturing_color: Color) -> Vec<Role> {
        let victim_color = capturing_color.other();
        let mut remaining_pawns = 0usize;
        let mut remaining_knights = 0usize;
        let mut remaining_bishops = 0usize;
        let mut remaining_rooks = 0usize;
        let mut remaining_queens = 0usize;

        for (_, color, role) in self.all_pieces() {
            if color == victim_color {
                match role {
                    Role::Pawn => remaining_pawns += 1,
                    Role::Knight => remaining_knights += 1,
                    Role::Bishop => remaining_bishops += 1,
                    Role::Rook => remaining_rooks += 1,
                    Role::Queen => remaining_queens += 1,
                    Role::King => {}
                }
            }
        }

        let mut captured = Vec::new();
        for _ in 0..1usize.saturating_sub(remaining_queens) {
            captured.push(Role::Queen);
        }
        for _ in 0..2usize.saturating_sub(remaining_rooks) {
            captured.push(Role::Rook);
        }
        for _ in 0..2usize.saturating_sub(remaining_bishops) {
            captured.push(Role::Bishop);
        }
        for _ in 0..2usize.saturating_sub(remaining_knights) {
            captured.push(Role::Knight);
        }
        for _ in 0..8usize.saturating_sub(remaining_pawns) {
            captured.push(Role::Pawn);
        }

        captured
    }

    /// Formats a list of move records into standard SAN move list notation.
    /// Example: "1. d4 d5  2. c4 e6  3. Nc3 Nf6"
    pub fn format_move_list(moves: &[MoveRecord]) -> String {
        pair_moves(moves)
            .into_iter()
            .map(|(num, white, black)| match black {
                Some(b) => format!("{num}. {} {}", white.san, b.san),
                None => format!("{num}. {}", white.san),
            })
            .collect::<Vec<_>>()
            .join("  ")
    }

    /// Returns the current game outcome.
    ///
    /// After every move the board component calls this to decide what to
    /// show in the status bar.
    pub fn outcome(&self) -> Outcome {
        if self.position.is_checkmate() {
            // The player whose turn it is has no legal moves AND is in check.
            // That means the *other* player just delivered checkmate.
            // `turn()` returns who moves NEXT, so the winner is the opposite.
            let winner = self.position.turn().other();
            Outcome::Checkmate { winner }
        } else if self.position.is_stalemate() {
            Outcome::Stalemate
        } else {
            Outcome::InProgress
        }
    }

    /// Returns `true` if the side to move is currently in check.
    pub fn is_in_check(&self) -> bool {
        self.position.is_check()
    }

    /// Returns the piece on `square`, or `None` if the square is empty.
    ///
    /// The return type `Option<(Color, Role)>` is a tuple inside an Option.
    /// A tuple in Rust is written `(A, B)` — it groups values of potentially
    /// different types, accessed by position: `.0`, `.1`, etc.
    pub fn piece_at(&self, square: Square) -> Option<(Color, Role)> {
        let board = self.position.board();
        // The `?` here: if `piece_at` returns `None` (empty square),
        // we immediately return `None` from our function too.
        let piece = board.piece_at(square)?;
        Some((piece.color, piece.role))
    }

    /// Returns an iterator over every piece on the board as `(square, color, role)`.
    ///
    /// ## Key Rust concept: `impl Trait` return types
    /// `impl Iterator<Item = ...>` means "some type that implements the Iterator
    /// trait" — we don't name the exact type (it's complex), we just promise
    /// it can be iterated. The `+ '_` lifetime annotation ties the iterator's
    /// lifetime to `&self` so it can't outlive the `GameState` it borrows from.
    pub fn all_pieces(&self) -> impl Iterator<Item = (Square, Color, Role)> + '_ {
        self.position
            .board()
            .iter()
            .map(|(sq, piece)| (sq, piece.color, piece.role))
    }
}

/// Standard piece value helper.
pub fn role_value(role: Role) -> i32 {
    match role {
        Role::Pawn => 1,
        Role::Knight => 3,
        Role::Bishop => 3,
        Role::Rook => 5,
        Role::Queen => 9,
        Role::King => 0,
    }
}

// ── Default trait implementation ───────────────────────────────────────────
//
// Key Rust concept: traits
// A `trait` is like an interface — a contract that says "this type can do X".
// `Default` means the type has a sensible zero-argument constructor.
// We delegate to `new()` so both `GameState::default()` and `GameState::new()`
// work identically. Leptos signals require `Default` on the stored type.
impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

// ── Unit tests ─────────────────────────────────────────────────────────────
//
// Key Rust concept: `#[cfg(test)]`
// This attribute tells the compiler to only compile this block when running
// `cargo test`. It never ends up in your final binary, keeping it lean.
//
// Tests live right next to the code they test — no separate test/ directory
// needed (though you can have one). This makes it easy to keep them in sync.
#[cfg(test)]
mod tests {
    // `use super::*` imports everything from the parent module (game.rs).
    // Think of it as "bring everything above into scope for this test module".
    use super::*;
    use shakmaty::Square;

    // Key Rust concept: `#[test]`
    // Any function marked `#[test]` is automatically discovered and run by
    // `cargo test`. If the function panics (via `assert!` failure), the test fails.

    /// A new game should have exactly 32 pieces (16 per side).
    #[test]
    fn new_game_has_32_pieces() {
        let g = GameState::new();
        // `count()` consumes the iterator and counts the items.
        assert_eq!(g.all_pieces().count(), 32);
    }

    /// Chess rules: White always moves first.
    #[test]
    fn white_moves_first() {
        let g = GameState::new();
        assert_eq!(g.turn(), Color::White);
    }

    /// In the starting position, White has exactly 20 legal moves:
    /// 16 pawn moves (each of 8 pawns can go 1 or 2 squares) and
    /// 4 knight moves (each of 2 knights has 2 destinations).
    #[test]
    fn white_has_20_opening_moves() {
        let g = GameState::new();
        assert_eq!(g.legal_moves().len(), 20);
    }

    /// The e2 pawn should be able to move to e3 (one square) and e4 (two squares).
    #[test]
    fn e2_pawn_can_reach_e3_and_e4() {
        let g = GameState::new();
        let e2 = Square::E2;
        let reachable = g.reachable_squares(e2);
        assert!(reachable.contains(&Square::E3));
        assert!(reachable.contains(&Square::E4));
        // Exactly 2 moves — not more, not fewer.
        assert_eq!(reachable.len(), 2);
    }

    /// Moving a pawn three squares is illegal. The game state should be unchanged.
    #[test]
    fn illegal_move_is_rejected() {
        // `mut` marks the variable as mutable. You can't call `&mut self`
        // methods on an immutable variable.
        let mut g = GameState::new();
        let ok = g.apply_move(Square::E2, Square::E5);
        // `assert!` panics (fails the test) if the condition is false.
        assert!(!ok, "e2→e5 should be rejected as illegal");
        // The position should be unchanged — still White's turn.
        assert_eq!(g.turn(), Color::White);
    }

    /// After a legal move, it should be the other side's turn.
    #[test]
    fn legal_move_switches_turn() {
        let mut g = GameState::new();
        let ok = g.apply_move(Square::E2, Square::E4);
        // `assert_eq!` is like `assert!(a == b)` but prints both values on failure.
        assert!(ok);
        assert_eq!(g.turn(), Color::Black);
    }

    /// Scholar's Mate: a famous four-move checkmate sequence.
    /// This verifies the full pipeline: moves apply, turns switch, and
    /// checkmate is correctly detected at the end.
    #[test]
    fn scholars_mate_is_checkmate() {
        let mut g = GameState::new();
        assert!(g.apply_move(Square::E2, Square::E4)); // 1. e4
        assert!(g.apply_move(Square::E7, Square::E5)); // 1... e5
        assert!(g.apply_move(Square::F1, Square::C4)); // 2. Bc4
        assert!(g.apply_move(Square::B8, Square::C6)); // 2... Nc6
        assert!(g.apply_move(Square::D1, Square::H5)); // 3. Qh5
        assert!(g.apply_move(Square::A7, Square::A6)); // 3... a6 (a weak move)
        assert!(g.apply_move(Square::H5, Square::F7)); // 4. Qxf7# checkmate!
        assert_eq!(
            g.outcome(),
            Outcome::Checkmate { winner: Color::White }
        );
    }

    /// A valid FEN string should successfully create a `GameState`.
    #[test]
    fn from_fen_parses_valid_position() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        // `.expect("message")` is like unwrapping an Option but with a
        // helpful error message if it's None — used only in tests/examples.
        let g = GameState::from_fen(fen).expect("valid FEN should parse");
        assert_eq!(g.all_pieces().count(), 32);
    }

    /// Garbage input should gracefully return `None`, not crash.
    #[test]
    fn from_fen_rejects_invalid_string() {
        // `assert!` with `is_none()` verifies we got back None.
        assert!(GameState::from_fen("not a fen").is_none());
    }

    /// Right after a `new()`, the game is still in progress.
    #[test]
    fn outcome_is_in_progress_at_start() {
        let g = GameState::new();
        assert_eq!(g.outcome(), Outcome::InProgress);
    }

    /// `to_fen()` should return the standard starting position FEN.
    #[test]
    fn to_fen_starting_position() {
        let g = GameState::new();
        assert_eq!(
            g.to_fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    /// After 1. e4 e5, the FEN should reflect the new position.
    #[test]
    fn to_fen_after_e4_e5() {
        let mut g = GameState::new();
        g.apply_move(Square::E2, Square::E4);
        g.apply_move(Square::E7, Square::E5);
        assert_eq!(
            g.to_fen(),
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2"
        );
    }

    #[test]
    fn move_to_san_generation() {
        let mut g = GameState::new();
        assert_eq!(g.move_to_san(Square::E2, Square::E4), Some("e4".into()));
        assert_eq!(g.move_to_san(Square::G1, Square::F3), Some("Nf3".into()));
        assert_eq!(g.move_to_san(Square::E2, Square::E5), None); // illegal

        g.apply_move(Square::E2, Square::E4);
        assert_eq!(g.move_to_san(Square::E7, Square::E5), Some("e5".into()));
    }

    #[test]
    fn material_and_captured_pieces() {
        let mut g = GameState::new();
        // At start: both sides have 39 points (8*1 + 2*3 + 2*3 + 2*5 + 9 = 39)
        assert_eq!(g.material_value(Color::White), 39);
        assert_eq!(g.material_value(Color::Black), 39);
        assert_eq!(g.material_advantage(Color::White), 0);
        assert!(g.captured_pieces(Color::White).is_empty());
        assert!(g.captured_pieces(Color::Black).is_empty());

        // 1. e4 d5 2. exd5 (White captures Black pawn)
        g.apply_move(Square::E2, Square::E4);
        g.apply_move(Square::D7, Square::D5);
        g.apply_move(Square::E4, Square::D5);

        assert_eq!(g.material_value(Color::White), 39);
        assert_eq!(g.material_value(Color::Black), 38);
        assert_eq!(g.material_advantage(Color::White), 1);
        assert_eq!(g.material_advantage(Color::Black), -1);
        assert_eq!(g.captured_pieces(Color::White), vec![Role::Pawn]);
        assert!(g.captured_pieces(Color::Black).is_empty());
    }

    fn rec(from: Square, to: Square, san: &str) -> MoveRecord {
        MoveRecord { from, to, san: san.into(), is_book: true }
    }

    #[test]
    fn format_move_list_notation() {
        let records = vec![
            rec(Square::D2, Square::D4, "d4"),
            rec(Square::D7, Square::D5, "d5"),
            rec(Square::C2, Square::C4, "c4"),
            rec(Square::E7, Square::E6, "e6"),
        ];
        assert_eq!(GameState::format_move_list(&records), "1. d4 d5  2. c4 e6");
    }

    #[test]
    fn pair_moves_groups_by_full_move_and_keeps_dangling_white_move() {
        let records = vec![
            rec(Square::D2, Square::D4, "d4"),
            rec(Square::D7, Square::D5, "d5"),
            rec(Square::C2, Square::C4, "c4"),
        ];
        let rows = pair_moves(&records);
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].0, rows[0].1.san.as_str(), rows[0].2.map(|m| m.san.as_str())), (1, "d4", Some("d5")));
        assert_eq!((rows[1].0, rows[1].1.san.as_str(), rows[1].2.map(|m| m.san.as_str())), (2, "c4", None));
        assert_eq!(GameState::format_move_list(&records), "1. d4 d5  2. c4");
        assert!(pair_moves(&[]).is_empty());
    }

    #[test]
    fn fullmove_number_matches_ply_for_both_colours() {
        // White deviates at plies 0, 2, 4 → moves 1, 2, 3.
        assert_eq!(fullmove_number(0), 1);
        assert_eq!(fullmove_number(2), 2);
        assert_eq!(fullmove_number(4), 3);
        // Black deviates at plies 1, 3, 5 → moves 1, 2, 3 (after White's move N).
        assert_eq!(fullmove_number(1), 1);
        assert_eq!(fullmove_number(3), 2);
        assert_eq!(fullmove_number(5), 3);
    }

    #[test]
    fn book_end_titles() {
        assert_eq!(BookEnd::LineComplete.title(), "Book line complete");
        assert_eq!(
            BookEnd::LeftBook { move_num: 1, book_san: "d4".into() }.title(),
            "You left the book at move 1 (book was d4)"
        );
        assert_eq!(
            BookEnd::LeftBook { move_num: 3, book_san: "Nf3".into() }.title(),
            "You left the book at move 3 (book was Nf3)"
        );
    }

    #[test]
    fn book_end_states() {
        // Still in the book.
        assert_eq!(book_end(None, 0, 10), None);
        assert_eq!(book_end(None, 9, 10), None);
        // Line finished (on either side's move).
        assert_eq!(book_end(None, 10, 10), Some(BookEnd::LineComplete));
        assert_eq!(book_end(None, 11, 10), Some(BookEnd::LineComplete));
        // No opening / empty line never ends learning.
        assert_eq!(book_end(None, 0, 0), None);
        // Human deviated: LeftBook wins, even if the index also reached the end.
        assert_eq!(
            book_end(Some((2, "c4".into())), 3, 10),
            Some(BookEnd::LeftBook { move_num: 2, book_san: "c4".into() })
        );
        assert_eq!(
            book_end(Some((5, "Bg7".into())), 10, 10),
            Some(BookEnd::LeftBook { move_num: 5, book_san: "Bg7".into() })
        );
    }
}
