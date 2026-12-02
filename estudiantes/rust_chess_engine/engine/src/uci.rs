use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread::JoinHandle;

use crate::board::Board;
use crate::search::Searcher;
use crate::time::Limits;
use crate::types::Move;

pub struct Uci {
    pub board: Board,
    pub game_keys: Vec<u64>,
    pub stop: Arc<AtomicBool>,
    pub searcher: Option<Searcher>,
    pub thread: Option<JoinHandle<Searcher>>,
}

pub fn run() {
    todo!()
}

impl Uci {
    pub fn new() -> Self {
        todo!()
    }

    pub fn handle(&mut self, line: &str) -> bool {
        todo!()
    }

    fn cmd_uci(&self) {
        todo!()
    }

    fn cmd_ucinewgame(&mut self) {
        todo!()
    }

    fn cmd_position(&mut self, args: &str) {
        todo!()
    }

    fn cmd_go(&mut self, args: &str) {
        todo!()
    }

    fn cmd_stop(&mut self) {
        todo!()
    }

    fn cmd_setoption(&mut self, args: &str) {
        todo!()
    }

    fn cmd_perft(&self, depth: u32) {
        todo!()
    }
}

pub fn parse_go(args: &str) -> Limits {
    todo!()
}

pub fn parse_uci_move(board: &Board, text: &str) -> Option<Move> {
    todo!()
}
