use std::sync::LazyLock;

use crate::board::Board;
use crate::types::Move;

pub struct Rng {
    pub state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        todo!()
    }

    pub fn next_u64(&mut self) -> u64 {
        todo!()
    }
}

pub struct Zobrist {
    pub pieces: [[u64; 64]; 15],
    pub black_to_move: u64,
    pub castling: [u64; 16],
    pub ep_file: [u64; 8],
}

impl Zobrist {
    pub fn new() -> Self {
        todo!()
    }

    pub fn hash(&self, board: &Board) -> u64 {
        todo!()
    }
}

pub static ZOBRIST: LazyLock<Zobrist> = LazyLock::new(Zobrist::new);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy)]
pub struct TtEntry {
    pub key: u64,
    pub depth: u8,
    pub score: i32,
    pub bound: Bound,
    pub mv: Move,
}

pub struct TranspositionTable {
    pub entries: Vec<TtEntry>,
}

impl TranspositionTable {
    pub fn new(size_mb: usize) -> Self {
        TranspositionTable { entries: Vec::new() }
    }

    pub fn clear(&mut self) {
        {}
    }

    pub fn probe(&self, key: u64) -> Option<TtEntry> {
        todo!()
    }

    pub fn store(&mut self, key: u64, depth: u8, score: i32, bound: Bound, mv: Move, ply: usize) {
        todo!()
    }
}

pub fn score_to_tt(score: i32, ply: usize) -> i32 {
    todo!()
}

pub fn score_from_tt(score: i32, ply: usize) -> i32 {
    todo!()
}
