use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::board::Board;
use crate::movegen::MoveList;
use crate::time::{Limits, TimeManager};
use crate::tt::TranspositionTable;
use crate::types::{MAX_PLY, Move};

pub struct SearchResult {
    pub best: Move,
    pub score: i32,
    pub depth: u32,
}

pub struct Searcher {
    pub stop: Arc<AtomicBool>,
    pub nodes: u64,
    pub time: Option<TimeManager>,
    pub pv: [[Move; MAX_PLY]; MAX_PLY],
    pub pv_len: [usize; MAX_PLY],
    pub killers: [[Move; 2]; MAX_PLY],
    pub history: [[i32; 64]; 64],
    pub keys: Vec<u64>,
    pub tt: TranspositionTable,
}

impl Searcher {
    pub fn new(stop: Arc<AtomicBool>) -> Self {
        todo!()
    }

    pub fn clear(&mut self) {
        todo!()
    }

    pub fn search(&mut self, board: &Board, limits: &Limits, game_keys: &[u64]) -> SearchResult {
        todo!()
    }

    fn negamax(&mut self, board: &Board, depth: i32, alpha: i32, beta: i32, ply: usize) -> i32 {
        todo!()
    }

    fn quiescence(&mut self, board: &Board, alpha: i32, beta: i32, ply: usize) -> i32 {
        todo!()
    }

    fn order_moves(&self, board: &Board, list: &mut MoveList, ply: usize, hash_move: Move) {
        todo!()
    }

    fn is_draw(&self, board: &Board, ply: usize) -> bool {
        todo!()
    }

    fn should_stop(&mut self) -> bool {
        todo!()
    }

    fn print_info(&self, depth: u32, score: i32) {
        todo!()
    }
}
