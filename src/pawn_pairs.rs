use crate::bitboard::Bitboard;
use crate::board::Board;
use crate::nnue::{ThreatList, perspective_mask};
use crate::types::{Color, Move, MoveType, Piece, PieceType, Square};

pub const PAWN_PAIR_COUNT: usize = 4560;

const ADJACENT_FILES: [u64; 8] = {
    let mut table = [0u64; 8];
    let mut f = 0;
    while f < 8 {
        let file_bb = 0x0101_0101_0101_0101u64 << f;
        let left = if f > 0 { file_bb >> 1 } else { 0 };
        let right = if f < 7 { file_bb << 1 } else { 0 };
        table[f] = left | file_bb | right;
        f += 1;
    }
    table
};

pub struct PawnDiff {
    pub removed: [(Square, Color); 2],
    pub removed_len: usize,
    pub added: Option<(Square, Color)>,
}

#[inline(always)]
pub fn pawn_pair_index(
    mask: u8,
    sq_a: Square,
    color_a: Color,
    sq_b: Square,
    color_b: Color,
    view: Color,
    base_offset: usize,
) -> Option<u16> {
    let a_lbl = (sq_a as u8 ^ mask) as usize;
    let b_lbl = (sq_b as u8 ^ mask) as usize;
    if !(8..56).contains(&a_lbl) || !(8..56).contains(&b_lbl) {
        return None;
    }
    let ca = usize::from(color_a != view);
    let cb = usize::from(color_b != view);
    let id_a = ca * 48 + (a_lbl - 8);
    let id_b = cb * 48 + (b_lbl - 8);
    if id_a == id_b {
        return None;
    }
    let (lo, hi) = if id_a < id_b { (id_a, id_b) } else { (id_b, id_a) };
    Some((base_offset + hi * (hi - 1) / 2 + lo) as u16)
}

#[inline(always)]
fn push_pair_side(
    mask: u8,
    sq_a: Square,
    color_a: Color,
    sq_b: Square,
    color_b: Color,
    view: Color,
    base_offset: usize,
    out: &mut ThreatList,
) {
    if let Some(idx) = pawn_pair_index(mask, sq_a, color_a, sq_b, color_b, view, base_offset) {
        out.push(idx);
    }
}

#[inline(always)]
fn push_pair_both(
    masks: [u8; 2],
    need: [bool; 2],
    sq_a: Square,
    color_a: Color,
    sq_b: Square,
    color_b: Color,
    base_offset: usize,
    out: &mut [ThreatList; 2],
) {
    if need[0] {
        if let Some(idx) = pawn_pair_index(masks[0], sq_a, color_a, sq_b, color_b, Color::White, base_offset) {
            out[0].push(idx);
        }
    }
    if need[1] {
        if let Some(idx) = pawn_pair_index(masks[1], sq_a, color_a, sq_b, color_b, Color::Black, base_offset) {
            out[1].push(idx);
        }
    }
}

pub fn collect_pawn_pairs_side(board: &Board, view: Color, base_offset: usize, out: &mut ThreatList) {
    let mask = perspective_mask(board.king_square(view), view);
    let mut wp = board.pieces[Piece::WhitePawn];
    let bp = board.pieces[Piece::BlackPawn];

    while !wp.is_empty() {
        let sq_a = wp.pop_lsb();
        let file_mask = Bitboard(ADJACENT_FILES[sq_a.file() as usize]);

        let mut w_other = wp & file_mask;
        while !w_other.is_empty() {
            let sq_b = w_other.pop_lsb();
            push_pair_side(mask, sq_a, Color::White, sq_b, Color::White, view, base_offset, out);
        }

        let mut b_other = bp & file_mask;
        while !b_other.is_empty() {
            let sq_b = b_other.pop_lsb();
            push_pair_side(mask, sq_a, Color::White, sq_b, Color::Black, view, base_offset, out);
        }
    }

    let mut bp_iter = bp;
    while !bp_iter.is_empty() {
        let sq_a = bp_iter.pop_lsb();
        let file_mask = Bitboard(ADJACENT_FILES[sq_a.file() as usize]);

        let mut b_other = bp_iter & file_mask;
        while !b_other.is_empty() {
            let sq_b = b_other.pop_lsb();
            push_pair_side(mask, sq_a, Color::Black, sq_b, Color::Black, view, base_offset, out);
        }
    }
}

pub fn collect_pawn_pairs_both(board: &Board, need: [bool; 2], base_offset: usize, out: &mut [ThreatList; 2]) {
    if !need[0] && !need[1] {
        return;
    }
    let masks = [
        perspective_mask(board.king_square(Color::White), Color::White),
        perspective_mask(board.king_square(Color::Black), Color::Black),
    ];
    let mut wp = board.pieces[Piece::WhitePawn];
    let bp = board.pieces[Piece::BlackPawn];

    while !wp.is_empty() {
        let sq_a = wp.pop_lsb();
        let file_mask = Bitboard(ADJACENT_FILES[sq_a.file() as usize]);

        let mut w_other = wp & file_mask;
        while !w_other.is_empty() {
            let sq_b = w_other.pop_lsb();
            push_pair_both(masks, need, sq_a, Color::White, sq_b, Color::White, base_offset, out);
        }

        let mut b_other = bp & file_mask;
        while !b_other.is_empty() {
            let sq_b = b_other.pop_lsb();
            push_pair_both(masks, need, sq_a, Color::White, sq_b, Color::Black, base_offset, out);
        }
    }

    let mut bp_iter = bp;
    while !bp_iter.is_empty() {
        let sq_a = bp_iter.pop_lsb();
        let file_mask = Bitboard(ADJACENT_FILES[sq_a.file() as usize]);

        let mut b_other = bp_iter & file_mask;
        while !b_other.is_empty() {
            let sq_b = b_other.pop_lsb();
            push_pair_both(masks, need, sq_a, Color::Black, sq_b, Color::Black, base_offset, out);
        }
    }
}

#[inline(always)]
pub fn pawn_move_endpoints(m: Move, moving_piece_before: Piece, captured: Piece) -> PawnDiff {
    let mut removed = [(Square::None, Color::White); 2];
    let mut removed_len = 0usize;
    let mut added = None;

    match m.move_type() {
        MoveType::Normal => {
            if moving_piece_before.piece_type() == PieceType::Pawn {
                let c = moving_piece_before.color();
                removed[0] = (m.from(), c);
                removed_len = 1;
                added = Some((m.to(), c));
            }
            if captured != Piece::None && captured.piece_type() == PieceType::Pawn {
                removed[removed_len] = (m.to(), captured.color());
                removed_len += 1;
            }
        }
        MoveType::Promotion => {
            removed[0] = (m.from(), moving_piece_before.color());
            removed_len = 1;
            if captured != Piece::None && captured.piece_type() == PieceType::Pawn {
                removed[1] = (m.to(), captured.color());
                removed_len = 2;
            }
        }
        MoveType::EnPassant => {
            let us = moving_piece_before.color();
            let cap_sq = Square::from_coords(m.to().file(), m.from().rank());
            removed[0] = (m.from(), us);
            removed[1] = (cap_sq, !us);
            removed_len = 2;
            added = Some((m.to(), us));
        }
        MoveType::Castling => {}
    }

    PawnDiff { removed, removed_len, added }
}

pub fn append_move_pawn_pair_diffs_from_pawns(
    mut w_keep: Bitboard,
    mut b_keep: Bitboard,
    m: Move,
    moving_piece_before: Piece,
    captured: Piece,
    board_is_after_move: bool,
    masks: [u8; 2],
    need: [bool; 2],
    base_offset: usize,
    subs: &mut [ThreatList; 2],
    adds: &mut [ThreatList; 2],
) {
    if !need[0] && !need[1] {
        return;
    }

    let diff = pawn_move_endpoints(m, moving_piece_before, captured);
    if diff.removed_len == 0 && diff.added.is_none() {
        return;
    }

    if board_is_after_move {
        if let Some((sq, c)) = diff.added {
            match c {
                Color::White => w_keep.clear(sq),
                Color::Black => b_keep.clear(sq),
            }
        }
    } else {
        for i in 0..diff.removed_len {
            let (sq, c) = diff.removed[i];
            match c {
                Color::White => w_keep.clear(sq),
                Color::Black => b_keep.clear(sq),
            }
        }
    }

    for i in 0..diff.removed_len {
        let (r_sq, r_col) = diff.removed[i];
        let file_mask = Bitboard(ADJACENT_FILES[r_sq.file() as usize]);

        let mut wk = w_keep & file_mask;
        while !wk.is_empty() {
            let sq = wk.pop_lsb();
            push_pair_both(masks, need, r_sq, r_col, sq, Color::White, base_offset, subs);
        }

        let mut bk = b_keep & file_mask;
        while !bk.is_empty() {
            let sq = bk.pop_lsb();
            push_pair_both(masks, need, r_sq, r_col, sq, Color::Black, base_offset, subs);
        }
    }

    if diff.removed_len == 2 {
        let (r0_sq, r0_col) = diff.removed[0];
        let (r1_sq, r1_col) = diff.removed[1];
        if (r0_sq.file() as i8 - r1_sq.file() as i8).abs() <= 1 {
            push_pair_both(masks, need, r0_sq, r0_col, r1_sq, r1_col, base_offset, subs);
        }
    }

    if let Some((a_sq, a_col)) = diff.added {
        let file_mask = Bitboard(ADJACENT_FILES[a_sq.file() as usize]);

        let mut wk = w_keep & file_mask;
        while !wk.is_empty() {
            let sq = wk.pop_lsb();
            push_pair_both(masks, need, a_sq, a_col, sq, Color::White, base_offset, adds);
        }

        let mut bk = b_keep & file_mask;
        while !bk.is_empty() {
            let sq = bk.pop_lsb();
            push_pair_both(masks, need, a_sq, a_col, sq, Color::Black, base_offset, adds);
        }
    }
}

#[allow(dead_code)]
pub fn append_move_pawn_pair_diffs(
    board: &Board,
    m: Move,
    moving_piece_before: Piece,
    captured: Piece,
    board_is_after_move: bool,
    masks: [u8; 2],
    need: [bool; 2],
    base_offset: usize,
    subs: &mut [ThreatList; 2],
    adds: &mut [ThreatList; 2],
) {
    append_move_pawn_pair_diffs_from_pawns(
        board.pieces[Piece::WhitePawn],
        board.pieces[Piece::BlackPawn],
        m,
        moving_piece_before,
        captured,
        board_is_after_move,
        masks,
        need,
        base_offset,
        subs,
        adds,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movegen::generate_legal_moves;
    use std::mem::MaybeUninit;

    fn sorted_pairs(board: &Board, view: Color) -> Vec<u16> {
        let mut list = ThreatList::new();
        collect_pawn_pairs_side(board, view, 0, &mut list);
        let mut v = list.as_slice().to_vec();
        v.sort_unstable();
        v
    }

    fn mirror_fen(fen: &str) -> String {
        let mut parts = fen.split_whitespace();
        let placement = parts.next().unwrap();
        let side = parts.next().unwrap_or("w");
        let ranks: Vec<String> = placement.split('/').map(|rank| rank.chars().rev().collect()).collect();
        format!("{} {side} - - 0 1", ranks.join("/"))
    }

    #[test]
    fn pawn_pairs_bounds_unique_and_mirror_invariant() {
        let fens = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "r2q1rk1/ppp2ppp/2n1bn2/2b1p3/3pP3/3P1N2/PPPN1PPP/R1BQKB1R w KQ - 0 1",
        ];

        for fen in fens {
            let board = Board::from_fen(fen).unwrap();
            let mirrored = Board::from_fen(&mirror_fen(fen)).unwrap();
            for view in [Color::White, Color::Black] {
                let plain = sorted_pairs(&board, view);
                let flipped = sorted_pairs(&mirrored, view);
                assert_eq!(plain, flipped);
                assert!(plain.iter().all(|&idx| (idx as usize) < PAWN_PAIR_COUNT));
                assert!(plain.windows(2).all(|w| w[0] < w[1]));
            }
        }
    }

    #[test]
    fn pawn_pairs_incremental_matches_full_rebuild() {
        let fens = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            "2kr1b1r/pp1qpp2/1np4p/3n1Pp1/3PN2B/2N2Q2/1PP3PP/2KRR3 w - g6 0 12",
        ];

        let mut rng: u64 = 0xCAFE_BABE_1234_5678;
        for fen in fens {
            let mut board = Board::from_fen(fen).unwrap();
            for _ in 0..80 {
                let moves = generate_legal_moves(&board);
                if moves.count == 0 {
                    break;
                }
                for &m in moves.as_slice() {
                    let prev_masks = [
                        perspective_mask(board.king_square(Color::White), Color::White),
                        perspective_mask(board.king_square(Color::Black), Color::Black),
                    ];
                    let moving = board.piece_on[m.from()];
                    let captured = board.piece_on[m.to()];
                    let before = [sorted_pairs(&board, Color::White), sorted_pairs(&board, Color::Black)];

                    let mut subs_pre_buf = MaybeUninit::<[ThreatList; 2]>::uninit();
                    let mut adds_pre_buf = MaybeUninit::<[ThreatList; 2]>::uninit();
                    let subs_pre = ThreatList::init_pair(&mut subs_pre_buf);
                    let adds_pre = ThreatList::init_pair(&mut adds_pre_buf);
                    append_move_pawn_pair_diffs(&board, m, moving, captured, false, prev_masks, [true, true], 0, subs_pre, adds_pre);

                    let undo = board.make_move(m);
                    let after_masks = [
                        perspective_mask(board.king_square(Color::White), Color::White),
                        perspective_mask(board.king_square(Color::Black), Color::Black),
                    ];
                    let after = [sorted_pairs(&board, Color::White), sorted_pairs(&board, Color::Black)];

                    let mut subs_post_buf = MaybeUninit::<[ThreatList; 2]>::uninit();
                    let mut adds_post_buf = MaybeUninit::<[ThreatList; 2]>::uninit();
                    let subs_post = ThreatList::init_pair(&mut subs_post_buf);
                    let adds_post = ThreatList::init_pair(&mut adds_post_buf);
                    append_move_pawn_pair_diffs(&board, m, moving, captured, true, after_masks, [true, true], 0, subs_post, adds_post);

                    for side in 0..2 {
                        if prev_masks[side] == after_masks[side] {
                            let mut sp = subs_pre[side].as_slice().to_vec();
                            let mut sq = subs_post[side].as_slice().to_vec();
                            sp.sort_unstable();
                            sq.sort_unstable();
                            assert_eq!(sp, sq);

                            let mut ap = adds_pre[side].as_slice().to_vec();
                            let mut aq = adds_post[side].as_slice().to_vec();
                            ap.sort_unstable();
                            aq.sort_unstable();
                            assert_eq!(ap, aq);

                            let mut simulated: Vec<u16> = before[side].iter().copied().filter(|x| !sp.contains(x)).collect();
                            simulated.extend_from_slice(&ap);
                            simulated.sort_unstable();
                            assert_eq!(simulated, after[side]);
                        }
                    }

                    board.undo_move(m, undo);
                }
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                board.make_move(moves.get((rng as usize) % moves.count));
                board.reset_accumulator_stack();
            }
        }
    }
}