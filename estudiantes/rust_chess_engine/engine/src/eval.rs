use crate::board::Board;
use crate::types::{BISHOP, EMPTY, KNIGHT, PAWN, Piece, QUEEN, ROOK, Square, WHITE, color, kind};

pub fn piece_value(kind: Piece) -> i32 {
    
    let val = match kind{
        PAWN => 100,
        KNIGHT => 320,
        BISHOP => 330,
        ROOK => 500,
        QUEEN => 900,
        _ => 0

    };
    return val
}

pub fn piece_square(piece: Piece, sq: Square, endgame: bool) -> i32 {
    todo!()
}

pub fn evaluate(board: &Board) -> i32 {
    let mut score = 0;

    for i in 0..64{
        let piece = board.squares[i];
        if piece != EMPTY{
            let value = piece_value(kind(piece));

            if color(piece) == WHITE {
                score += value;
            } else {
                score -= value;
            }
        }
    }
    let final_score = if board.side == WHITE {score} else {-score};
    return final_score
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::*;

    fn eval(fen: &str) -> i32 {
        evaluate(&Board::from_fen(fen).unwrap())
    }

    #[test]
    fn material() {
        assert_eq!(eval(START_FEN), 0);                                    // equal material
        assert_eq!(eval("4k3/8/8/8/8/8/8/3QK3 w - - 0 1"), 900);           // White has a queen, White to move
        assert_eq!(eval("4k3/8/8/8/8/8/8/3QK3 b - - 0 1"), -900);          // same position, Black to move
        assert_eq!(eval("3qk3/8/8/8/8/8/8/R3K3 w - - 0 1"), -400);         // rook vs queen
        assert_eq!(eval("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNB1KBNR w KQkq - 0 1"), -900);
    }
}