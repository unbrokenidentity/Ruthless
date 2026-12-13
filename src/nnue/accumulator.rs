use super::features::{FeatureBases, feature_index_side, oriented_piece};
use super::simd::{
    add_feature_weights, apply_combined_delta_simd, apply_delta_weights_11_from, apply_delta_weights_12_from, apply_delta_weights_from,
    apply_psq_lists, has_avx2, prefetch_psq_list, prefetch_threat_delta, refresh_threat_combined_simd,
};
use super::threats::ThreatList;
use super::{HIDDEN_SIZE, NUM_INPUT_BUCKETS, Network, ThreatWeights, network};
use crate::bitboard::Bitboard;
use crate::types::{Color, PIECE_NB, Piece, Square};
use std::mem::MaybeUninit;

#[repr(C, align(64))]
struct ZeroWeights([i16; HIDDEN_SIZE]);

static ZERO_WEIGHTS: ZeroWeights = ZeroWeights([0; HIDDEN_SIZE]);

const NO_FEATURE: u16 = u16::MAX;

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug)]
pub struct Accumulator {
    pub vals: [[i16; HIDDEN_SIZE]; 2],
}

impl Accumulator {
    #[inline(always)]
    #[allow(dead_code)]
    pub fn refresh_side_occ(&mut self, piece_on: &[Piece; 64], mut occ: Bitboard, ksq: Square, color: Color) {
        let net = network();
        let side = color as usize;
        self.vals[side] = net.feature_bias.vals;

        while !occ.is_empty() {
            let sq = occ.pop_lsb();
            let piece = piece_on[sq];
            let idx = feature_index_side(piece, sq, ksq, color);
            add_feature_weights(&mut self.vals[side], &net.feature_weights[idx].vals);
        }
    }

    #[inline(always)]
    pub fn apply_delta_from_side(&mut self, src: &Accumulator, side: usize, delta: &FeatureDelta, net: &'static Network) {
        #[cfg(target_arch = "x86_64")]
        if side == 0 && has_avx2() {
            unsafe {
                prefetch_psq_list(net, &delta.adds[1][..delta.add_count[1] as usize]);
                prefetch_psq_list(net, &delta.subs[1][..delta.sub_count[1] as usize]);
            }
        }
        let adds = &delta.adds[side];
        let subs = &delta.subs[side];
        let add_count = delta.add_count[side];
        let sub_count = delta.sub_count[side];
        if add_count == 0 && sub_count == 0 {
            self.vals[side] = src.vals[side];
            return;
        }
        if add_count == 1 && sub_count == 1 {
            let add = &net.feature_weights[adds[0] as usize].vals;
            let sub = &net.feature_weights[subs[0] as usize].vals;
            apply_delta_weights_11_from(&mut self.vals[side], &src.vals[side], add, sub);
            return;
        }
        if add_count == 1 && sub_count == 2 {
            let add = &net.feature_weights[adds[0] as usize].vals;
            let sub1 = &net.feature_weights[subs[0] as usize].vals;
            let sub2 = &net.feature_weights[subs[1] as usize].vals;
            apply_delta_weights_12_from(&mut self.vals[side], &src.vals[side], add, sub1, sub2);
            return;
        }
        let add1 = feature_weights_or_zero(net, adds[0]);
        let add2 = feature_weights_or_zero(net, adds[1]);
        let sub1 = feature_weights_or_zero(net, subs[0]);
        let sub2 = feature_weights_or_zero(net, subs[1]);
        apply_delta_weights_from(&mut self.vals[side], &src.vals[side], add1, add2, sub1, sub2);
    }

    #[inline(always)]
    pub fn apply_combined_delta_from_side(
        &mut self,
        src: &Accumulator,
        side: usize,
        delta: &FeatureDelta,
        weights: &ThreatWeights,
        threat_subs: &[u16],
        threat_adds: &[u16],
        net: &'static Network,
    ) {
        let psq_adds = &delta.adds[side][..delta.add_count[side] as usize];
        let psq_subs = &delta.subs[side][..delta.sub_count[side] as usize];

        if psq_adds.is_empty() && psq_subs.is_empty() && threat_subs.is_empty() && threat_adds.is_empty() {
            self.vals[side] = src.vals[side];
            return;
        }

        #[cfg(target_arch = "x86_64")]
        if has_avx2() {
            unsafe {
                prefetch_psq_list(net, psq_adds);
                prefetch_psq_list(net, psq_subs);
            }
            prefetch_threat_delta(weights, threat_subs, threat_adds);
        }

        apply_combined_delta_simd(
            &mut self.vals[side],
            &src.vals[side],
            net,
            psq_adds,
            psq_subs,
            weights,
            threat_subs,
            threat_adds,
        );
    }
}

#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct FinnyEntry {
    pub vals: [i16; HIDDEN_SIZE],
    pub pieces: [Bitboard; PIECE_NB],
    pub initialized: bool,
}

pub type FinnyTable = [[[FinnyEntry; 2]; NUM_INPUT_BUCKETS]; 2];

#[inline(always)]
fn update_finny_entry(
    entry: &mut FinnyEntry,
    board_pieces: &[Bitboard; PIECE_NB],
    bases: &FeatureBases,
    view: usize,
    net: &'static Network,
    copy_dst: Option<&mut [i16; HIDDEN_SIZE]>,
) {
    if !entry.initialized {
        entry.vals = net.feature_bias.vals;
        entry.pieces = [Bitboard::EMPTY; PIECE_NB];
        entry.initialized = true;
    }
    let mut adds = [MaybeUninit::<u16>::uninit(); 32];
    let mut subs = [MaybeUninit::<u16>::uninit(); 32];
    let mut add_count = 0usize;
    let mut sub_count = 0usize;

    let mask = bases.mask[view];
    for p in 0..PIECE_NB {
        let cur = board_pieces[p];
        let prev = entry.pieces[p];
        if cur == prev {
            continue;
        }
        let piece = Piece::from_index(p);
        let piece_base = bases.base[view] + oriented_piece(piece, Color::from_index(view)) * 64;
        let mut added = cur & !prev;
        while !added.is_empty() {
            let sq = added.pop_lsb();
            adds[add_count].write((piece_base + ((sq as u8 ^ mask) as usize)) as u16);
            add_count += 1;
        }
        let mut removed = prev & !cur;
        while !removed.is_empty() {
            let sq = removed.pop_lsb();
            subs[sub_count].write((piece_base + ((sq as u8 ^ mask) as usize)) as u16);
            sub_count += 1;
        }

        entry.pieces[p] = cur;
    }

    if add_count > 0 || sub_count > 0 {
        let add_slice = unsafe { std::slice::from_raw_parts(adds.as_ptr().cast::<u16>(), add_count) };
        let sub_slice = unsafe { std::slice::from_raw_parts(subs.as_ptr().cast::<u16>(), sub_count) };
        apply_psq_lists(&mut entry.vals, copy_dst, net, add_slice, sub_slice);
    } else if let Some(dst) = copy_dst {
        *dst = entry.vals;
    }
}

#[inline(always)]
pub fn refresh_side_with_finny(
    entry: &mut FinnyEntry,
    board_pieces: &[Bitboard; PIECE_NB],
    bases: &FeatureBases,
    view: usize,
    net: &'static Network,
    dst: &mut [i16; HIDDEN_SIZE],
) {
    update_finny_entry(entry, board_pieces, bases, view, net, Some(dst));
}

#[inline(always)]
pub fn refresh_combined_side_with_finny(
    entry: &mut FinnyEntry,
    board_pieces: &[Bitboard; PIECE_NB],
    bases: &FeatureBases,
    view: usize,
    net: &'static Network,
    weights: &ThreatWeights,
    threat_list: &ThreatList,
    dst: &mut [i16; HIDDEN_SIZE],
) {
    update_finny_entry(entry, board_pieces, bases, view, net, None);
    refresh_threat_combined_simd(dst, &entry.vals, weights, threat_list.as_slice());
}

#[derive(Copy, Clone)]
pub struct FeatureDelta {
    pub adds: [[u16; 2]; 2],
    pub subs: [[u16; 2]; 2],
    pub add_count: [u8; 2],
    pub sub_count: [u8; 2],
}

impl FeatureDelta {
    #[inline(always)]
    pub fn new() -> Self {
        Self {
            adds: [[NO_FEATURE; 2]; 2],
            subs: [[NO_FEATURE; 2]; 2],
            add_count: [0; 2],
            sub_count: [0; 2],
        }
    }

    #[inline(always)]
    pub fn add(&mut self, piece: Piece, sq: Square, bases: &FeatureBases, skip: [bool; 2]) {
        if !skip[0] {
            let view = Color::White as usize;
            self.adds[view][self.add_count[view] as usize] = bases.index(piece, sq, view) as u16;
            self.add_count[view] += 1;
        }
        if !skip[1] {
            let view = Color::Black as usize;
            self.adds[view][self.add_count[view] as usize] = bases.index(piece, sq, view) as u16;
            self.add_count[view] += 1;
        }
    }

    #[inline(always)]
    pub fn sub(&mut self, piece: Piece, sq: Square, bases: &FeatureBases, skip: [bool; 2]) {
        if !skip[0] {
            let view = Color::White as usize;
            self.subs[view][self.sub_count[view] as usize] = bases.index(piece, sq, view) as u16;
            self.sub_count[view] += 1;
        }
        if !skip[1] {
            let view = Color::Black as usize;
            self.subs[view][self.sub_count[view] as usize] = bases.index(piece, sq, view) as u16;
            self.sub_count[view] += 1;
        }
    }

    #[inline(always)]
    pub fn prefetch_side(&self, net: &'static Network, side: usize) {
        #[cfg(target_arch = "x86_64")]
        if has_avx2() {
            unsafe {
                prefetch_psq_list(net, &self.adds[side][..self.add_count[side] as usize]);
                prefetch_psq_list(net, &self.subs[side][..self.sub_count[side] as usize]);
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        let _ = (net, side);
    }
}

#[inline(always)]
fn feature_weights_or_zero(net: &'static Network, idx: u16) -> &'static [i16; HIDDEN_SIZE] {
    if idx == NO_FEATURE {
        &ZERO_WEIGHTS.0
    } else {
        &net.feature_weights[idx as usize].vals
    }
}