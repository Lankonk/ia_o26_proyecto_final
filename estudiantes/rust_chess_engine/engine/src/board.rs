#crear la clase del tablero

use crate::types::{Move, Square, WHITE};

#[derive(Clone, Copy)]
pub struct Board {
    pub squares: [u8; 64],
    pub side: usize,
    pub castling: u8,
    pub ep: Option<Square>,
    pub halfmove: u32,
    pub fullmove: u32,
    pub king: [Square; 2],
    pub hash: u64,
}

impl Board {
    pub fn new() -> Self {
        Board {
            squares: [0; 64],
            side: WHITE,
            castling: 0,
            ep: None,
            halfmove: 0,
            fullmove: 1,
            king: [0; 2],
            hash: 0,
        }
    }

    pub fn from_fen(fen: &str) -> Result<Board, String> {
        let _ = fen;
        todo!()
    }

    pub fn to_fen(&self) -> String {
        todo!()
    }

    pub fn make_move(&self, mv: Move) -> Board {
        let _ = mv;
        todo!()
    }

    pub fn is_attacked(&self, sq: Square, by: usize) -> bool {
        let _ = (sq, by);
        todo!()
    }

    pub fn in_check(&self) -> bool {
        
        todo!()
    }
}