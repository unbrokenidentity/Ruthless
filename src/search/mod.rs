mod history;
mod negamax;
mod params;
mod qsearch;
mod root;

pub use params::*;

use crate::alloc::HugeBox;
use crate::attacks::LINE;
use crate::bitboard::Bitboard;
use crate::board::Board;
use crate::tt::{TTFlag, TranspositionTable};
use crate::types::{Move, MoveType, Piece, Square};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

pub const INFINITY: i32 = 32_500;
pub const MATE_SCORE: i32 = 32_000;
pub const MAX_PLY: usize = 128;
pub const CORR_ENTRIES: usize = 16384;

const MATE_WINDOW: i32 = MATE_SCORE - MAX_PLY as i32;
const EVAL_SENTINEL: i32 = i32::MIN;

pub type ContHist = [[[[[i16; 64]; 12]; 64]; 12]; 4];
pub type MainHistory = [[[[[i16; 64]; 64]; 2]; 2]; 2];

#[derive(Clone, Copy)]
pub struct RootMove {
    pub mv: Move,
    pub score: i32,
    pub nodes: u64,
    pub bound: TTFlag,
}

#[inline(always)]
pub(super) fn gives_check_after_move(board: &Board, m: Move, direct_check: bool, discovered_candidates: Bitboard, their_king: Square) -> bool {
    let from = m.from();
    let gives = direct_check
        || (discovered_candidates.contains(from) && !LINE[from as usize][their_king as usize].contains(m.to()))
        || (m.move_type() == MoveType::EnPassant && board.in_check());
    debug_assert_eq!(gives, board.in_check(), "gives_check mismatch on {m}");
    gives
}

#[inline(always)]
pub(super) fn score_to_tt(score: i32, ply: u8) -> i32 {
    if score >= MATE_WINDOW {
        score + ply as i32
    } else if score <= -MATE_WINDOW {
        score - ply as i32
    } else {
        score
    }
}

#[inline(always)]
pub(super) fn score_from_tt(score: i32, ply: u8) -> i32 {
    if score >= MATE_WINDOW {
        score - ply as i32
    } else if score <= -MATE_WINDOW {
        score + ply as i32
    } else {
        score
    }
}

pub struct Searcher {
    pub tt: Arc<TranspositionTable>,
    pub nodes: u64,
    pub stop: Arc<AtomicBool>,
    pub stopped: bool,
    pub thread_id: usize,
    pub num_threads: usize,
    pub shared_nodes: Arc<AtomicU64>,
    nodes_at_last_check: u64,
    start_time: Instant,
    soft_time_ms: Option<u128>,
    hard_time_ms: Option<u128>,
    pub fixed_time: bool,
    pub node_limit: Option<u64>,
    pub rfp_base: i32,
    pub rfp_improving: i32,
    pub futility_base: i32,
    pub futility_margin: i32,
    pub nmp_base: i32,
    pub nmp_eval_div: i32,
    pub corr_weight: i32,
    pub corr_limit: i32,
    killers: [[Move; 2]; MAX_PLY],
    history: HugeBox<MainHistory>,
    pawn_history: HugeBox<[[[i16; 64]; 12]; 512]>,
    noisy_history: HugeBox<[[[[i16; 2]; 6]; 64]; 12]>,
    counter_moves: [[Move; 64]; 64],
    conthist: HugeBox<ContHist>,
    pawn_corr: HugeBox<[[i16; CORR_ENTRIES]; 2]>,
    non_pawn_corr: HugeBox<[[[i16; CORR_ENTRIES]; 2]; 2]>,
    cont_corr: HugeBox<[[[[i16; 64]; 12]; 64]; 12]>,
    played_moves: [Move; MAX_PLY],
    played_pieces: [Piece; MAX_PLY],
    prev_is_capture: [bool; MAX_PLY],
    prev_victim: [u8; MAX_PLY],
    played_threat_state: [u8; MAX_PLY],
    eval_stack: [i32; MAX_PLY],
    reduction_stack: [u8; MAX_PLY],
    double_ext_stack: [u8; MAX_PLY],
    nmp_min_ply: u8,
    root_moves: Vec<RootMove>,
    root_best_move_pending: Move,
    root_best_move_confirmed: Move,
    pub root_best_move: Move,
    pub root_score: i32,
    pub completed_depth: u8,
    pub seldepth: u8,
    lmr_table: [i32; LMR_TABLE_LEN],
}

impl Searcher {
    pub fn new(tt: Arc<TranspositionTable>, stop: Arc<AtomicBool>, thread_id: usize, num_threads: usize, shared_nodes: Arc<AtomicU64>) -> Self {
        rebuild_lmr_table();
        let mut s = Self {
            tt,
            nodes: 0,
            stop,
            stopped: false,
            thread_id,
            num_threads,
            shared_nodes,
            nodes_at_last_check: 0,
            start_time: Instant::now(),
            soft_time_ms: None,
            hard_time_ms: None,
            fixed_time: false,
            node_limit: None,
            rfp_base: RFP_BASE.load(Ordering::Relaxed),
            rfp_improving: RFP_IMPROVING.load(Ordering::Relaxed),
            futility_base: FUTILITY_BASE.load(Ordering::Relaxed),
            futility_margin: FUTILITY_MARGIN.load(Ordering::Relaxed),
            nmp_base: NMP_BASE.load(Ordering::Relaxed),
            nmp_eval_div: NMP_EVAL_DIV.load(Ordering::Relaxed),
            corr_weight: CORR_WEIGHT.load(Ordering::Relaxed),
            corr_limit: CORR_LIMIT.load(Ordering::Relaxed),
            killers: [[Move::NULL; 2]; MAX_PLY],
            history: HugeBox::zeroed(),
            pawn_history: HugeBox::zeroed(),
            noisy_history: HugeBox::zeroed(),
            counter_moves: [[Move::NULL; 64]; 64],
            conthist: HugeBox::zeroed(),
            pawn_corr: HugeBox::zeroed(),
            non_pawn_corr: HugeBox::zeroed(),
            cont_corr: HugeBox::zeroed(),
            played_moves: [Move::NULL; MAX_PLY],
            played_pieces: [Piece::None; MAX_PLY],
            prev_is_capture: [false; MAX_PLY],
            prev_victim: [0; MAX_PLY],
            played_threat_state: [0; MAX_PLY],
            eval_stack: [0; MAX_PLY],
            reduction_stack: [0; MAX_PLY],
            double_ext_stack: [0; MAX_PLY],
            nmp_min_ply: 0,
            root_moves: Vec::new(),
            root_best_move_pending: Move::NULL,
            root_best_move_confirmed: Move::NULL,
            root_best_move: Move::NULL,
            root_score: 0,
            completed_depth: 0,
            seldepth: 0,
            lmr_table: [1024; LMR_TABLE_LEN],
        };
        s.sync_lmr_table();
        s
    }

    #[inline(always)]
    pub(super) fn lmr_raw(&self, depth: usize, move_count: usize) -> i32 {
        self.lmr_table[depth.min(63) * 64 + move_count.min(63)]
    }

    #[allow(dead_code)]
    #[inline(always)]
    pub(super) fn lmr(&self, depth: usize, move_count: usize) -> i32 {
        self.lmr_raw(depth, move_count) >> 10
    }

    pub(super) fn sync_lmr_table(&mut self) {
        for (dst, src) in self.lmr_table.iter_mut().zip(LMR_TABLE.iter()) {
            *dst = src.load(Ordering::Relaxed);
        }
    }

    pub(super) fn reload_params(&mut self) {
        self.rfp_base = RFP_BASE.load(Ordering::Relaxed);
        self.rfp_improving = RFP_IMPROVING.load(Ordering::Relaxed);
        self.futility_base = FUTILITY_BASE.load(Ordering::Relaxed);
        self.futility_margin = FUTILITY_MARGIN.load(Ordering::Relaxed);
        self.nmp_base = NMP_BASE.load(Ordering::Relaxed);
        self.nmp_eval_div = NMP_EVAL_DIV.load(Ordering::Relaxed);
        self.corr_weight = CORR_WEIGHT.load(Ordering::Relaxed);
        self.corr_limit = CORR_LIMIT.load(Ordering::Relaxed);
        self.sync_lmr_table();
    }

    pub fn clear(&mut self) {
        self.tt.clear();
        self.clear_histories();
    }

    pub fn clear_histories(&mut self) {
        self.killers = [[Move::NULL; 2]; MAX_PLY];
        self.counter_moves = [[Move::NULL; 64]; 64];
        unsafe {
            std::ptr::write_bytes(self.history.as_mut(), 0, 1);
            std::ptr::write_bytes(self.pawn_history.as_mut(), 0, 1);
            std::ptr::write_bytes(self.noisy_history.as_mut(), 0, 1);
            std::ptr::write_bytes(self.conthist.as_mut(), 0, 1);
            std::ptr::write_bytes(self.pawn_corr.as_mut(), 0, 1);
            std::ptr::write_bytes(self.non_pawn_corr.as_mut(), 0, 1);
            std::ptr::write_bytes(self.cont_corr.as_mut(), 0, 1);
        }
        self.played_moves = [Move::NULL; MAX_PLY];
        self.played_pieces = [Piece::None; MAX_PLY];
        self.prev_is_capture = [false; MAX_PLY];
        self.prev_victim = [0; MAX_PLY];
        self.played_threat_state = [0; MAX_PLY];
        self.eval_stack = [0; MAX_PLY];
        self.reduction_stack = [0; MAX_PLY];
        self.double_ext_stack = [0; MAX_PLY];
        self.nmp_min_ply = 0;
        self.root_moves.clear();
        self.root_best_move_pending = Move::NULL;
        self.root_best_move_confirmed = Move::NULL;
        self.root_best_move = Move::NULL;
        self.root_score = 0;
        self.completed_depth = 0;
        self.seldepth = 0;
    }

    #[inline(always)]
    pub(super) fn draw_score(&self) -> i32 {
        0
    }
}