use std::time::Instant;

#[derive(Clone, Copy, Default)]
pub struct Limits {
    pub depth: Option<u32>,
    pub movetime: Option<u64>,
    pub wtime: Option<u64>,
    pub btime: Option<u64>,
    pub winc: u64,
    pub binc: u64,
    pub infinite: bool,
    pub perft: Option<u32>,
}

pub struct TimeManager {
    pub start: Instant,
    pub soft_ms: Option<u64>,
    pub hard_ms: Option<u64>,
}

impl TimeManager {
    pub fn new(limits: &Limits, side: usize) -> Self {
        todo!()
    }

    pub fn elapsed_ms(&self) -> u64 {
        todo!()
    }

    pub fn soft_expired(&self) -> bool {
        todo!()
    }

    pub fn hard_expired(&self) -> bool {
        todo!()
    }
}
