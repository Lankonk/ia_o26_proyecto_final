use std::char::MAX;
use std::io::empty;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::board::Board;
use crate::eval::{self, evaluate, piece_value};
use crate::movegen::{MoveList, captures, legal_moves};
use crate::time::{Limits, TimeManager};
use crate::tt::TranspositionTable;
use crate::types::*;
use crate::uci::DEFAULT_HASH_MB;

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
        Searcher {
            stop,
            nodes: 0,
            time: None,
            pv: [[0;MAX_PLY];MAX_PLY],
            pv_len: [0;MAX_PLY],
            killers: [[0;2];MAX_PLY],
            history: [[0;64];64],
            keys: Vec::new(),
            tt: TranspositionTable::new(DEFAULT_HASH_MB),
        }
    }

    pub fn clear(&mut self) {
        self.killers = [[0;2];MAX_PLY];
        self.history = [[0;64];64];
        self.tt.clear();
    }

    pub fn search(&mut self, board: &Board, limits: &Limits, game_keys: &[u64]) -> SearchResult {
        self.nodes = 0;
    let depth = limits.depth.unwrap_or(4);

    let mut best_move = 0;
    let mut best_score = -INF;
    let mut alpha = -INF;
    let beta = INF;

    for &mv in legal_moves(board).as_slice() {
        let next = board.make_move(mv);
        let score = -self.negamax(&next, depth as i32 - 1, -beta, -alpha, 1);
        if score > best_score {
            best_score = score;
            best_move = mv;
        }
        if score > alpha {
            alpha = score;
        }
    }

    println!("info depth {} score cp {} nodes {}", depth, best_score, self.nodes);
    SearchResult { best: best_move, score: best_score, depth }
    }

    fn negamax(&mut self, board: &Board, depth: i32, mut alpha: i32, beta: i32, ply: usize) -> i32 {
        self.nodes += 1;

        if depth <= 0 {return self.quiescence(board, alpha, beta, ply)};

        let mut moves = legal_moves(board);
        if moves.len == 0{
            if board.in_check() {return -MATE + ply as i32} else {return 0}
        }
        self.order_moves(board,&mut moves,ply,0);
        for &mv in moves.as_slice(){
            let next = board.make_move(mv);
            let score = -self.negamax(&next, depth-1, -beta, -alpha, ply + 1);
            if score >= beta {return beta;}
            if score > alpha {alpha = score;}
        }
        alpha
    }

    fn quiescence(&mut self, board: &Board,mut alpha: i32, beta: i32, ply: usize) -> i32 {
        self.nodes += 1;
        let mut caps = captures(board);
        let best_non_capture = evaluate(board);

        if best_non_capture >= beta {return beta;}
        if best_non_capture >= alpha {
            alpha = best_non_capture;
        }

        self.order_moves(board, &mut caps, ply, 0);
        for &mv in caps.as_slice(){
            let next_move = board.make_move(mv);
            let score = -self.quiescence(&next_move, -beta, -alpha, ply+1);

            if score >= beta {return beta;}
            if score >= alpha {alpha = score;}
        }
        return alpha;
    }

    fn move_score(board: &Board, mv: Move) -> i32{
        let attacker = board.squares[move_from(mv)];
        let victim = board.squares[move_to(mv)];
        let mut score = 0;

        if move_flag(mv) == EN_PASSANT{
            score += 10 * piece_value(PAWN) - piece_value(PAWN);
        } else if  victim != EMPTY{
            score += 10 * piece_value(kind(victim)) - piece_value(kind(attacker));
        }

        if move_promo(mv) != EMPTY{
            score += piece_value(move_promo(mv));
        }
        return score;
    }
    
    fn order_moves(&self, board: &Board, list: &mut MoveList, ply: usize, hash_move: Move) {
        let n = list.len;
        list.moves[0..n].sort_by_key(|&mv|{
            if mv == hash_move{
                -1_000_000
            } else {
                -Self::move_score(board,mv)
            }
        });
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
