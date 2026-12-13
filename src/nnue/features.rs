use super::{NUM_KING_BUCKETS, NUM_PHASE_BUCKETS, network};
use crate::types::{Color, Piece, Square};

#[rustfmt::skip]
const BUCKET_LAYOUT: [usize; 32] = [
    0, 1, 2, 3,
    4, 5, 6, 7,
    8, 8, 9, 9,
    10, 10, 11, 11,
    12, 12, 13, 13,
    12, 12, 13, 13,
    14, 14, 15, 15,
    14, 14, 15, 15,
];

#[cfg(test)]
#[rustfmt::skip]
const LEGACY_BUCKET_LAYOUT: [usize; 32] = [
    0, 1, 2, 3,
    4, 4, 5, 5,
    6, 6, 6, 6,
    7, 7, 7, 7,
    8, 8, 8, 8,
    8, 8, 8, 8,
    9, 9, 9, 9,
    9, 9, 9, 9,
];

pub(super) const LEGACY_BUCKET_SOURCE: [usize; NUM_KING_BUCKETS] = [0, 1, 2, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9];

#[inline(always)]
pub fn king_bucket(sq: Square) -> usize {
    if !sq.is_valid() {
        return 0;
    }
    let file = sq.file();
    let rank = sq.rank();
    let mirrored_file = if file > 3 { 7 - file } else { file };
    BUCKET_LAYOUT[(rank * 4 + mirrored_file) as usize]
}

#[cfg(test)]
pub(super) fn legacy_king_bucket(sq: Square) -> usize {
    if !sq.is_valid() {
        return 0;
    }
    let file = sq.file();
    let rank = sq.rank();
    let mirrored_file = if file > 3 { 7 - file } else { file };
    LEGACY_BUCKET_LAYOUT[(rank * 4 + mirrored_file) as usize]
}

#[allow(dead_code)]
#[inline(always)]
pub fn needs_accumulator_refresh(from: Square, to: Square, color: Color) -> bool {
    let (o_from, o_to) = if color == Color::White {
        (from, to)
    } else {
        (Square::new((from as u8) ^ 56), Square::new((to as u8) ^ 56))
    };

    king_bucket(o_from) != king_bucket(o_to) || (o_from.file() > 3) != (o_to.file() > 3)
}

#[inline(always)]
pub fn oriented_piece(piece: Piece, view: Color) -> usize {
    let pc_color = piece.color();
    let pt = piece.piece_type() as usize;
    if pc_color == view { pt } else { pt + 6 }
}

#[inline(always)]
pub fn feature_index_side(piece: Piece, sq: Square, ksq: Square, view: Color) -> usize {
    let (oriented_sq, oriented_ksq) = if view == Color::White {
        (sq, ksq)
    } else {
        (Square::new((sq as u8) ^ 56), Square::new((ksq as u8) ^ 56))
    };

    let flip = if oriented_ksq.file() > 3 { 7 } else { 0 };
    let final_sq = (oriented_sq as usize) ^ flip;
    let piece_idx = oriented_piece(piece, view);

    king_bucket(oriented_ksq) * 768 + piece_idx * 64 + final_sq
}

#[inline(always)]
pub fn king_bucket_flip(ksq: Square, view: Color) -> (usize, u8) {
    let oriented_ksq = if view == Color::White { ksq } else { Square::new((ksq as u8) ^ 56) };
    let flip = if oriented_ksq.file() > 3 { 7 } else { 0 };
    (king_bucket(oriented_ksq), flip)
}

#[inline(always)]
pub fn psq_phase(non_pawn_material: i32) -> usize {
    ((non_pawn_material.max(0) as usize) / 1600).min(NUM_PHASE_BUCKETS - 1)
}

#[allow(dead_code)]
#[inline(always)]
pub fn board_psq_phase(non_pawn_material: i32) -> usize {
    if network().has_phase_buckets {
        psq_phase(non_pawn_material)
    } else {
        0
    }
}

#[inline(always)]
pub fn perspective_mask(ksq: Square, view: Color) -> u8 {
    let rank_flip = if view == Color::Black { 56 } else { 0 };
    let file_flip = if ksq.file() >= 4 { 7 } else { 0 };
    rank_flip ^ file_flip
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FeatureBases {
    pub base: [usize; 2],
    pub mask: [u8; 2],
}

impl FeatureBases {
    #[inline(always)]
    pub fn from_kings(w_ksq: Square, b_ksq: Square, phase: usize) -> Self {
        let (w_bucket, w_flip) = king_bucket_flip(w_ksq, Color::White);
        let (b_bucket, b_flip) = king_bucket_flip(b_ksq, Color::Black);
        let phase_offset = phase * NUM_KING_BUCKETS;
        Self {
            base: [(phase_offset + w_bucket) * 768, (phase_offset + b_bucket) * 768],
            mask: [w_flip, 56 ^ b_flip],
        }
    }

    #[inline(always)]
    pub fn set_king(&mut self, ksq: Square, view: usize, phase: usize) {
        let color = Color::from_index(view);
        let (bucket, flip) = king_bucket_flip(ksq, color);
        self.base[view] = (phase * NUM_KING_BUCKETS + bucket) * 768;
        self.mask[view] = if color == Color::White { flip } else { 56 ^ flip };
    }

    #[inline(always)]
    pub fn bucket(&self, view: usize) -> usize {
        self.base[view] / 768
    }

    #[inline(always)]
    pub fn mirrored(&self, view: usize) -> bool {
        self.mask[view] & 7 != 0
    }

    #[inline(always)]
    pub fn index(&self, piece: Piece, sq: Square, view: usize) -> usize {
        self.base[view] + oriented_piece(piece, Color::from_index(view)) * 64 + ((sq as u8 ^ self.mask[view]) as usize)
    }
}