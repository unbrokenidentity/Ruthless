use super::super::simd::has_avx2;
use super::{ThreatList, ThreatTables, threat_index_fast, threat_tables};
use crate::types::{Move, MoveType, Piece, PieceType, Square};

mod bit {
    pub const WHITE_PAWN: u8 = 0x01;
    pub const BLACK_PAWN: u8 = 0x02;
    pub const KNIGHT: u8 = 0x04;
    pub const BISHOP: u8 = 0x08;
    pub const ROOK: u8 = 0x10;
    pub const QUEEN: u8 = 0x20;
    pub const KING: u8 = 0x40;
}

const PIECE_TO_BIT_LUT: [u8; 16] = [
    bit::WHITE_PAWN,
    bit::KNIGHT,
    bit::BISHOP,
    bit::ROOK,
    bit::QUEEN,
    bit::KING,
    bit::BLACK_PAWN,
    bit::KNIGHT,
    bit::BISHOP,
    bit::ROOK,
    bit::QUEEN,
    bit::KING,
    0,
    0,
    0,
    0,
];

const OUTGOING_INCLUSIONS: [u8; 16] = [
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::ROOK,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    0,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::ROOK,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    0,
    0,
    0,
    0,
    0,
];

const INCOMING_INCLUSIONS: [u8; 16] = [
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::KNIGHT | bit::QUEEN,
    0,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::WHITE_PAWN | bit::BLACK_PAWN | bit::KNIGHT | bit::BISHOP | bit::ROOK | bit::QUEEN,
    bit::KNIGHT | bit::QUEEN,
    0,
    0,
    0,
    0,
    0,
];

const OUTGOING_THREATS: [u64; 16] = [
    0x0200_0000_0000_0200,
    0x0101_0101_0101_0101,
    0xFE00_FE00_FE00_FE00,
    0x00FE_00FE_00FE_00FE,
    0xFEFE_FEFE_FEFE_FEFE,
    0,
    0x0000_0200_0200_0000,
    0x0101_0101_0101_0101,
    0xFE00_FE00_FE00_FE00,
    0x00FE_00FE_00FE_00FE,
    0xFEFE_FEFE_FEFE_FEFE,
    0,
    0,
    0,
    0,
    0,
];

const HORS: u8 = bit::KNIGHT;
const ORTH: u8 = bit::QUEEN | bit::ROOK;
const DIAG: u8 = bit::QUEEN | bit::BISHOP;
const WPNR: u8 = DIAG | bit::WHITE_PAWN;
const BPNR: u8 = DIAG | bit::BLACK_PAWN;
const INVALID_SLIDER: u8 = 0x80;

#[repr(align(64))]
struct Aligned64([u8; 64]);

static INCOMING_THREATS_MASK: Aligned64 = Aligned64([
    HORS, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH,
    HORS, BPNR, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG,
    HORS, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH,
    HORS, WPNR, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG,
    HORS, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH,
    HORS, WPNR, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG,
    HORS, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH,
    HORS, BPNR, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG,
]);

static INCOMING_SLIDERS_MASK: Aligned64 = Aligned64([
    INVALID_SLIDER, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH,
    INVALID_SLIDER, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG,
    INVALID_SLIDER, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH,
    INVALID_SLIDER, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG,
    INVALID_SLIDER, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH,
    INVALID_SLIDER, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG,
    INVALID_SLIDER, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH, ORTH,
    INVALID_SLIDER, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG, DIAG,
]);

const PERMUTATION: [[u8; 64]; 64] = {
    const OFFSETS: [i32; 64] = [
        0x1F, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70,
        0x21, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x12, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0xF2, 0xF1, 0xE2, 0xD3, 0xC4, 0xB5, 0xA6, 0x97,
        0xE1, 0xF0, 0xE0, 0xD0, 0xC0, 0xB0, 0xA0, 0x90,
        0xDF, 0xEF, 0xDE, 0xCD, 0xBC, 0xAB, 0x9A, 0x89,
        0xEE, 0xFF, 0xFE, 0xFD, 0xFC, 0xFB, 0xFA, 0xF9,
        0x0E, 0x0F, 0x1E, 0x2D, 0x3C, 0x4B, 0x5A, 0x69,
    ];
    let mut table = [[0u8; 64]; 64];
    let mut focus = 0usize;
    while focus < 64 {
        let wide_focus = (focus as i32) + ((focus as i32) & 0x38);
        let mut i = 0usize;
        while i < 64 {
            let wide_result = OFFSETS[i].wrapping_add(wide_focus);
            let result = ((wide_result & 0x70) >> 1) | (wide_result & 0x07);
            table[focus][i] = if (wide_result & 0x88) == 0 { result as u8 } else { 0x80 };
            i += 1;
        }
        focus += 1;
    }
    table
};

static PERM_QUARTERS: [[Aligned64; 4]; 64] = {
    let mut table = [const { [const { Aligned64([0x80; 64]) }; 4] }; 64];
    let mut focus = 0usize;
    while focus < 64 {
        let mut i = 0usize;
        while i < 64 {
            let sq = PERMUTATION[focus][i];
            if sq < 64 {
                let q = (sq >> 4) as usize;
                table[focus][q].0[i] = sq & 15;
            }
            i += 1;
        }
        focus += 1;
    }
    table
};

#[inline(always)]
const fn bit_ray_fill(mut br: u64) -> u64 {
    br = br.wrapping_add(0x7E7E_7E7E_7E7E_7E7E) & 0x8080_8080_8080_8080;
    br.wrapping_sub(br >> 7)
}

#[inline(always)]
fn closest_occupied(occupied: u64) -> u64 {
    let o = occupied | 0x8181_8181_8181_8181;
    (o ^ o.wrapping_sub(0x0303_0303_0303_0303)) & occupied
}

struct RayScan {
    closest: u64,
    outgoing: u64,
    incoming: u64,
    sliders: u64,
    non_king_bits: u64,
}

#[inline(always)]
fn scan_rays_scalar(perm: &[u8; 64], board_bits: &[u8; 64], focus_piece: Piece) -> RayScan {
    let mut occupied = 0u64;
    let mut out_ok = 0u64;
    let mut in_ok = 0u64;
    let mut sliders_ok = 0u64;
    let mut non_king_bits = 0u64;

    let out_inc = OUTGOING_INCLUSIONS[focus_piece as usize];
    let in_inc = INCOMING_INCLUSIONS[focus_piece as usize];

    for i in 0..64 {
        let sq = perm[i];
        if sq < 64 {
            let b = board_bits[sq as usize];
            if b != 0 {
                let bit_i = 1u64 << i;
                occupied |= bit_i;
                if (b & out_inc) != 0 {
                    out_ok |= bit_i;
                }
                if (b & INCOMING_THREATS_MASK.0[i] & in_inc) != 0 {
                    in_ok |= bit_i;
                }
                if (b & INCOMING_SLIDERS_MASK.0[i]) != 0 {
                    sliders_ok |= bit_i;
                }
                if (b & !bit::KING) != 0 {
                    non_king_bits |= bit_i;
                }
            }
        }
    }

    let closest = closest_occupied(occupied);
    RayScan {
        closest,
        outgoing: OUTGOING_THREATS[focus_piece as usize] & out_ok & closest,
        incoming: in_ok & closest,
        sliders: sliders_ok & closest,
        non_king_bits,
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn mailbox_to_bits_avx2(mailbox: &[Piece; 64], out: &mut [u8; 64]) {
    use std::arch::x86_64::*;
    unsafe {
        let lut = _mm256_setr_epi8(
            bit::WHITE_PAWN as i8,
            bit::KNIGHT as i8,
            bit::BISHOP as i8,
            bit::ROOK as i8,
            bit::QUEEN as i8,
            bit::KING as i8,
            bit::BLACK_PAWN as i8,
            bit::KNIGHT as i8,
            bit::BISHOP as i8,
            bit::ROOK as i8,
            bit::QUEEN as i8,
            bit::KING as i8,
            0,
            0,
            0,
            0,
            bit::WHITE_PAWN as i8,
            bit::KNIGHT as i8,
            bit::BISHOP as i8,
            bit::ROOK as i8,
            bit::QUEEN as i8,
            bit::KING as i8,
            bit::BLACK_PAWN as i8,
            bit::KNIGHT as i8,
            bit::BISHOP as i8,
            bit::ROOK as i8,
            bit::QUEEN as i8,
            bit::KING as i8,
            0,
            0,
            0,
            0,
        );
        let p_lo = _mm256_loadu_si256(mailbox.as_ptr() as *const __m256i);
        let p_hi = _mm256_loadu_si256(mailbox.as_ptr().add(32) as *const __m256i);
        _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, _mm256_shuffle_epi8(lut, p_lo));
        _mm256_storeu_si256(out.as_mut_ptr().add(32) as *mut __m256i, _mm256_shuffle_epi8(lut, p_hi));
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn scan_rays_avx2(focus: Square, board_bits: &[u8; 64], focus_piece: Piece) -> RayScan {
    use std::arch::x86_64::*;
    unsafe {
        let bp = board_bits.as_ptr() as *const __m128i;
        let m0 = _mm256_broadcastsi128_si256(_mm_loadu_si128(bp));
        let m1 = _mm256_broadcastsi128_si256(_mm_loadu_si128(bp.add(1)));
        let m2 = _mm256_broadcastsi128_si256(_mm_loadu_si128(bp.add(2)));
        let m3 = _mm256_broadcastsi128_si256(_mm_loadu_si128(bp.add(3)));

        let pq = &PERM_QUARTERS[focus as usize];
        let pq0 = pq[0].0.as_ptr() as *const __m256i;
        let pq1 = pq[1].0.as_ptr() as *const __m256i;
        let pq2 = pq[2].0.as_ptr() as *const __m256i;
        let pq3 = pq[3].0.as_ptr() as *const __m256i;

        let b_lo = _mm256_or_si256(
            _mm256_or_si256(
                _mm256_shuffle_epi8(m0, _mm256_load_si256(pq0)),
                _mm256_shuffle_epi8(m1, _mm256_load_si256(pq1)),
            ),
            _mm256_or_si256(
                _mm256_shuffle_epi8(m2, _mm256_load_si256(pq2)),
                _mm256_shuffle_epi8(m3, _mm256_load_si256(pq3)),
            ),
        );
        let b_hi = _mm256_or_si256(
            _mm256_or_si256(
                _mm256_shuffle_epi8(m0, _mm256_load_si256(pq0.add(1))),
                _mm256_shuffle_epi8(m1, _mm256_load_si256(pq1.add(1))),
            ),
            _mm256_or_si256(
                _mm256_shuffle_epi8(m2, _mm256_load_si256(pq2.add(1))),
                _mm256_shuffle_epi8(m3, _mm256_load_si256(pq3.add(1))),
            ),
        );

        let zero = _mm256_setzero_si256();
        let nz_mask = |v0: __m256i, v1: __m256i| -> u64 {
            let m0 = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(v0, zero)) as u32) as u64;
            let m1 = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(v1, zero)) as u32) as u64;
            !(m0 | (m1 << 32))
        };

        let occupied = nz_mask(b_lo, b_hi);
        let closest = closest_occupied(occupied);

        let out_inc = _mm256_set1_epi8(OUTGOING_INCLUSIONS[focus_piece as usize] as i8);
        let out_ok = nz_mask(_mm256_and_si256(b_lo, out_inc), _mm256_and_si256(b_hi, out_inc));

        let in_inc = _mm256_set1_epi8(INCOMING_INCLUSIONS[focus_piece as usize] as i8);
        let in_m_lo = _mm256_load_si256(INCOMING_THREATS_MASK.0.as_ptr() as *const __m256i);
        let in_m_hi = _mm256_load_si256(INCOMING_THREATS_MASK.0.as_ptr().add(32) as *const __m256i);
        let in_ok = nz_mask(
            _mm256_and_si256(_mm256_and_si256(b_lo, in_m_lo), in_inc),
            _mm256_and_si256(_mm256_and_si256(b_hi, in_m_hi), in_inc),
        );

        let sl_m_lo = _mm256_load_si256(INCOMING_SLIDERS_MASK.0.as_ptr() as *const __m256i);
        let sl_m_hi = _mm256_load_si256(INCOMING_SLIDERS_MASK.0.as_ptr().add(32) as *const __m256i);
        let sliders_ok = nz_mask(_mm256_and_si256(b_lo, sl_m_lo), _mm256_and_si256(b_hi, sl_m_hi));

        let nk_mask = _mm256_set1_epi8((!bit::KING) as i8);
        let non_king_bits = nz_mask(_mm256_and_si256(b_lo, nk_mask), _mm256_and_si256(b_hi, nk_mask));

        RayScan {
            closest,
            outgoing: OUTGOING_THREATS[focus_piece as usize] & out_ok & closest,
            incoming: in_ok & closest,
            sliders: sliders_ok & closest,
            non_king_bits,
        }
    }
}

#[inline(always)]
fn mailbox_to_bits(mailbox: &[Piece; 64]) -> [u8; 64] {
    let mut out = [0u8; 64];
    #[cfg(target_arch = "x86_64")]
    if has_avx2() {
        unsafe { mailbox_to_bits_avx2(mailbox, &mut out) };
        return out;
    }
    for i in 0..64 {
        out[i] = PIECE_TO_BIT_LUT[(mailbox[i] as usize) & 15];
    }
    out
}

#[inline(always)]
fn scan_rays(focus: Square, board_bits: &[u8; 64], focus_piece: Piece) -> RayScan {
    #[cfg(target_arch = "x86_64")]
    if has_avx2() {
        return unsafe { scan_rays_avx2(focus, board_bits, focus_piece) };
    }
    scan_rays_scalar(&PERMUTATION[focus as usize], board_bits, focus_piece)
}

#[inline(always)]
fn push_threat_both(
    tables: &'static ThreatTables,
    masks: [u8; 2],
    need: [bool; 2],
    attacker: Piece,
    from: Square,
    victim: Piece,
    to: Square,
    out: &mut [ThreatList; 2],
) {
    if need[0] {
        if let Some(idx) = threat_index_fast(tables, 0, masks[0], attacker, from, victim, to) {
            out[0].push(idx);
        }
    }
    if need[1] {
        if let Some(idx) = threat_index_fast(tables, 1, masks[1], attacker, from, victim, to) {
            out[1].push(idx);
        }
    }
}

#[inline(always)]
fn update_threats_for_piece<const PUT: bool, const CHANGES_OCC: bool>(
    tables: &'static ThreatTables,
    masks: [u8; 2],
    need: [bool; 2],
    mailbox: &[Piece; 64],
    board_bits: &[u8; 64],
    piece: Piece,
    focus: Square,
    subs: &mut [ThreatList; 2],
    adds: &mut [ThreatList; 2],
) {
    let perm = &PERMUTATION[focus as usize];
    let scan = scan_rays(focus, board_bits, piece);

    let focus_out = if PUT { &mut *adds } else { &mut *subs };
    if piece.piece_type() != PieceType::King {
        let mut m = scan.outgoing;
        while m != 0 {
            let idx = m.trailing_zeros() as usize;
            m &= m - 1;
            let to_sq = Square::new(perm[idx]);
            let victim = mailbox[to_sq as usize];
            push_threat_both(tables, masks, need, piece, focus, victim, to_sq, focus_out);
        }

        let mut m = scan.incoming;
        while m != 0 {
            let idx = m.trailing_zeros() as usize;
            m &= m - 1;
            let from_sq = Square::new(perm[idx]);
            let attacker = mailbox[from_sq as usize];
            push_threat_both(tables, masks, need, attacker, from_sq, piece, focus, focus_out);
        }
    }

    if CHANGES_OCC {
        let slider_victims = (scan.closest & scan.non_king_bits & 0xFEFE_FEFE_FEFE_FEFE).rotate_right(32);
        let valid = bit_ray_fill(slider_victims) & bit_ray_fill(scan.sliders);
        let mut s_mask = scan.sliders & valid;
        let mut v_mask = slider_victims & valid;

        let disc_out = if PUT { subs } else { adds };
        while s_mask != 0 && v_mask != 0 {
            let s_idx = s_mask.trailing_zeros() as usize;
            s_mask &= s_mask - 1;
            let v_idx = ((v_mask.trailing_zeros() as usize) + 32) & 63;
            v_mask &= v_mask - 1;
            let s_sq = Square::new(perm[s_idx]);
            let v_sq = Square::new(perm[v_idx]);
            let s_pc = mailbox[s_sq as usize];
            let v_pc = mailbox[v_sq as usize];
            push_threat_both(tables, masks, need, s_pc, s_sq, v_pc, v_sq, disc_out);
        }
    }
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

pub fn collect_move_threat_diffs(
    prev_mailbox: &[Piece; 64],
    m: Move,
    captured: Piece,
    masks: [u8; 2],
    need: [bool; 2],
    subs: &mut [ThreatList; 2],
    adds: &mut [ThreatList; 2],
) {
    if !need[0] && !need[1] {
        return;
    }

    let tables = threat_tables();
    let mut board = *prev_mailbox;
    let mut board_bits = mailbox_to_bits(&board);
    let from = m.from();
    let to = m.to();
    let move_type = m.move_type();
    let moved = board[from as usize];
    let us = moved.color();

    update_threats_for_piece::<false, true>(tables, masks, need, &board, &board_bits, moved, from, subs, adds);
    board[from as usize] = Piece::None;
    board_bits[from as usize] = 0;

    if move_type != MoveType::Castling && captured != Piece::None {
        update_threats_for_piece::<false, false>(tables, masks, need, &board, &board_bits, captured, to, subs, adds);
        let landed = if move_type == MoveType::Promotion {
            Piece::new(us, m.promo_type())
        } else {
            moved
        };
        board[to as usize] = landed;
        board_bits[to as usize] = PIECE_TO_BIT_LUT[landed as usize];
        update_threats_for_piece::<true, false>(tables, masks, need, &board, &board_bits, landed, to, subs, adds);
        return;
    }

    match move_type {
        MoveType::EnPassant => {
            let cap_sq = Square::from_coords(to.file(), from.rank());
            let cap_pawn = Piece::new(!us, PieceType::Pawn);
            update_threats_for_piece::<false, true>(tables, masks, need, &board, &board_bits, cap_pawn, cap_sq, subs, adds);
            board[cap_sq as usize] = Piece::None;
            board_bits[cap_sq as usize] = 0;
        }
        MoveType::Castling => {
            let (rook_from, _) = castling_rook_squares(to);
            let rook = board[rook_from as usize];
            update_threats_for_piece::<false, true>(tables, masks, need, &board, &board_bits, rook, rook_from, subs, adds);
            board[rook_from as usize] = Piece::None;
            board_bits[rook_from as usize] = 0;
        }
        _ => {}
    }

    let landed = if move_type == MoveType::Promotion {
        Piece::new(us, m.promo_type())
    } else {
        moved
    };
    board[to as usize] = landed;
    board_bits[to as usize] = PIECE_TO_BIT_LUT[landed as usize];
    update_threats_for_piece::<true, true>(tables, masks, need, &board, &board_bits, landed, to, subs, adds);

    if move_type == MoveType::Castling {
        let (_, rook_to) = castling_rook_squares(to);
        let rook = Piece::new(us, PieceType::Rook);
        board[rook_to as usize] = rook;
        board_bits[rook_to as usize] = PIECE_TO_BIT_LUT[rook as usize];
        update_threats_for_piece::<true, true>(tables, masks, need, &board, &board_bits, rook, rook_to, subs, adds);
    }
}