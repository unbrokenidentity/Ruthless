use super::history::update_history_i16;
use super::{MATE_SCORE, MAX_PLY, Searcher, gives_check_after_move, score_from_tt, score_to_tt};
use crate::attacks::LINE;
use crate::bitboard::Bitboard;
use crate::board::{Board, noisy_victim_index};
use crate::eval::evaluate;
use crate::movegen::generate_legal_moves;
use crate::movepick::MovePicker;
use crate::see::see;
use crate::tt::TTFlag;
use crate::types::{Color, Move, MoveType, Piece, PieceType};

impl Searcher {
    pub(super) fn quiescence(&mut self, board: &mut Board, mut alpha: i32, beta: i32, ply: u8, qply: u8, in_check: bool) -> i32 {
        self.check_time();
        if self.stopped {
            return 0;
        }

        let draw_score = self.draw_score();
        if ply > 0 && board.is_draw() {
            return draw_score;
        }

        if (ply as usize) >= MAX_PLY {
            return evaluate(board);
        }

        let mut tt_move = Move::NULL;
        let mut tt_raw_eval = crate::tt::RAW_EVAL_NONE;
        let mut tt_score = 0;
        let mut tt_flag = TTFlag::None;
        let mut has_tt = false;
        let is_pv = beta - alpha > 1;

        if let Some(entry) = self.tt.probe(board.tt_hash) {
            has_tt = true;
            tt_move = entry.best_move;
            tt_raw_eval = entry.raw_eval;
            tt_flag = entry.flag;
            tt_score = score_from_tt(entry.score, ply);

            if !is_pv {
                match tt_flag {
                    TTFlag::Exact => return tt_score,
                    TTFlag::LowerBound if tt_score >= beta => return tt_score,
                    TTFlag::UpperBound if tt_score <= alpha => return tt_score,
                    _ => {}
                }
            }
        }

        if qply >= 16 && !in_check {
            let raw = if tt_raw_eval != crate::tt::RAW_EVAL_NONE {
                tt_raw_eval as i32
            } else {
                self.prefetch_corr(board);
                evaluate(board)
            };
            return self.corrected_eval(board, ply, raw);
        }

        self.nodes += 1;
        if ply > self.seldepth {
            self.seldepth = ply;
        }
        let alpha_orig = alpha;

        let mut stand_pat = -super::INFINITY;
        let mut raw_eval = 0;
        if !in_check {
            raw_eval = if tt_raw_eval != crate::tt::RAW_EVAL_NONE {
                tt_raw_eval as i32
            } else {
                self.prefetch_corr(board);
                evaluate(board)
            };
            let corrected = self.corrected_eval(board, ply, raw_eval);
            stand_pat = corrected;
            if has_tt {
                let refines = match tt_flag {
                    TTFlag::Exact => true,
                    TTFlag::LowerBound => tt_score > stand_pat,
                    TTFlag::UpperBound => tt_score < stand_pat,
                    TTFlag::None => false,
                };
                if refines {
                    stand_pat = tt_score.clamp(-MATE_SCORE + 100, MATE_SCORE - 100);
                }
            }
            if stand_pat >= beta {
                if !has_tt {
                    let raw_eval_i16 = raw_eval.clamp(i16::MIN as i32 + 1, i16::MAX as i32) as i16;
                    self.tt.store_eval(board.tt_hash, raw_eval_i16);
                }
                return stand_pat;
            }
            alpha = alpha.max(stand_pat);
        }

        let raw_eval_to_store = if in_check {
            crate::tt::RAW_EVAL_NONE
        } else {
            raw_eval.clamp(i16::MIN as i32 + 1, i16::MAX as i32) as i16
        };

        if in_check {
            let mut moves = generate_legal_moves(board);
            if moves.count == 0 {
                return -MATE_SCORE + ply as i32;
            }

            let mut best_score = -super::INFINITY;
            let mut best_move = Move::NULL;
            let their_king = board.king_square(!board.side_to_move);
            let mut check_squares: Option<[Bitboard; 6]> = None;
            let mut discovered_candidates: Option<Bitboard> = None;

            let mut scores: [std::mem::MaybeUninit<i32>; 256] = [const { std::mem::MaybeUninit::uninit() }; 256];
            if moves.count > 1 {
                let pawn_threats = board.opponent_pawn_threats();
                for i in 0..moves.count {
                    let m = moves.get(i);
                    let score = if m == tt_move {
                        1_000_000
                    } else if board.piece_on[m.to()] != Piece::None
                        || m.move_type() == MoveType::EnPassant
                        || m.move_type() == MoveType::Promotion
                    {
                        let victim = match m.move_type() {
                            MoveType::EnPassant => PieceType::Pawn,
                            MoveType::Promotion if board.piece_on[m.to()] == Piece::None => m.promo_type(),
                            _ => board.piece_on[m.to()].piece_type(),
                        };
                        let attacker = board.piece_on[m.from()].piece_type();
                        100_000 + crate::eval::PIECE_VALUES[victim as usize] * 10 - crate::eval::PIECE_VALUES[attacker as usize]
                    } else {
                        self.quiet_history_score(board, ply, m, pawn_threats)
                    };
                    scores[i].write(score);
                }
            }

            for i in 0..moves.count {
                if moves.count > 1 {
                    let mut best_idx = i;
                    for j in (i + 1)..moves.count {
                        if unsafe { scores[j].assume_init() > scores[best_idx].assume_init() } {
                            best_idx = j;
                        }
                    }
                    scores.swap(i, best_idx);
                    moves.swap(i, best_idx);
                }

                let m = moves.get(i);
                let is_noisy = board.piece_on[m.to()] != Piece::None
                    || m.move_type() == MoveType::EnPassant
                    || m.move_type() == MoveType::Promotion;

                if qply >= 24 && !is_noisy && best_score > -MATE_SCORE + 100 {
                    continue;
                }

                let cs = check_squares.get_or_insert_with(|| board.check_squares());
                let direct_check = board.gives_check_with(m, cs);

                if qply >= 6 && best_score > -MATE_SCORE + 100 && !is_noisy && !direct_check && m != tt_move {
                    continue;
                }

                if (ply as usize) < MAX_PLY {
                    self.played_moves[ply as usize] = m;
                    self.played_pieces[ply as usize] = board.piece_on[m.from()];
                    let is_cap = board.piece_on[m.to()] != Piece::None || m.move_type() == MoveType::EnPassant;
                    self.prev_is_capture[ply as usize] = is_cap;
                    self.prev_victim[ply as usize] = if is_cap { noisy_victim_index(board, m) as u8 } else { 0 };
                }

                let f = m.from();
                let may_discover = !direct_check
                    && m.move_type() != MoveType::EnPassant
                    && !LINE[f as usize][their_king as usize].is_empty();
                let dc = if may_discover {
                    *discovered_candidates.get_or_insert_with(|| board.discovered_check_candidates())
                } else {
                    Bitboard::EMPTY
                };

                let undo = board.make_move(m);
                self.tt.prefetch(board.tt_hash);
                let child_check = gives_check_after_move(board, m, direct_check, dc, their_king);
                let score = -self.quiescence(board, -beta, -alpha, ply + 1, qply + 1, child_check);
                board.undo_move(m, undo);

                if self.stopped {
                    return 0;
                }

                if score > best_score {
                    best_score = score;
                }

                if score >= beta {
                    self.tt
                        .store(board.tt_hash, score_to_tt(score, ply), 0, TTFlag::LowerBound, m, raw_eval_to_store, false);
                    return score;
                }

                if score > alpha {
                    alpha = score;
                    best_move = m;
                }
            }

            let flag = if best_score >= beta {
                TTFlag::LowerBound
            } else if best_score > alpha_orig {
                TTFlag::Exact
            } else {
                TTFlag::UpperBound
            };
            self.tt
                .store(board.tt_hash, score_to_tt(best_score, ply), 0, flag, best_move, raw_eval_to_store, false);
            return best_score;
        }

        let them = !board.side_to_move;
        let promo_rank = if board.side_to_move == Color::White {
            0x00FF_0000_0000_0000u64
        } else {
            0x0000_0000_0000_FF00u64
        };
        let has_promo = (board.pieces[Piece::new(board.side_to_move, PieceType::Pawn)].0 & promo_rank) != 0;
        if !has_promo {
            let max_cap = if !board.pieces[Piece::new(them, PieceType::Queen)].is_empty() {
                900
            } else if !board.pieces[Piece::new(them, PieceType::Rook)].is_empty() {
                500
            } else if !board.pieces[Piece::new(them, PieceType::Bishop)].is_empty() {
                330
            } else if !board.pieces[Piece::new(them, PieceType::Knight)].is_empty() {
                320
            } else if !board.pieces[Piece::new(them, PieceType::Pawn)].is_empty() {
                100
            } else {
                0
            };
            if stand_pat + max_cap + 200 < alpha {
                self.tt.store(
                    board.tt_hash,
                    score_to_tt(stand_pat, ply),
                    0,
                    TTFlag::UpperBound,
                    Move::NULL,
                    raw_eval_to_store,
                    false,
                );
                return stand_pat;
            }
        }

        let prev_move = if ply > 0 && (ply as usize) < MAX_PLY {
            self.played_moves[(ply - 1) as usize]
        } else {
            Move::NULL
        };

        let mut picker_buf = std::mem::MaybeUninit::<MovePicker>::uninit();
        let picker = MovePicker::init_qsearch_in_place(&mut picker_buf, tt_move, in_check);
        let mut best_score = stand_pat;
        let mut best_move = Move::NULL;
        let their_king = board.king_square(them);
        let mut discovered_candidates: Option<Bitboard> = None;

        loop {
            picker.set_qsearch_thresholds(alpha - stand_pat - 200, alpha - stand_pat - 150);
            let m = match picker.next(
                board,
                &self.history,
                &self.pawn_history,
                &self.conthist,
                &self.noisy_history,
                ply,
                &self.played_pieces,
                &self.played_moves,
            ) {
                Some(m) => m,
                None => break,
            };

            let direct_check = picker.gives_check(board, m);

            let is_promo = m.move_type() == MoveType::Promotion;
            if !is_promo {
                let cap_pt = match m.move_type() {
                    MoveType::EnPassant => PieceType::Pawn,
                    _ => board.piece_on[m.to()].piece_type(),
                };
                if cap_pt == PieceType::None {
                    continue;
                }
                let is_recapture = prev_move != Move::NULL && m.to() == prev_move.to();
                let gain = crate::eval::PIECE_VALUES[cap_pt as usize];
                if !is_recapture && stand_pat + gain + 200 < alpha {
                    continue;
                }

                let see_threshold = alpha - stand_pat - 150;
                if see_threshold > picker.last_see_threshold && !direct_check && !see(board, m, see_threshold) {
                    continue;
                }
            }

            if (ply as usize) < MAX_PLY {
                self.played_moves[ply as usize] = m;
                self.played_pieces[ply as usize] = board.piece_on[m.from()];
                let is_cap = board.piece_on[m.to()] != Piece::None || m.move_type() == MoveType::EnPassant;
                self.prev_is_capture[ply as usize] = is_cap;
                self.prev_victim[ply as usize] = if is_cap { noisy_victim_index(board, m) as u8 } else { 0 };
            }
            let f = m.from();
            let may_discover = !direct_check
                && m.move_type() != MoveType::EnPassant
                && !LINE[f as usize][their_king as usize].is_empty();
            let dc = if may_discover {
                *discovered_candidates.get_or_insert_with(|| board.discovered_check_candidates())
            } else {
                Bitboard::EMPTY
            };

            let undo = board.make_move(m);
            self.tt.prefetch(board.tt_hash);
            let child_check = gives_check_after_move(board, m, direct_check, dc, their_king);
            let score = -self.quiescence(board, -beta, -alpha, ply + 1, qply + 1, child_check);
            board.undo_move(m, undo);

            if self.stopped {
                return 0;
            }

            if score > best_score {
                best_score = score;
                best_move = m;
            }

            if score >= beta {
                let moving_pc = board.piece_on[m.from()] as usize;
                let victim_pt = noisy_victim_index(board, m);
                if moving_pc < 12 && victim_pt < 6 {
                    let pawn_threats = board.opponent_pawn_threats();
                    let to_threatened = pawn_threats.contains(m.to()) as usize;
                    update_history_i16(&mut self.noisy_history[moving_pc][m.to() as usize][victim_pt][to_threatened], 100);
                }

                self.tt
                    .store(board.tt_hash, score_to_tt(score, ply), 0, TTFlag::LowerBound, m, raw_eval_to_store, false);
                return score;
            }
            alpha = alpha.max(score);
        }

        if !self.stopped {
            let flag = if best_score >= beta {
                TTFlag::LowerBound
            } else if best_score > alpha_orig {
                TTFlag::Exact
            } else {
                TTFlag::UpperBound
            };
            self.tt
                .store(board.tt_hash, score_to_tt(best_score, ply), 0, flag, best_move, raw_eval_to_store, false);
        }

        best_score
    }
}