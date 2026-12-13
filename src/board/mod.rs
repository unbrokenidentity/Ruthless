mod acc;
mod fen;
mod moves;
mod queries;
#[cfg(test)]
mod tests;

use crate::alloc::HugeBox;
use crate::bitboard::Bitboard;
use crate::nnue::{Accumulator, FeatureBases, FeatureDelta, ThreatAccumulator};
use crate::search::MAX_PLY;
use crate::types::{COLOR_NB, Color, Move, MoveType, PIECE_NB, Piece, PieceType, SQUARE_NB, Square};
use crate::zobrist::fiftymove_key;

pub const STARTING_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

const FRAME_STACK_SIZE: usize = MAX_PLY + 4;

const CASTLING_RIGHTS_MASK: [u8; SQUARE_NB] = {
    let mut table = [0xFFu8; SQUARE_NB];
    table[Square::A1 as usize] = !Board::CASTLE_WQ;
    table[Square::E1 as usize] = !(Board::CASTLE_WK | Board::CASTLE_WQ);
    table[Square::H1 as usize] = !Board::CASTLE_WK;
    table[Square::A8 as usize] = !Board::CASTLE_BQ;
    table[Square::E8 as usize] = !(Board::CASTLE_BK | Board::CASTLE_BQ);
    table[Square::H8 as usize] = !Board::CASTLE_BK;
    table
};

const NON_PAWN_VALUES: [i32; 13] = [0, 320, 330, 500, 900, 0, 0, 320, 330, 500, 900, 0, 0];

#[derive(Copy, Clone)]
pub struct UndoState {
    pub castling_rights: u8,
    pub ep_square: Square,
    pub halfmove_clock: u8,
    pub captured: Piece,
    pub hash: u64,
    pub tt_hash: u64,
    pub pawn_hash: u64,
    pub non_pawn_hash: [u64; 2],
    pub non_pawn_material: i32,
}

#[derive(Clone)]
pub struct BoardSnapshot {
    pub pieces: [Bitboard; PIECE_NB],
    pub occupied_co: [Bitboard; COLOR_NB],
    pub occupied: Bitboard,
    pub piece_on: [Piece; SQUARE_NB],
    pub side_to_move: Color,
    pub castling_rights: u8,
    pub ep_square: Square,
    pub halfmove_clock: u8,
    pub fullmove_number: u16,
    pub hash: u64,
    pub tt_hash: u64,
    pub pawn_hash: u64,
    pub non_pawn_hash: [u64; 2],
    pub non_pawn_material: i32,
    pub history: [u64; 1024],
    pub hist_len: usize,
    pub root_ply: usize,
}

#[derive(Copy, Clone)]
struct AccMeta {
    delta: FeatureDelta,
    dirty: [bool; 2],
    refresh: [bool; 2],
    bases: FeatureBases,
}

#[derive(Copy, Clone)]
struct ThreatMeta {
    threat_base: [usize; 2],
    threat_king_mirrored: [bool; 2],
    dirty: bool,
    last_move: Move,
    last_captured: Piece,
}

#[inline(always)]
fn castling_rook_squares(king_to: Square) -> (Square, Square) {
    match king_to {
        Square::G1 => (Square::H1, Square::F1),
        Square::C1 => (Square::A1, Square::D1),
        Square::G8 => (Square::H8, Square::F8),
        Square::C8 => (Square::A8, Square::D8),
        _ => unreachable!(),
    }
}

pub struct Board {
    pub pieces: [Bitboard; PIECE_NB],
    pub occupied_co: [Bitboard; COLOR_NB],
    pub occupied: Bitboard,
    pub piece_on: [Piece; SQUARE_NB],
    pub side_to_move: Color,
    pub castling_rights: u8,
    pub ep_square: Square,
    pub halfmove_clock: u8,
    pub fullmove_number: u16,
    pub hash: u64,
    pub tt_hash: u64,
    pub pawn_hash: u64,
    pub non_pawn_hash: [u64; 2],
    pub non_pawn_material: i32,
    pub history: [u64; 1024],
    pub hist_len: usize,
    pub root_ply: usize,
    acc_meta: [AccMeta; FRAME_STACK_SIZE],
    threat_meta: [ThreatMeta; FRAME_STACK_SIZE],
    acc_vals: HugeBox<[Accumulator; FRAME_STACK_SIZE]>,
    threat_vals: HugeBox<[ThreatAccumulator; FRAME_STACK_SIZE]>,
    finny: HugeBox<crate::nnue::FinnyTable>,
    acc_depth: usize,
    has_phase_buckets: bool,
}

impl Clone for Board {
    fn clone(&self) -> Self {
        let mut new_acc_vals: HugeBox<[Accumulator; FRAME_STACK_SIZE]> = HugeBox::zeroed();
        let mut new_threat_vals: HugeBox<[ThreatAccumulator; FRAME_STACK_SIZE]> = HugeBox::zeroed();
        let mut new_finny: HugeBox<crate::nnue::FinnyTable> = HugeBox::zeroed();
        for i in 0..=self.acc_depth {
            new_acc_vals[i] = self.acc_vals[i];
            new_threat_vals[i] = self.threat_vals[i];
        }
        new_finny.clone_from(&self.finny);
        Self {
            pieces: self.pieces,
            occupied_co: self.occupied_co,
            occupied: self.occupied,
            piece_on: self.piece_on,
            side_to_move: self.side_to_move,
            castling_rights: self.castling_rights,
            ep_square: self.ep_square,
            halfmove_clock: self.halfmove_clock,
            fullmove_number: self.fullmove_number,
            hash: self.hash,
            tt_hash: self.tt_hash,
            pawn_hash: self.pawn_hash,
            non_pawn_hash: self.non_pawn_hash,
            non_pawn_material: self.non_pawn_material,
            history: self.history,
            hist_len: self.hist_len,
            root_ply: self.root_ply,
            acc_meta: self.acc_meta,
            threat_meta: self.threat_meta,
            acc_vals: new_acc_vals,
            threat_vals: new_threat_vals,
            finny: new_finny,
            acc_depth: self.acc_depth,
            has_phase_buckets: self.has_phase_buckets,
        }
    }
}

impl Board {
    pub const CASTLE_WK: u8 = 1 << 0;
    pub const CASTLE_WQ: u8 = 1 << 1;
    pub const CASTLE_BK: u8 = 1 << 2;
    pub const CASTLE_BQ: u8 = 1 << 3;

    pub fn new() -> Self {
        Self {
            pieces: [Bitboard::EMPTY; PIECE_NB],
            occupied_co: [Bitboard::EMPTY; COLOR_NB],
            occupied: Bitboard::EMPTY,
            piece_on: [Piece::None; SQUARE_NB],
            side_to_move: Color::White,
            castling_rights: 0,
            ep_square: Square::None,
            halfmove_clock: 0,
            fullmove_number: 1,
            hash: 0,
            tt_hash: 0,
            pawn_hash: 0,
            non_pawn_hash: [0; 2],
            non_pawn_material: 0,
            history: [0; 1024],
            hist_len: 0,
            root_ply: 0,
            acc_meta: [AccMeta {
                delta: FeatureDelta::new(),
                dirty: [false, false],
                refresh: [false, false],
                bases: FeatureBases { base: [0, 0], mask: [0, 0] },
            }; FRAME_STACK_SIZE],
            threat_meta: [ThreatMeta {
                threat_base: [0, 0],
                threat_king_mirrored: [false, false],
                dirty: false,
                last_move: Move::NULL,
                last_captured: Piece::None,
            }; FRAME_STACK_SIZE],
            acc_vals: HugeBox::zeroed(),
            threat_vals: HugeBox::zeroed(),
            finny: HugeBox::zeroed(),
            acc_depth: 0,
            has_phase_buckets: crate::nnue::network().has_phase_buckets,
        }
    }

    pub fn snapshot(&self) -> BoardSnapshot {
        BoardSnapshot {
            pieces: self.pieces,
            occupied_co: self.occupied_co,
            occupied: self.occupied,
            piece_on: self.piece_on,
            side_to_move: self.side_to_move,
            castling_rights: self.castling_rights,
            ep_square: self.ep_square,
            halfmove_clock: self.halfmove_clock,
            fullmove_number: self.fullmove_number,
            hash: self.hash,
            tt_hash: self.tt_hash,
            pawn_hash: self.pawn_hash,
            non_pawn_hash: self.non_pawn_hash,
            non_pawn_material: self.non_pawn_material,
            history: self.history,
            hist_len: self.hist_len,
            root_ply: self.root_ply,
        }
    }

    pub fn load_snapshot(&mut self, snap: &BoardSnapshot) {
        self.pieces = snap.pieces;
        self.occupied_co = snap.occupied_co;
        self.occupied = snap.occupied;
        self.piece_on = snap.piece_on;
        self.side_to_move = snap.side_to_move;
        self.castling_rights = snap.castling_rights;
        self.ep_square = snap.ep_square;
        self.halfmove_clock = snap.halfmove_clock;
        self.fullmove_number = snap.fullmove_number;
        self.hash = snap.hash;
        self.tt_hash = snap.tt_hash;
        self.pawn_hash = snap.pawn_hash;
        self.non_pawn_hash = snap.non_pawn_hash;
        self.non_pawn_material = snap.non_pawn_material;
        let hist_len = snap.hist_len.min(self.history.len());
        self.history[..hist_len].copy_from_slice(&snap.history[..hist_len]);
        self.hist_len = hist_len;
        self.root_ply = snap.root_ply;
        self.reset_accumulator_stack();
    }

    pub fn clear_finny(&mut self) {
        for side in &mut *self.finny {
            for bucket in side.iter_mut() {
                for entry in bucket.iter_mut() {
                    entry.initialized = false;
                }
            }
        }
    }

    #[inline(always)]
    pub fn refresh_tt_hash(&mut self) {
        self.tt_hash = self.hash ^ fiftymove_key(self.halfmove_clock / 8);
    }

    #[inline(always)]
    pub fn king_square(&self, color: Color) -> Square {
        self.pieces[Piece::new(color, PieceType::King)].lsb()
    }

    #[inline(always)]
    pub fn has_non_pawn_material(&self, color: Color) -> bool {
        let excluded = self.pieces[Piece::new(color, PieceType::Pawn)] | self.pieces[Piece::new(color, PieceType::King)];
        !(self.occupied_co[color] & !excluded).is_empty()
    }

    #[inline(always)]
    pub fn non_pawn_material(&self) -> i32 {
        self.non_pawn_material
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::from_fen(STARTING_FEN).unwrap()
    }
}

#[inline(always)]
pub fn noisy_victim_index(board: &Board, m: Move) -> usize {
    match m.move_type() {
        MoveType::EnPassant => PieceType::Pawn as usize,
        MoveType::Promotion => match board.piece_on[m.to()].piece_type() {
            PieceType::None => PieceType::Pawn as usize,
            pt => pt as usize,
        },
        _ => board.piece_on[m.to()].piece_type() as usize,
    }
}