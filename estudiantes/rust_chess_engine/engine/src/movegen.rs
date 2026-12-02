use crate::board::Board;
use crate::types::{MAX_MOVES, Move};

#[derive(Clone, Copy)]
pub struct MoveList {
    pub moves: [Move; MAX_MOVES],
    pub len: usize,
}

impl MoveList {
    pub fn new() -> Self {
        todo!()
    }

    pub fn push(&mut self, mv: Move) {
        todo!()
    }

    pub fn as_slice(&self) -> &[Move] {
        todo!()
    }
}

pub fn pseudo_legal_moves(board: &Board, list: &mut MoveList) {
    todo!()
}

pub fn legal_moves(board: &Board) -> MoveList {
    todo!()
}

pub fn captures(board: &Board) -> MoveList {
    todo!()
}

pub fn perft(board: &Board, depth: u32) -> u64 {
    todo!()
}

pub fn divide(board: &Board, depth: u32) -> Vec<(Move, u64)> {
    todo!()
}
