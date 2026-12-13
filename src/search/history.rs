use super::{CORR_ENTRIES, MATE_SCORE, MAX_PLY, Searcher};
use crate::bitboard::Bitboard;
use crate::board::{Board, noisy_victim_index};
use crate::types::{Move, MoveType, Piece, PieceType};

const CONT_OFFSETS: [usize; 4] = [1, 2, 4, 6];

#[inline(always)]
pub(super) fn update_history_i16(val: &mut i16, bonus: i32) {
    let clamped = bonus.clamp(-1600, 1600);
    let update = clamped - (*val as i32 * clamped.abs()) / 16384;
    *val = (*val as i32 + update).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
}

#[inline(always)]
pub(super) fn update_corr(val: &mut i16, bonus: i32) {
    *val += (bonus - (*val as i32 * bonus.abs()) / 16384) as i16;
}

impl Searcher {
    #[inline(always)]
    pub(super) fn prefetch_corr(&self, board: &Board) {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            use std::arch::x86_64::{_MM_HINT_T0, _mm_prefetch};
            let side = board.side_to_move as usize;
            let p_idx = (board.pawn_hash as usize) & (CORR_ENTRIES - 1);
            let w_np_idx = (board.non_pawn_hash[0] as usize) & (CORR_ENTRIES - 1);
            let b_np_idx = (board.non_pawn_hash[1] as usize) & (CORR_ENTRIES - 1);
            _mm_prefetch(self.pawn_corr[side].as_ptr().add(p_idx) as *const i8, _MM_HINT_T0);
            _mm_prefetch(self.non_pawn_corr[0][side].as_ptr().add(w_np_idx) as *const i8, _MM_HINT_T0);
            _mm_prefetch(self.non_pawn_corr[1][side].as_ptr().add(b_np_idx) as *const i8, _MM_HINT_T0);
        }
        #[cfg(not(target_arch = "x86_64"))]
        let _ = board;
    }

    #[inline(always)]
    pub(super) fn corrected_eval(&self, board: &Board, ply: u8, raw: i32) -> i32 {
        let side = board.side_to_move as usize;

        let p_idx = (board.pawn_hash as usize) & (CORR_ENTRIES - 1);
        let w_np_idx = (board.non_pawn_hash[0] as usize) & (CORR_ENTRIES - 1);
        let b_np_idx = (board.non_pawn_hash[1] as usize) & (CORR_ENTRIES - 1);

        let (pawn_term, np_term) = unsafe {
            let p = *self.pawn_corr.get_unchecked(side).get_unchecked(p_idx) as i32;
            let w = *self.non_pawn_corr.get_unchecked(0).get_unchecked(side).get_unchecked(w_np_idx) as i32;
            let b = *self.non_pawn_corr.get_unchecked(1).get_unchecked(side).get_unchecked(b_np_idx) as i32;
            (p, w + b)
        };

        let mut cont_term = 0i32;
        let ply_idx = ply as usize;
        if ply_idx >= 1 {
            let p1_piece = self.played_pieces[ply_idx - 1];
            let p1_move = self.played_moves[ply_idx - 1];

            if p1_piece != Piece::None && p1_move != Move::NULL {
                let p1_pt = p1_piece.piece_type() as usize;
                let p1_to = p1_move.to() as usize;
                if ply_idx >= 2 {
                    let p2_piece = self.played_pieces[ply_idx - 2];
                    let p2_move = self.played_moves[ply_idx - 2];
                    if p2_piece != Piece::None && p2_move != Move::NULL {
                        cont_term += unsafe {
                            *self
                                .cont_corr
                                .get_unchecked(p2_piece.piece_type() as usize)
                                .get_unchecked(p2_move.to() as usize)
                                .get_unchecked(p1_pt)
                                .get_unchecked(p1_to)
                        } as i32;
                    }
                }
                if ply_idx >= 4 {
                    let p4_piece = self.played_pieces[ply_idx - 4];
                    let p4_move = self.played_moves[ply_idx - 4];
                    if p4_piece != Piece::None && p4_move != Move::NULL {
                        cont_term += unsafe {
                            *self
                                .cont_corr
                                .get_unchecked(p4_piece.piece_type() as usize)
                                .get_unchecked(p4_move.to() as usize)
                                .get_unchecked(p1_pt)
                                .get_unchecked(p1_to)
                        } as i32;
                    }
                }
            }
        }
        let total_bonus = pawn_term + np_term + cont_term;
        let limit = self.corr_limit;
        let mut eval = raw + (total_bonus / 512).clamp(-limit, limit);

        eval = eval * (200 - board.halfmove_clock as i32) / 200;
        eval.clamp(-MATE_SCORE + 100, MATE_SCORE - 100)
    }

    pub(super) fn update_corrhist(&mut self, board: &Board, ply: u8, depth: u8, diff: i32) {
        let bonus = (self.corr_weight * (depth as i32) * diff / 128).clamp(-1200, 1200);
        let side = board.side_to_move as usize;

        let p_idx = (board.pawn_hash as usize) & (CORR_ENTRIES - 1);
        let w_np_idx = (board.non_pawn_hash[0] as usize) & (CORR_ENTRIES - 1);
        let b_np_idx = (board.non_pawn_hash[1] as usize) & (CORR_ENTRIES - 1);

        update_corr(&mut self.pawn_corr[side][p_idx], bonus);
        update_corr(&mut self.non_pawn_corr[0][side][w_np_idx], bonus);
        update_corr(&mut self.non_pawn_corr[1][side][b_np_idx], bonus);

        let ply_idx = ply as usize;
        if ply_idx >= 1 {
            let p1_piece = self.played_pieces[ply_idx - 1];
            let p1_move = self.played_moves[ply_idx - 1];

            if p1_piece != Piece::None && p1_move != Move::NULL {
                let p1_pt = p1_piece.piece_type() as usize;
                let p1_to = p1_move.to() as usize;
                if ply_idx >= 2 {
                    let p2_piece = self.played_pieces[ply_idx - 2];
                    let p2_move = self.played_moves[ply_idx - 2];
                    if p2_piece != Piece::None && p2_move != Move::NULL {
                        update_corr(
                            &mut self.cont_corr[p2_piece.piece_type() as usize][p2_move.to() as usize][p1_pt][p1_to],
                            bonus,
                        );
                    }
                }
                if ply_idx >= 4 {
                    let p4_piece = self.played_pieces[ply_idx - 4];
                    let p4_move = self.played_moves[ply_idx - 4];
                    if p4_piece != Piece::None && p4_move != Move::NULL {
                        update_corr(
                            &mut self.cont_corr[p4_piece.piece_type() as usize][p4_move.to() as usize][p1_pt][p1_to],
                            bonus,
                        );
                    }
                }
            }
        }
    }

    #[inline(always)]
    pub(super) fn get_conthist(&self, board: &Board, ply: u8, m: Move) -> i32 {
        let cur_pt = board.piece_on[m.from()].piece_type() as usize;
        if cur_pt >= 6 {
            return 0;
        }
        let cur_to = m.to() as usize;
        let mut score = 0;
        let ply_idx = ply as usize;
        for (layer, &offset) in CONT_OFFSETS.iter().enumerate() {
            if ply_idx >= offset {
                let prev_idx = ply_idx - offset;
                let prev_piece = self.played_pieces[prev_idx];
                let prev_move = self.played_moves[prev_idx];
                if prev_piece != Piece::None && prev_move != Move::NULL {
                    score += unsafe {
                        *self
                            .conthist
                            .get_unchecked(layer)
                            .get_unchecked(prev_piece.piece_type() as usize)
                            .get_unchecked(prev_move.to() as usize)
                            .get_unchecked(cur_pt)
                            .get_unchecked(cur_to)
                    } as i32;
                }
            }
        }
        score
    }

    #[inline(always)]
    pub(super) fn quiet_history_score(&self, board: &Board, ply: u8, m: Move, pawn_threats: Bitboard) -> i32 {
        let us = board.side_to_move as usize;
        let piece = board.piece_on[m.from()];
        let p_idx = (board.pawn_hash as usize) & 511;
        let from_th = pawn_threats.contains(m.from()) as usize;
        let to_th = pawn_threats.contains(m.to()) as usize;

        unsafe {
            *self
                .history
                .get_unchecked(us)
                .get_unchecked(from_th)
                .get_unchecked(to_th)
                .get_unchecked(m.from() as usize)
                .get_unchecked(m.to() as usize) as i32
                + *self.pawn_history.get_unchecked(p_idx).get_unchecked(piece as usize).get_unchecked(m.to() as usize) as i32
                + self.get_conthist(board, ply, m)
        }
    }

    #[inline(always)]
    pub(super) fn noisy_history_score(&self, board: &Board, m: Move, pawn_threats: Bitboard) -> i32 {
        let moving_pc = board.piece_on[m.from()];
        let victim = noisy_victim_index(board, m);
        let to_threatened = pawn_threats.contains(m.to()) as usize;
        self.noisy_history[moving_pc as usize][m.to() as usize][victim][to_threatened] as i32
    }

    pub(super) fn update_conthist(&mut self, ply: u8, cur_piece: Piece, m: Move, bonus: i32) {
        if cur_piece == Piece::None {
            return;
        }
        let cur_pt = cur_piece.piece_type() as usize;
        let cur_to = m.to() as usize;
        let ply_idx = ply as usize;
        for (layer, &offset) in CONT_OFFSETS.iter().enumerate() {
            if ply_idx >= offset {
                let prev_idx = ply_idx - offset;
                let prev_piece = self.played_pieces[prev_idx];
                let prev_move = self.played_moves[prev_idx];
                if prev_piece != Piece::None && prev_move != Move::NULL {
                    update_history_i16(
                        &mut self.conthist[layer][prev_piece.piece_type() as usize][prev_move.to() as usize][cur_pt][cur_to],
                        bonus,
                    );
                }
            }
        }
    }

    #[inline(always)]
    pub(super) fn update_quiet_tt_cutoff(&mut self, board: &Board, ply: u8, tt_move: Move, depth: u8) {
        if tt_move == Move::NULL {
            return;
        }
        let is_quiet = board.piece_on[tt_move.to()] == Piece::None
            && tt_move.move_type() != MoveType::Promotion
            && tt_move.move_type() != MoveType::EnPassant;
        if !is_quiet {
            return;
        }
        let pc = board.piece_on[tt_move.from()];
        if pc == Piece::None || pc.color() != board.side_to_move {
            return;
        }
        let bonus = (100 * depth as i32).min(800);
        let us = board.side_to_move as usize;
        let pt = board.opponent_pawn_threats();
        let from_th = pt.contains(tt_move.from()) as usize;
        let to_th = pt.contains(tt_move.to()) as usize;
        update_history_i16(&mut self.history[us][from_th][to_th][tt_move.from() as usize][tt_move.to() as usize], bonus);
        let p_idx = (board.pawn_hash as usize) & 511;
        update_history_i16(&mut self.pawn_history[p_idx][pc as usize][tt_move.to() as usize], bonus);
        self.update_conthist(ply, pc, tt_move, bonus);
    }

    pub(super) fn update_cutoff_histories(
        &mut self,
        board: &Board,
        ply: u8,
        depth: u8,
        m: Move,
        is_quiet: bool,
        prev_move: Move,
        pawn_threats: Bitboard,
        quiet_moves: &[Move],
        noisy_moves: &[Move],
    ) {
        let bonus = (180 * depth as i32 - 60).clamp(0, 1600);
        let malus = (150 * depth as i32 - 40).clamp(0, 1200);
        let moving_pc = board.piece_on[m.from()] as usize;

        if is_quiet {
            if (ply as usize) < MAX_PLY {
                if self.killers[ply as usize][0] != m {
                    self.killers[ply as usize][1] = self.killers[ply as usize][0];
                    self.killers[ply as usize][0] = m;
                }
                if prev_move != Move::NULL {
                    self.counter_moves[prev_move.from() as usize][prev_move.to() as usize] = m;
                }
            }

            let us = board.side_to_move as usize;
            let p_idx = (board.pawn_hash as usize) & 511;
            let m_from_th = pawn_threats.contains(m.from()) as usize;
            let m_to_th = pawn_threats.contains(m.to()) as usize;

            update_history_i16(&mut self.history[us][m_from_th][m_to_th][m.from() as usize][m.to() as usize], bonus);
            if moving_pc < 12 {
                update_history_i16(&mut self.pawn_history[p_idx][moving_pc][m.to() as usize], bonus);
            }
            self.update_conthist(ply, board.piece_on[m.from()], m, bonus);

            for &qm in quiet_moves {
                if qm == m || qm == Move::NULL {
                    continue;
                }
                let q_pc = board.piece_on[qm.from()] as usize;
                if q_pc < 12 {
                    let q_from_th = pawn_threats.contains(qm.from()) as usize;
                    let q_to_th = pawn_threats.contains(qm.to()) as usize;
                    update_history_i16(&mut self.history[us][q_from_th][q_to_th][qm.from() as usize][qm.to() as usize], -malus);
                    update_history_i16(&mut self.pawn_history[p_idx][q_pc][qm.to() as usize], -malus);
                    self.update_conthist(ply, board.piece_on[qm.from()], qm, -malus);
                }
            }

            for &nm in noisy_moves {
                if nm == m || nm == Move::NULL {
                    continue;
                }
                let n_pc = board.piece_on[nm.from()] as usize;
                let n_victim_pt = noisy_victim_index(board, nm);
                if n_pc < 12 && n_victim_pt < 6 {
                    let n_to_threatened = pawn_threats.contains(nm.to()) as usize;
                    update_history_i16(&mut self.noisy_history[n_pc][nm.to() as usize][n_victim_pt][n_to_threatened], -bonus);
                }
            }
        } else {
            let victim_pt = noisy_victim_index(board, m);
            let to_threatened = pawn_threats.contains(m.to()) as usize;

            if moving_pc < 12 && victim_pt < 6 {
                update_history_i16(&mut self.noisy_history[moving_pc][m.to() as usize][victim_pt][to_threatened], bonus);
            }

            for &nm in noisy_moves {
                if nm == m || nm == Move::NULL {
                    continue;
                }
                let n_pc = board.piece_on[nm.from()] as usize;
                let n_victim_pt = noisy_victim_index(board, nm);
                if n_pc < 12 && n_victim_pt < 6 {
                    let n_to_threatened = pawn_threats.contains(nm.to()) as usize;
                    update_history_i16(&mut self.noisy_history[n_pc][nm.to() as usize][n_victim_pt][n_to_threatened], -bonus);
                }
            }
        }
    }

    pub(super) fn update_fail_low_history(&mut self, board: &Board, ply: u8, depth: u8) {
        let prev_idx = (ply - 1) as usize;
        let p_move = self.played_moves[prev_idx];
        let p_piece = self.played_pieces[prev_idx];
        if p_move == Move::NULL || p_piece == Piece::None {
            return;
        }

        let prev_bonus = (120 * depth as i32 - 40).clamp(0, 1200);
        let th = self.played_threat_state[prev_idx];
        let prev_from_th = (th >> 1) as usize;
        let prev_to_th = (th & 1) as usize;

        if !self.prev_is_capture[prev_idx] {
            let opp_color = !board.side_to_move as usize;
            update_history_i16(
                &mut self.history[opp_color][prev_from_th][prev_to_th][p_move.from() as usize][p_move.to() as usize],
                prev_bonus,
            );
            if p_piece.piece_type() != PieceType::Pawn && (p_piece as usize) < 12 {
                let p_idx = (board.pawn_hash as usize) & 511;
                update_history_i16(&mut self.pawn_history[p_idx][p_piece as usize][p_move.to() as usize], prev_bonus);
            }
            self.update_conthist(ply - 1, p_piece, p_move, prev_bonus);
        } else {
            let victim = self.prev_victim[prev_idx] as usize;
            if (p_piece as usize) < 12 && victim < 6 {
                update_history_i16(
                    &mut self.noisy_history[p_piece as usize][p_move.to() as usize][victim][prev_to_th],
                    prev_bonus,
                );
            }
        }
    }
}