use super::MovePicker;
use crate::bitboard::Bitboard;
use crate::board::Board;
use crate::eval::PIECE_VALUES;
use crate::search::{ContHist, MAX_PLY, MainHistory};
use crate::types::{Move, MoveType, Piece, PieceType};

impl MovePicker {
    pub(super) fn score_noisy(&mut self, board: &Board, noisy_history: &[[[[i16; 2]; 6]; 64]; 12]) {
        if self.moves.count == 0 {
            return;
        }

        if self.moves.count == 1 {
            self.scores[0].write(0);
            if !self.qsearch {
                let m = self.moves.get(0);
                let attacker = board.piece_on[m.from()] as usize;
                let hist_victim = match m.move_type() {
                    MoveType::EnPassant => PieceType::Pawn as usize,
                    MoveType::Promotion => match board.piece_on[m.to()].piece_type() {
                        PieceType::None => PieceType::Pawn as usize,
                        pt => pt as usize,
                    },
                    _ => board.piece_on[m.to()].piece_type() as usize,
                };
                if attacker < 12 && hist_victim < 6 {
                    let to_threatened = self.pawn_threats(board).contains(m.to()) as usize;
                    self.hists[0].write(noisy_history[attacker][m.to() as usize][hist_victim][to_threatened] as i32);
                } else {
                    self.hists[0].write(0);
                }
            }
            return;
        }

        let pawn_threats = self.pawn_threats(board);

        for i in 0..self.moves.count {
            let m = self.moves.get(i);
            let attacker = board.piece_on[m.from()];
            let captured = board.piece_on[m.to()];
            let (victim_pt, hist_victim) = match m.move_type() {
                MoveType::EnPassant => (PieceType::Pawn, PieceType::Pawn as usize),
                MoveType::Promotion => {
                    let cap_pt = captured.piece_type();
                    let hv = if cap_pt == PieceType::None { PieceType::Pawn as usize } else { cap_pt as usize };
                    (m.promo_type(), hv)
                }
                _ => {
                    let pt = captured.piece_type();
                    (pt, pt as usize)
                }
            };

            let to_threatened = pawn_threats.contains(m.to()) as usize;
            let attacker_idx = attacker as usize;
            let victim_idx = victim_pt as usize;

            if attacker_idx < 12 && victim_idx < 6 {
                let mvv_lva = PIECE_VALUES[victim_idx] * 12 - PIECE_VALUES[attacker.piece_type() as usize];
                let hist = noisy_history[attacker_idx][m.to() as usize][hist_victim][to_threatened] as i32;
                let mut score = mvv_lva + hist / 4;

                if m.move_type() == MoveType::Promotion && m.promo_type() == PieceType::Queen {
                    score += 3000;
                }

                self.scores[i].write(score);
                if !self.qsearch {
                    self.hists[i].write(hist);
                }
            } else {
                self.scores[i].write(0);
                if !self.qsearch {
                    self.hists[i].write(0);
                }
            }
        }
    }

    fn collect_cont_slices<'a>(
        conthist: &'a ContHist,
        ply: u8,
        played_pieces: &[Piece; MAX_PLY],
        played_moves: &[Move; MAX_PLY],
    ) -> ([&'a [[i16; 64]; 12]; 4], usize) {
        let offsets = [1usize, 2, 4, 6];
        let ply_idx = ply as usize;
        let mut cont_slices: [&[[i16; 64]; 12]; 4] = [&conthist[0][0][0]; 4];
        let mut cont_len = 0usize;
        for (layer, &offset) in offsets.iter().enumerate() {
            if ply_idx >= offset {
                let prev_idx = ply_idx - offset;
                let prev_piece = played_pieces[prev_idx];
                let prev_move = played_moves[prev_idx];
                if prev_piece != Piece::None && prev_move != Move::NULL {
                    cont_slices[cont_len] = &conthist[layer][prev_piece as usize][prev_move.to() as usize];
                    cont_len += 1;
                }
            }
        }
        (cont_slices, cont_len)
    }

    #[inline(always)]
    fn score_quiets_with<const CONT_LEN: usize, const CHECKS_ONLY: bool>(
        &mut self,
        board: &Board,
        start: usize,
        history: &MainHistory,
        pawn_history: &[[[i16; 64]; 12]; 512],
        cont_slices: [&[[i16; 64]; 12]; 4],
        check_squares: &[Bitboard; 6],
    ) {
        let us = board.side_to_move as usize;
        let pawn_threats = self.pawn_threats(board);
        let p_idx = (board.pawn_hash as usize) & 511;

        for i in start..self.moves.count {
            let m = self.moves.get(i);
            let from = m.from();
            let to = m.to();
            let piece = board.piece_on[from];
            let pt = piece.piece_type();
            let from_threat = pawn_threats.contains(from) as usize;
            let to_threat = pawn_threats.contains(to) as usize;

            debug_assert!(from.is_valid() && to.is_valid() && (piece as usize) < 12);
            let mut hist = unsafe {
                *history
                    .get_unchecked(us)
                    .get_unchecked(from_threat)
                    .get_unchecked(to_threat)
                    .get_unchecked(from as usize)
                    .get_unchecked(to as usize) as i32
                    + *pawn_history.get_unchecked(p_idx).get_unchecked(piece as usize).get_unchecked(to as usize) as i32
            };

            if CONT_LEN >= 1 {
                hist += unsafe { *cont_slices[0].get_unchecked(piece as usize).get_unchecked(to as usize) } as i32;
            }
            if CONT_LEN >= 2 {
                hist += unsafe { *cont_slices[1].get_unchecked(piece as usize).get_unchecked(to as usize) } as i32;
            }
            if CONT_LEN >= 3 {
                hist += unsafe { *cont_slices[2].get_unchecked(piece as usize).get_unchecked(to as usize) } as i32;
            }
            if CONT_LEN >= 4 {
                hist += unsafe { *cont_slices[3].get_unchecked(piece as usize).get_unchecked(to as usize) } as i32;
            }

            if CHECKS_ONLY {
                self.scores[i].write(hist + 2000);
                self.hists[i].write((hist << 1) | 1);
                continue;
            }

            let mut score = hist;
            let is_threatened_to = to_threat == 1;
            let gives_check = if m.move_type() == MoveType::Castling {
                board.gives_direct_check(m)
            } else {
                check_squares[pt as usize].contains(to)
            };
            if !is_threatened_to && gives_check {
                score += 2000;
            }
            if from_threat == 1 && !is_threatened_to {
                score += 2000;
            }
            if is_threatened_to {
                score -= if pt != PieceType::Pawn { 2500 } else { 1000 };
            }

            self.scores[i].write(score);
            self.hists[i].write((hist << 1) | (gives_check as i32));
        }
    }

    pub(super) fn score_quiets(
        &mut self,
        board: &Board,
        history: &MainHistory,
        pawn_history: &[[[i16; 64]; 12]; 512],
        conthist: &ContHist,
        ply: u8,
        played_pieces: &[Piece; MAX_PLY],
        played_moves: &[Move; MAX_PLY],
    ) {
        let start = self.bad_noisy_count;
        if self.moves.count == start {
            return;
        }

        let mut write = start;
        for read in start..self.moves.count {
            let m = self.moves.get(read);
            if m == self.tt_move || m == self.killers[0] || m == self.killers[1] || m == self.counter_move {
                continue;
            }
            if write != read {
                self.moves.set(write, m);
            }
            write += 1;
        }
        self.moves.count = write;
        if write == start {
            return;
        }

        let (cont_slices, cont_len) = Self::collect_cont_slices(conthist, ply, played_pieces, played_moves);
        let check_squares = *self.check_squares.get_or_insert_with(|| board.check_squares());

        match cont_len {
            0 => self.score_quiets_with::<0, false>(board, start, history, pawn_history, cont_slices, &check_squares),
            1 => self.score_quiets_with::<1, false>(board, start, history, pawn_history, cont_slices, &check_squares),
            2 => self.score_quiets_with::<2, false>(board, start, history, pawn_history, cont_slices, &check_squares),
            3 => self.score_quiets_with::<3, false>(board, start, history, pawn_history, cont_slices, &check_squares),
            _ => self.score_quiets_with::<4, false>(board, start, history, pawn_history, cont_slices, &check_squares),
        }
    }

    pub(super) fn score_quiet_checks_only(
        &mut self,
        board: &Board,
        history: &MainHistory,
        pawn_history: &[[[i16; 64]; 12]; 512],
        conthist: &ContHist,
        ply: u8,
        played_pieces: &[Piece; MAX_PLY],
        played_moves: &[Move; MAX_PLY],
    ) {
        let start = self.bad_noisy_count;
        if self.moves.count == start {
            return;
        }

        let check_squares = *self.check_squares.get_or_insert_with(|| board.check_squares());
        let mut write = start;
        for read in start..self.moves.count {
            let m = self.moves.get(read);
            if m == self.tt_move || m == self.killers[0] || m == self.killers[1] || m == self.counter_move {
                continue;
            }
            let gives_check = if m.move_type() == MoveType::Castling {
                board.gives_direct_check(m)
            } else {
                let pt = board.piece_on[m.from()].piece_type();
                pt != PieceType::None && check_squares[pt as usize].contains(m.to())
            };
            if !gives_check {
                continue;
            }
            if write != read {
                self.moves.set(write, m);
            }
            write += 1;
        }
        self.moves.count = write;
        if write == start {
            return;
        }

        let (cont_slices, cont_len) = Self::collect_cont_slices(conthist, ply, played_pieces, played_moves);
        match cont_len {
            0 => self.score_quiets_with::<0, true>(board, start, history, pawn_history, cont_slices, &check_squares),
            1 => self.score_quiets_with::<1, true>(board, start, history, pawn_history, cont_slices, &check_squares),
            2 => self.score_quiets_with::<2, true>(board, start, history, pawn_history, cont_slices, &check_squares),
            3 => self.score_quiets_with::<3, true>(board, start, history, pawn_history, cont_slices, &check_squares),
            _ => self.score_quiets_with::<4, true>(board, start, history, pawn_history, cont_slices, &check_squares),
        }
    }
}