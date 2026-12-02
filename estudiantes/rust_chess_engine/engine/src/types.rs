pub type Square = usize;
pub type Move = u32;
pub type Piece = u8;

pub const WHITE: usize = 0;
pub const BLACK: usize = 1;

pub const EMPTY: Piece = 0;
pub const PAWN: Piece = 1;
pub const KNIGHT: Piece = 2;
pub const BISHOP: Piece = 3;
pub const ROOK: Piece = 4;
pub const QUEEN: Piece = 5;
pub const KING: Piece = 6;
pub const BLACK_BIT: Piece = 8;

pub const QUIET: u32 = 0;
pub const CAPTURE: u32 = 1;
pub const DOUBLE_PUSH: u32 = 2;
pub const EN_PASSANT: u32 = 3;
pub const CASTLE: u32 = 4;

pub const WHITE_KINGSIDE: u8 = 1;
pub const WHITE_QUEENSIDE: u8 = 2;
pub const BLACK_KINGSIDE: u8 = 4;
pub const BLACK_QUEENSIDE: u8 = 8;

pub const MAX_MOVES: usize = 256;
pub const MAX_PLY: usize = 128;
pub const MATE: i32 = 30000;
pub const INF: i32 = 32000;

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

pub fn color(piece: Piece) -> usize {
    return (piece >> 3) as usize
}

pub fn kind(piece: Piece) -> Piece {
    return piece & !(1<<3)
}

pub fn make_piece(kind: Piece, color: usize) -> Piece {
    return kind + (8 * color) as Piece
}

pub fn row(sq: Square) -> usize {
    return sq / 8
}

pub fn col(sq: Square) -> usize {
    return sq % 8
}

pub fn square(row: usize, col: usize) -> Square {
    return  row + (8*col)
}

pub fn square_name(sq: Square) -> String {
    let tempCols = b"abcdefgh";
    let tempCol = tempCols[col(sq)];
    let tempRow = 8 - row(sq)
    format!("{}{}", tempCol, tempRow)

}

pub fn parse_square(text: &str) -> Option<Square> {
    
}

pub fn encode_move(from: Square, to: Square, promo: Piece, flag: u32) -> Move {
    todo!()
}

pub fn move_from(mv: Move) -> Square {
    todo!()
}

pub fn move_to(mv: Move) -> Square {
    todo!()
}

pub fn move_promo(mv: Move) -> Piece {
    todo!()
}

pub fn move_flag(mv: Move) -> u32 {
    todo!()
}

pub fn move_to_uci(mv: Move) -> String {
    todo!()
}
