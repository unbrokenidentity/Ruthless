use super::{EVAL_SENTINEL, INFINITY, MATE_SCORE, MAX_PLY, RootMove, Searcher, gives_check_after_move, score_from_tt, score_to_tt};
use crate::attacks::LINE;
use crate::bitboard::Bitboard;
use crate::board::{Board, noisy_victim_index};
use crate::eval::evaluate;
use crate::movegen::generate_legal_moves;
use crate::movepick::MovePicker;
use crate::see::see;
use crate::time::TimeManager;
use crate::tt::TTFlag;
use crate::types::{Move, MoveType, Piece, PieceType};
use std::sync::atomic::Ordering;
use std::time::Instant;

impl Searcher {
    pub fn search(&mut self, board: &mut Board, max_depth: u8, soft_time: Option<u128>, hard_time: Option<u128>) -> Move {
        self.root_best_move = Move::NULL;
        self.root_score = 0;
        self.completed_depth = 0;
        self.seldepth = 0;
        self.root_best_move_pending = Move::NULL;
        self.root_best_move_confirmed = Move::NULL;

        let legal_moves = generate_legal_moves(board);
        if legal_moves.count == 0 {
            return Move::NULL;
        }
        if legal_moves.count == 1 {
            return legal_moves.get(0);
        }

        self.nodes = 0;
        self.stopped = false;
        self.nodes_at_last_check = 0;
        self.start_time = Instant::now();
        self.nmp_min_ply = 0;
        self.double_ext_stack = [0; MAX_PLY];
        self.tt.new_search();
        self.reload_params();
        self.soft_time_ms = soft_time;
        self.hard_time_ms = hard_time;
        board.root_ply = board.hist_len;

        let mut best_move = self
            .tt
            .probe(board.tt_hash)
            .map(|e| e.best_move)
            .filter(|&m| m != Move::NULL && legal_moves.as_slice().contains(&m))
            .unwrap_or(legal_moves.get(0));
        let mut prev_best_move = Move::NULL;
        let mut score = 0;
        let mut prev_score = 0;
        let mut stable_iterations = 0u32;

        self.root_moves.clear();
        for &m in legal_moves.as_slice() {
            self.root_moves.push(RootMove {
                mv: m,
                score: -INFINITY,
                nodes: 0,
                bound: TTFlag::Exact,
            });
        }

        let root_in_check = board.in_check();
        board.ensure_accumulator_ready();
        board.ensure_threats_ready();

        for depth in 1..=max_depth {
            self.root_best_move_pending = Move::NULL;
            self.root_best_move_confirmed = Move::NULL;
            for root_move in &mut self.root_moves {
                root_move.nodes = 0;
            }
            if depth >= 4 {
                let mut full_window = false;
                let mut delta = 16;
                let mut alpha = (score - delta).max(-INFINITY);
                let mut beta = (score + delta).min(INFINITY);

                loop {
                    score = self.negamax(board, depth, 0, alpha, beta, true, Move::NULL, false, root_in_check);
                    if self.stopped {
                        break;
                    }

                    if score <= alpha {
                        if full_window {
                            break;
                        }
                        beta = (alpha + beta) / 2;
                        alpha = (alpha - delta).max(-INFINITY);
                        delta = delta.saturating_add(delta * 2 / 3);
                        if alpha <= -MATE_SCORE {
                            alpha = -INFINITY;
                            beta = INFINITY;
                            full_window = true;
                        }
                    } else if score >= beta {
                        if full_window {
                            break;
                        }
                        beta = (beta + delta).min(INFINITY);
                        delta = delta.saturating_add(delta * 2 / 3);
                        if beta >= MATE_SCORE {
                            alpha = -INFINITY;
                            beta = INFINITY;
                            full_window = true;
                        }
                    } else {
                        break;
                    }
                }
            } else {
                score = self.negamax(board, depth, 0, -INFINITY, INFINITY, true, Move::NULL, false, root_in_check);
            }

            if self.stopped {
                if depth >= 2 && self.root_best_move_confirmed != Move::NULL {
                    best_move = self.root_best_move_confirmed;
                    self.root_best_move = best_move;
                }
                break;
            }

            if self.root_best_move_pending != Move::NULL {
                best_move = self.root_best_move_pending;
            }

            self.root_moves.sort_by_key(|rm| std::cmp::Reverse(rm.score));

            let elapsed = self.start_time.elapsed().as_millis().max(1);
            let total_nodes = self.shared_nodes.load(Ordering::Relaxed) + (self.nodes & 1023);
            let nps = (total_nodes as u128 * 1000) / elapsed;

            let pv = self.extract_pv(board, depth);
            let pv_str = pv.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(" ");

            self.root_best_move = best_move;
            self.root_score = score;
            self.completed_depth = depth;

            if score.abs() > MATE_SCORE - 100 {
                let mate_dist = (MATE_SCORE - score.abs() + 1) / 2;
                let sign = if score > 0 { 1 } else { -1 };
                println!(
                    "info depth {} seldepth {} score mate {} nodes {} nps {} hashfull {} time {} pv {}",
                    depth,
                    self.seldepth,
                    mate_dist * sign,
                    total_nodes,
                    nps,
                    self.tt.hashfull(),
                    elapsed,
                    pv_str
                );
            } else {
                println!(
                    "info depth {} seldepth {} score cp {} nodes {} nps {} hashfull {} time {} pv {}",
                    depth,
                    self.seldepth,
                    score,
                    total_nodes,
                    nps,
                    self.tt.hashfull(),
                    elapsed,
                    pv_str
                );
            }

            if best_move == prev_best_move {
                stable_iterations += 1;
            } else {
                stable_iterations = 0;
            }
            if depth == 1 {
                prev_score = score;
            }

            if let Some(soft_limit) = self.soft_time_ms {
                if self.fixed_time {
                    if elapsed >= self.hard_time_ms.unwrap_or(u128::MAX) {
                        self.stop.store(true, Ordering::Relaxed);
                        self.stopped = true;
                        break;
                    }
                    prev_best_move = best_move;
                    prev_score = score;
                    continue;
                }

                let root_total: u64 = self.root_moves.iter().map(|rm| rm.nodes).sum();
                let best_share = if root_total > 0 && !self.root_moves.is_empty() {
                    self.root_moves[0].nodes as f32 / root_total as f32
                } else {
                    0.5
                };
                let dynamic_soft = TimeManager::dynamic_soft_limit(
                    soft_limit,
                    self.hard_time_ms,
                    prev_score,
                    score,
                    stable_iterations,
                    best_share,
                );

                if TimeManager::should_stop_after_iter(
                    elapsed,
                    depth,
                    dynamic_soft,
                    self.hard_time_ms,
                    stable_iterations,
                    prev_score - score,
                ) {
                    self.stop.store(true, Ordering::Relaxed);
                    self.stopped = true;
                    break;
                }
            }

            prev_best_move = best_move;
            prev_score = score;
        }

        best_move
    }

    pub fn search_helper(&mut self, board: &mut Board, max_depth: u8, soft_time: Option<u128>) {
        board.root_ply = board.hist_len;
        self.nodes = 0;
        self.stopped = false;
        self.reload_params();
        self.nodes_at_last_check = 0;
        self.start_time = Instant::now();
        self.soft_time_ms = soft_time;
        self.root_best_move = Move::NULL;
        self.root_score = 0;
        self.completed_depth = 0;
        self.seldepth = 0;
        let mut score = 0;
        let start_depth = 1 + (self.thread_id % 2) as u8;
        let target_depth = (max_depth as usize + 8).min(MAX_PLY) as u8;
        let root_in_check = board.in_check();

        board.ensure_accumulator_ready();
        board.ensure_threats_ready();

        self.nmp_min_ply = 0;
        self.double_ext_stack = [0; MAX_PLY];
        self.root_moves.clear();
        let legal_moves = generate_legal_moves(board);
        if legal_moves.count == 0 {
            return;
        }
        for &m in legal_moves.as_slice() {
            self.root_moves.push(RootMove {
                mv: m,
                score: -INFINITY,
                nodes: 0,
                bound: TTFlag::Exact,
            });
        }

        for depth in start_depth..=target_depth {
            if self.stopped {
                break;
            }

            self.root_best_move_pending = Move::NULL;
            self.root_best_move_confirmed = Move::NULL;

            if depth >= 4 {
                let mut full_window = false;
                let mut delta = 16;
                let mut alpha = (score - delta).max(-INFINITY);
                let mut beta = (score + delta).min(INFINITY);

                loop {
                    score = self.negamax(board, depth, 0, alpha, beta, true, Move::NULL, false, root_in_check);
                    if self.stopped {
                        break;
                    }

                    if score <= alpha {
                        if full_window {
                            break;
                        }
                        beta = (alpha + beta) / 2;
                        alpha = (alpha - delta).max(-INFINITY);
                        delta = delta.saturating_add(delta * 2 / 3);
                        if alpha <= -MATE_SCORE {
                            alpha = -INFINITY;
                            beta = INFINITY;
                            full_window = true;
                        }
                    } else if score >= beta {
                        if full_window {
                            break;
                        }
                        beta = (beta + delta).min(INFINITY);
                        delta = delta.saturating_add(delta * 2 / 3);
                        if beta >= MATE_SCORE {
                            alpha = -INFINITY;
                            beta = INFINITY;
                            full_window = true;
                        }
                    } else {
                        break;
                    }
                }
            } else {
                score = self.negamax(board, depth, 0, -INFINITY, INFINITY, true, Move::NULL, false, root_in_check);
            }

            if self.stopped {
                if depth >= 2 && self.root_best_move_confirmed != Move::NULL {
                    self.root_best_move = self.root_best_move_confirmed;
                }
                break;
            }

            self.root_score = score;
            self.completed_depth = depth;
            if self.root_best_move_pending != Move::NULL {
                self.root_best_move = self.root_best_move_pending;
            }
            self.root_moves.sort_by_key(|rm| std::cmp::Reverse(rm.score));
        }
    }

    pub(crate) fn extract_pv(&self, board: &mut Board, depth: u8) -> Vec<Move> {
        let mut pv = Vec::new();
        let mut undos = Vec::new();

        for _ in 0..depth {
            if let Some(entry) = self.tt.probe(board.tt_hash) {
                if entry.best_move == Move::NULL {
                    break;
                }
                let moves = generate_legal_moves(board);
                if !moves.as_slice().contains(&entry.best_move) {
                    break;
                }
                let m = entry.best_move;
                pv.push(m);
                undos.push(board.make_move(m));
            } else {
                break;
            }
        }

        for (&m, undo) in pv.iter().zip(undos).rev() {
            board.undo_move(m, undo);
        }

        pv
    }

    #[inline(always)]
    pub(super) fn check_time(&mut self) {
        if let Some(limit) = self.node_limit {
            if self.nodes >= limit {
                self.stop.store(true, Ordering::Relaxed);
                self.stopped = true;
                return;
            }
        }
        if self.nodes >= self.nodes_at_last_check + 1024 {
            self.nodes_at_last_check += 1024;
            if self.stop.load(Ordering::Relaxed) {
                self.stopped = true;
                return;
            }
            let total_nodes = self.shared_nodes.fetch_add(1024, Ordering::Relaxed) + 1024;
            if let Some(limit) = self.node_limit {
                if total_nodes >= limit {
                    self.stop.store(true, Ordering::Relaxed);
                    self.stopped = true;
                    return;
                }
            }
            if let Some(hard_limit) = self.hard_time_ms {
                if self.start_time.elapsed().as_millis() >= hard_limit {
                    self.stop.store(true, Ordering::Relaxed);
                    self.stopped = true;
                }
            }
        }
    }

    #[inline(never)]
    fn try_probcut(
        &mut self,
        board: &mut Board,
        depth: u8,
        ply: u8,
        probcut_beta: i32,
        cut_node: bool,
        in_check: bool,
        tt_move: Move,
        static_eval: i32,
        raw_eval_to_store: i16,
    ) -> Option<i32> {
        let mut probcut_picker_buf = std::mem::MaybeUninit::<MovePicker>::uninit();
        let probcut_picker = MovePicker::init_qsearch_in_place(&mut probcut_picker_buf, tt_move, in_check);
        let discovered_candidates = board.discovered_check_candidates();
        let their_king = board.king_square(!board.side_to_move);

        while let Some(m) = probcut_picker.next(
            board,
            &self.history,
            &self.pawn_history,
            &self.conthist,
            &self.noisy_history,
            ply,
            &self.played_pieces,
            &self.played_moves,
        ) {
            let threshold = probcut_beta - static_eval;
            if (threshold > 0 || m == tt_move) && !see(board, m, threshold) {
                continue;
            }

            if (ply as usize) < MAX_PLY {
                self.played_moves[ply as usize] = m;
                self.played_pieces[ply as usize] = board.piece_on[m.from()];
                let is_cap = probcut_picker.last_is_capture;
                self.prev_is_capture[ply as usize] = is_cap;
                self.prev_victim[ply as usize] = if is_cap { noisy_victim_index(board, m) as u8 } else { 0 };
                let pt = probcut_picker.pawn_threats(board);
                self.played_threat_state[ply as usize] = ((pt.contains(m.from()) as u8) << 1) | (pt.contains(m.to()) as u8);
            }

            let direct_check = probcut_picker.gives_check(board, m);
            let undo = board.make_move(m);
            self.tt.prefetch(board.tt_hash);
            let probcut_check = gives_check_after_move(board, m, direct_check, discovered_candidates, their_king);
            let mut score = -self.quiescence(board, -probcut_beta, -probcut_beta + 1, ply + 1, 0, probcut_check);

            if score >= probcut_beta {
                score = -self.negamax(
                    board,
                    depth - 4,
                    ply + 1,
                    -probcut_beta,
                    -probcut_beta + 1,
                    false,
                    Move::NULL,
                    !cut_node,
                    probcut_check,
                );
            }

            board.undo_move(m, undo);

            if self.stopped {
                return Some(0);
            }

            if score >= probcut_beta {
                self.tt.store(
                    board.tt_hash,
                    score_to_tt(score, ply),
                    depth - 3,
                    TTFlag::LowerBound,
                    m,
                    raw_eval_to_store,
                    false,
                );
                return Some(score);
            }
        }

        None
    }

    pub(super) fn negamax(
        &mut self,
        board: &mut Board,
        mut depth: u8,
        ply: u8,
        mut alpha: i32,
        beta: i32,
        is_pv: bool,
        excluded_move: Move,
        cut_node: bool,
        in_check: bool,
    ) -> i32 {
        if self.stopped {
            return 0;
        }

        let draw_score = self.draw_score();
        if ply > 0 && board.is_draw() {
            return draw_score;
        }

        if ply > 0 && board.halfmove_clock >= 3 && alpha < draw_score && board.upcoming_repetition() {
            alpha = draw_score;
            if alpha >= beta {
                return alpha;
            }
        }

        if (ply as usize) >= MAX_PLY {
            return evaluate(board);
        }

        alpha = alpha.max(-MATE_SCORE + ply as i32);
        let beta = beta.min(MATE_SCORE - ply as i32 - 1);
        if alpha >= beta {
            return alpha;
        }

        if in_check && (ply as usize) < MAX_PLY - 1 && excluded_move == Move::NULL {
            depth = depth.saturating_add(1);
        }

        if depth == 0 {
            return self.quiescence(board, alpha, beta, ply, 0, in_check);
        }

        if (ply as usize) + 2 < MAX_PLY {
            self.killers[(ply + 2) as usize] = [Move::NULL; 2];
        }

        self.check_time();
        if self.stopped {
            return 0;
        }

        self.nodes += 1;
        if ply > self.seldepth {
            self.seldepth = ply;
        }

        let alpha_orig = alpha;
        let mut tt_move = Move::NULL;
        let mut tt_score = 0;
        let mut tt_depth = 0;
        let mut tt_flag = TTFlag::Exact;
        let mut has_tt = false;
        let mut tt_raw_eval = crate::tt::RAW_EVAL_NONE;
        let mut tt_is_pv = false;

        if let Some(entry) = self.tt.probe(board.tt_hash) {
            has_tt = true;
            tt_score = score_from_tt(entry.score, ply);
            tt_depth = entry.depth;
            tt_flag = entry.flag;
            tt_move = entry.best_move;
            tt_raw_eval = entry.raw_eval;
            tt_is_pv = entry.is_pv;
        }

        let tt_pv = is_pv || (has_tt && tt_is_pv);

        if ply == 0 && tt_move == Move::NULL && !self.root_moves.is_empty() {
            tt_move = self.root_moves[0].mv;
        }
        let tt_capture = tt_move != Move::NULL
            && (board.piece_on[tt_move.to()] != Piece::None || tt_move.move_type() == MoveType::EnPassant);

        let prior_reduction = if ply > 0 && !in_check { self.reduction_stack[(ply - 1) as usize] } else { 0 };
        if has_tt
            && excluded_move == Move::NULL
            && ply > 0
            && !is_pv
            && board.halfmove_clock < 90
            && tt_depth >= depth.saturating_add(u8::from(prior_reduction >= 3))
        {
            match tt_flag {
                TTFlag::Exact => return tt_score,
                TTFlag::LowerBound if tt_score >= beta => {
                    self.update_quiet_tt_cutoff(board, ply, tt_move, depth);
                    return tt_score;
                }
                TTFlag::UpperBound if tt_score <= alpha => return tt_score,
                _ => {}
            }
        }

        let need_store_eval = !in_check && (!has_tt || tt_raw_eval == crate::tt::RAW_EVAL_NONE);
        let (static_eval, raw_eval_to_store) = if in_check {
            (0, crate::tt::RAW_EVAL_NONE)
        } else {
            let raw_eval = if has_tt && tt_raw_eval != crate::tt::RAW_EVAL_NONE {
                tt_raw_eval as i32
        } else {
            self.prefetch_corr(board);
            evaluate(board)
        };
            (
                self.corrected_eval(board, ply, raw_eval),
                raw_eval.clamp(i16::MIN as i32 + 1, i16::MAX as i32) as i16,
            )
        };

        if (ply as usize) < MAX_PLY {
            self.eval_stack[ply as usize] = if in_check { EVAL_SENTINEL } else { static_eval };
        }

        if ply > 0 && !in_check {
            let prev_idx = (ply - 1) as usize;
            let prior_reduction = self.reduction_stack[prev_idx];
            self.reduction_stack[prev_idx] = 0;
            let parent_eval = self.eval_stack[prev_idx];

            if prior_reduction > 0 && parent_eval != EVAL_SENTINEL {
                let opponent_worsening = static_eval > -parent_eval;
                if prior_reduction >= 3 && !opponent_worsening {
                    depth = depth.saturating_add(1);
                }
                if prior_reduction >= 2 && depth >= 2 && static_eval + parent_eval > 35 {
                    depth -= 1;
                }
            }
        }

        let mut eval = static_eval;
        if has_tt {
            let refines_eval = match tt_flag {
                TTFlag::Exact => true,
                TTFlag::LowerBound => tt_score > eval,
                TTFlag::UpperBound => tt_score < eval,
                TTFlag::None => false,
            };
            if refines_eval {
                eval = tt_score.clamp(-MATE_SCORE + 100, MATE_SCORE - 100);
            }
        }

        if has_tt && excluded_move == Move::NULL && tt_depth >= depth && ply > 0 && !is_pv && board.halfmove_clock < 90 {
            match tt_flag {
                TTFlag::Exact => {
                    if need_store_eval {
                        self.tt.store_eval(board.tt_hash, raw_eval_to_store);
                    }
                    return tt_score;
                }
                TTFlag::LowerBound if tt_score >= beta => {
                    if need_store_eval {
                        self.tt.store_eval(board.tt_hash, raw_eval_to_store);
                    }
                    self.update_quiet_tt_cutoff(board, ply, tt_move, depth);
                    return tt_score;
                }
                TTFlag::UpperBound if tt_score <= alpha => {
                    if need_store_eval {
                        self.tt.store_eval(board.tt_hash, raw_eval_to_store);
                    }
                    return tt_score;
                }
                _ => {}
            }
        }

        if ply > 0 && !in_check && excluded_move == Move::NULL && board.castling_rights == 0 {
            if let Some(wdl) = crate::syzygy::probe_wdl(board) {
                let tb_value = if wdl > 0 {
                    wdl - ply as i32
                } else if wdl < 0 {
                    wdl + ply as i32
                } else {
                    0
                };

                let bound = if wdl > 0 {
                    TTFlag::LowerBound
                } else if wdl < 0 {
                    TTFlag::UpperBound
                } else {
                    TTFlag::Exact
                };

                if bound == TTFlag::Exact || (bound == TTFlag::LowerBound && tb_value >= beta) || (bound == TTFlag::UpperBound && tb_value <= alpha) {
                    self.tt.store(
                        board.tt_hash,
                        score_to_tt(tb_value, ply),
                        depth,
                        bound,
                        Move::NULL,
                        crate::tt::RAW_EVAL_NONE,
                        is_pv,
                    );
                    return tb_value;
                }
            }
        }

        if excluded_move == Move::NULL && tt_move == Move::NULL && ((cut_node && depth >= 3) || (is_pv && depth >= 4)) {
            depth -= 1;
        }

        let (improving, improvement) = if in_check || ply < 2 {
            (false, 0)
        } else {
            let prev2 = self.eval_stack[(ply - 2) as usize];
            if prev2 == EVAL_SENTINEL {
                (false, 0)
            } else {
                let diff2 = static_eval - prev2;
                if diff2 > 0 {
                    (true, diff2)
                } else if ply >= 4 {
                    let prev4 = self.eval_stack[(ply - 4) as usize];
                    if prev4 != EVAL_SENTINEL && static_eval > prev4 {
                        (true, static_eval - prev4)
                    } else {
                        (false, diff2)
                    }
                } else {
                    (false, diff2)
                }
            }
        };

        if !is_pv && !in_check {
            let rfp_margin = ((self.rfp_base - self.rfp_improving * (improving as i32)) * (depth as i32) - improvement / 16).max(0);
            if depth <= 8 && eval - rfp_margin >= beta {
                if need_store_eval {
                    self.tt.store_eval(board.tt_hash, raw_eval_to_store);
                }
                return (eval + beta) / 2;
            }

            if depth <= 2 && eval + 200 + 100 * (depth as i32) <= alpha {
                let qscore = self.quiescence(board, alpha, beta, ply, 0, in_check);
                if qscore <= alpha {
                    if need_store_eval {
                        self.tt.store_eval(board.tt_hash, raw_eval_to_store);
                    }
                    return qscore;
                }
            }

            if excluded_move == Move::NULL
                && ply >= self.nmp_min_ply
                && depth >= 3
                && eval >= beta
                && board.has_non_pawn_material(board.side_to_move)
                && (ply == 0 || self.played_moves[(ply - 1) as usize] != Move::NULL)
            {
                let mut r = self.nmp_base + (depth as i32) / 3 + ((eval - beta) / self.nmp_eval_div).clamp(0, 3) + (improvement / 128).clamp(-1, 1);
                if r < 1 {
                    r = 1;
                }
                let r = r as u8;

                if (ply as usize) < MAX_PLY {
                    self.played_moves[ply as usize] = Move::NULL;
                    self.played_pieces[ply as usize] = Piece::None;
                }
                let undo = board.make_null_move();
                self.tt.prefetch(board.tt_hash);
                let score = -self.negamax(board, depth.saturating_sub(r), ply + 1, -beta, -beta + 1, false, Move::NULL, !cut_node, false);
                board.undo_null_move(undo);

                if self.stopped {
                    return 0;
                }

                if score >= beta {
                    if depth >= 12 && self.nmp_min_ply == 0 && (ply as usize) < MAX_PLY {
                        let verif_depth = depth.saturating_sub(r);
                        let saved_killers = self.killers[ply as usize];
                        let saved_eval = self.eval_stack[ply as usize];
                        self.nmp_min_ply = ply + (verif_depth * 3) / 4;
                        let verif_score = self.negamax(board, verif_depth, ply, beta - 1, beta, false, Move::NULL, false, false);
                        self.nmp_min_ply = 0;
                        self.killers[ply as usize] = saved_killers;
                        self.eval_stack[ply as usize] = saved_eval;

                        if self.stopped {
                            return 0;
                        }
                        if verif_score >= beta {
                            if need_store_eval {
                                self.tt.store_eval(board.tt_hash, raw_eval_to_store);
                            }
                            return if verif_score >= MATE_SCORE - 100 { beta } else { verif_score };
                        }
                    } else {
                        if need_store_eval {
                            self.tt.store_eval(board.tt_hash, raw_eval_to_store);
                        }
                        return if score >= MATE_SCORE - 100 { beta } else { score };
                    }
                }
            }
        }

        if !is_pv && !in_check && excluded_move == Move::NULL && depth >= 5 && beta.abs() < MATE_SCORE - 100 {
            let probcut_beta = beta + 200;
            let can_probcut = !has_tt || tt_depth < depth - 3 || tt_score >= probcut_beta || tt_flag == TTFlag::LowerBound;

            if can_probcut {
                if let Some(score) =
                    self.try_probcut(board, depth, ply, probcut_beta, cut_node, in_check, tt_move, static_eval, raw_eval_to_store)
                {
                    return score;
                }
            }
        }

        let mut extension = 0;
        let double_exts = if ply > 0 && (ply as usize) < MAX_PLY {
            self.double_ext_stack[(ply - 1) as usize]
        } else {
            0
        };

        if ply > 0
            && depth >= 7
            && has_tt
            && tt_move != Move::NULL
            && excluded_move == Move::NULL
            && (ply as usize) < MAX_PLY
            && !in_check
            && tt_depth >= depth - 3
            && (tt_flag == TTFlag::Exact || tt_flag == TTFlag::LowerBound)
            && tt_score.abs() < MATE_SCORE - 100
        {
            if need_store_eval {
                self.tt.store_eval(board.tt_hash, raw_eval_to_store);
            }

            let singular_margin = (depth as i32) * 2;
            let singular_beta = tt_score - singular_margin;
            let singular_depth = (depth - 1) / 2;

            let saved_killers = self.killers[ply as usize];
            let saved_eval = self.eval_stack[ply as usize];
            let score = self.negamax(board, singular_depth, ply, singular_beta - 1, singular_beta, false, tt_move, cut_node, in_check);
            self.killers[ply as usize] = saved_killers;
            self.eval_stack[ply as usize] = saved_eval;

            if self.stopped {
                return 0;
            }

            if score < singular_beta {
                let double_margin = singular_margin * 2;
                let triple_margin = singular_margin * 3;
                if !is_pv && double_exts < 6 && score < singular_beta - triple_margin {
                    extension = 3;
                } else if !is_pv && double_exts < 6 && score < singular_beta - double_margin {
                    extension = 2;
                } else {
                    extension = 1;
                }
            } else if !is_pv && singular_beta >= beta {
                return singular_beta;
            } else if tt_score >= beta {
                extension = if !is_pv { -2 } else { 0 };
            } else if cut_node {
                extension = -1;
            }
        }

        let mut best_score = -INFINITY;
        let mut best_move = Move::NULL;
        let mut moves_searched = 0;
        let lmp_threshold = 2 + (depth as usize) * (depth as usize) / (2 + (!improving as usize));

        let mut quiet_moves: [std::mem::MaybeUninit<Move>; 64] = [const { std::mem::MaybeUninit::uninit() }; 64];
        let mut quiet_count = 0usize;
        let mut noisy_moves: [std::mem::MaybeUninit<Move>; 32] = [const { std::mem::MaybeUninit::uninit() }; 32];
        let mut noisy_count = 0usize;

        let prev_move = if ply > 0 && (ply as usize) < MAX_PLY {
            self.played_moves[(ply - 1) as usize]
        } else {
            Move::NULL
        };
        let counter_move = if prev_move != Move::NULL {
            self.counter_moves[prev_move.from() as usize][prev_move.to() as usize]
        } else {
            Move::NULL
        };
        let killers = if (ply as usize) < MAX_PLY {
            self.killers[ply as usize]
        } else {
            [Move::NULL; 2]
        };

        let mut picker_buf = std::mem::MaybeUninit::<MovePicker>::uninit();
        let picker = MovePicker::init_in_place(&mut picker_buf, tt_move, killers, counter_move, in_check);
        let mut discovered_candidates: Option<Bitboard> = None;
        let their_king = board.king_square(!board.side_to_move);

        while let Some(m) = picker.next(
            board,
            &self.history,
            &self.pawn_history,
            &self.conthist,
            &self.noisy_history,
            ply,
            &self.played_pieces,
            &self.played_moves,
        ) {
            if m == excluded_move {
                continue;
            }

            let is_capture = picker.last_is_capture;
            let is_quiet = picker.last_is_quiet;
            let hist = if moves_searched == 0 {
                0
            } else if picker.last_has_hist {
                picker.last_hist
            } else if is_quiet {
                let pt = picker.pawn_threats(board);
                self.quiet_history_score(board, ply, m, pt)
            } else {
                let pt = picker.pawn_threats(board);
                self.noisy_history_score(board, m, pt)
            };

            let lmr_depth_threshold = if tt_pv { 2 } else { 1 };
            let lmr_applies = depth >= 2 && moves_searched >= lmr_depth_threshold && (!tt_pv || is_quiet || !picker.last_see_ge_zero);
            let mut r_1024 = if lmr_applies {
                let mut r = self.lmr_raw(depth as usize, moves_searched);
                if !is_quiet {
                    r = r * 520 / 1024;
                    if !picker.last_see_ge_zero {
                        r += 2048;
                    }
                    r -= hist.clamp(-2048, 2048);
                } else {
                    if m == killers[0] || m == killers[1] || m == counter_move {
                        r -= 2048;
                    }
                    if tt_capture {
                        r += 1024;
                    }
                    r -= (hist / 4).clamp(-3072, 3072);
                }
                if !improving {
                    r += 1024;
                } else {
                    r -= (improvement * 16).clamp(0, 2048);
                }
                if cut_node {
                    r += 1536;
                }
                if tt_pv {
                    r -= 1024;
                }
                r
            } else {
                0
            };

            let lmr_depth = if lmr_applies {
                (depth as i32 - 1 - (r_1024 >> 10).max(0)).max(0)
            } else {
                depth as i32 - 1
            };

            if !is_pv && !in_check && moves_searched > 0 && best_score > -MATE_SCORE + 100 {
                if is_quiet && !picker.gives_check(board, m) {
                    if moves_searched >= lmp_threshold && m != killers[0] && m != killers[1] && m != counter_move {
                        picker.skip_quiets();
                        continue;
                    }

                    let futility_margin = self.futility_base + self.futility_margin * (lmr_depth + 1);
                    if lmr_depth <= 5
                        && alpha.abs() < MATE_SCORE - 100
                        && eval + futility_margin <= alpha
                        && m != killers[0]
                        && m != killers[1]
                        && m != counter_move
                    {
                        picker.skip_quiets();
                        continue;
                    }

                    if lmr_depth <= 5 {
                        let threshold = -3500 * (lmr_depth + 1) - if improving { 2000 } else { 0 };
                        if hist < threshold {
                            continue;
                        }
                    }
                }

                if is_quiet && lmr_depth <= 6 && !see(board, m, -30 * (lmr_depth + 1) * (lmr_depth + 1)) {
                    continue;
                }

                if !is_quiet && lmr_depth <= 5 {
                    if !picker.last_good_noisy && !see(board, m, -100 * (lmr_depth + 1)) {
                        continue;
                    }

                    let is_queen_promo = m.move_type() == MoveType::Promotion && m.promo_type() == PieceType::Queen;
                    if alpha.abs() < MATE_SCORE - 100
                        && !is_queen_promo
                        && !picker.last_see_ge_zero
                        && !picker.gives_check(board, m)
                        && eval + 120 * (lmr_depth + 1) <= alpha
                    {
                        continue;
                    }

                    if lmr_depth <= 4 && !is_queen_promo && !picker.last_see_ge_zero && hist < -2500 * (lmr_depth + 1) {
                        continue;
                    }
                }
            }

            if is_quiet && quiet_count < 64 {
                quiet_moves[quiet_count].write(m);
                quiet_count += 1;
            } else if !is_quiet && noisy_count < 32 {
                noisy_moves[noisy_count].write(m);
                noisy_count += 1;
            }

            if (ply as usize) < MAX_PLY {
                self.played_moves[ply as usize] = m;
                self.played_pieces[ply as usize] = board.piece_on[m.from()];
                self.prev_is_capture[ply as usize] = is_capture;
                self.prev_victim[ply as usize] = if is_capture { noisy_victim_index(board, m) as u8 } else { 0 };
                let pt = picker.pawn_threats(board);
                self.played_threat_state[ply as usize] = ((pt.contains(m.from()) as u8) << 1) | (pt.contains(m.to()) as u8);
            }

            let nodes_before = if ply == 0 { self.nodes } else { 0 };
            let is_see_ge_zero = lmr_applies && !is_quiet && picker.last_see_ge_zero;

            let direct_check = picker.gives_check(board, m);

            let f = m.from();
            let may_discover = !direct_check
                && m.move_type() != MoveType::EnPassant
                && !LINE[f as usize][their_king as usize].is_empty();
            let is_discovered = may_discover && {
                let dc = *discovered_candidates.get_or_insert_with(|| board.discovered_check_candidates());
                dc.contains(f) && !LINE[f as usize][their_king as usize].contains(m.to())
            };

            let undo = board.make_move(m);
            self.tt.prefetch(board.tt_hash);
            let gives_check = direct_check || is_discovered || (m.move_type() == MoveType::EnPassant && board.in_check());
            debug_assert_eq!(gives_check, board.in_check(), "gives_check mismatch on {m}");

            let ext = if m == tt_move { extension } else { 0 };
            if (ply as usize) < MAX_PLY {
                self.double_ext_stack[ply as usize] = double_exts + u8::from(ext >= 2);
            }

            let score = if moves_searched == 0 {
                let next_depth = (depth as i32 - 1 + ext).clamp(0, MAX_PLY as i32 - 1) as u8;
                let child_cut = !is_pv && !cut_node;
                if (ply as usize) < MAX_PLY {
                    self.reduction_stack[ply as usize] = 0;
                }
                -self.negamax(board, next_depth, ply + 1, -beta, -alpha, is_pv, Move::NULL, child_cut, gives_check)
            } else {
                let mut r = 0;
                if lmr_applies {
                    if self.thread_id > 0 && ((moves_searched + self.thread_id) % 2 == 0) {
                        r_1024 += 1024;
                    }
                    if gives_check {
                        r_1024 -= 1024;
                    }
                    r = (r_1024 >> 10).clamp(0, depth as i32 - 1);
                    if !is_quiet && is_see_ge_zero {
                        r = r.min(2);
                    }
                }

                let reduced = (depth as i32 - 1 - r).max(0) as u8;
                if (ply as usize) < MAX_PLY {
                    self.reduction_stack[ply as usize] = r as u8;
                }
                let mut s = -self.negamax(board, reduced, ply + 1, -alpha - 1, -alpha, false, Move::NULL, true, gives_check);
                if (ply as usize) < MAX_PLY {
                    self.reduction_stack[ply as usize] = 0;
                }

                let mut research_depth = depth - 1;
                if s > alpha && reduced < depth - 1 {
                    let has_best = best_score > -MATE_SCORE + 100;
                    if has_best && s > best_score + 30 {
                        research_depth = research_depth.saturating_add(1);
                    } else if has_best && s < best_score + 5 && research_depth > reduced + 1 {
                        research_depth -= 1;
                    }
                    s = -self.negamax(board, research_depth, ply + 1, -alpha - 1, -alpha, false, Move::NULL, !cut_node, gives_check);
                }

                if s > alpha && s < beta {
                    s = -self.negamax(board, research_depth, ply + 1, -beta, -alpha, true, Move::NULL, false, gives_check);
                }

                s
            };

            board.undo_move(m, undo);

            if ply == 0 {
                if let Some(idx) = self.root_moves.iter().position(|rm| rm.mv == m) {
                    self.root_moves[idx].nodes = self.nodes - nodes_before;
                    self.root_moves[idx].score = score;
                    self.root_moves[idx].bound = if score >= beta {
                        TTFlag::LowerBound
                    } else if score <= alpha_orig {
                        TTFlag::UpperBound
                    } else {
                        TTFlag::Exact
                    };
                }
            }
            moves_searched += 1;

            if self.stopped {
                return 0;
            }

            if score > best_score {
                best_score = score;
                if ply == 0 && !self.stopped {
                    self.root_best_move_pending = m;
                }
            }

            if score > alpha {
                alpha = score;
                best_move = m;
                if ply == 0 && !self.stopped {
                    self.root_best_move_confirmed = m;
                }
            }

            if alpha >= beta {
                let pawn_threats = picker.pawn_threats(board);
                let q_slice = unsafe { std::slice::from_raw_parts(quiet_moves.as_ptr().cast::<Move>(), quiet_count) };
                let n_slice = unsafe { std::slice::from_raw_parts(noisy_moves.as_ptr().cast::<Move>(), noisy_count) };
                self.update_cutoff_histories(board, ply, depth, m, is_quiet, prev_move, pawn_threats, q_slice, n_slice);
                break;
            }

            if !is_pv
                && !in_check
                && best_score > -MATE_SCORE + 100
                && (moves_searched >= lmp_threshold
                    || (depth <= 6
                        && alpha.abs() < MATE_SCORE - 100
                        && eval + self.futility_base + self.futility_margin * (depth as i32) <= alpha))
            {
                picker.skip_quiets();
            }
        }

        if moves_searched == 0 {
            if excluded_move != Move::NULL {
                return alpha;
            }
            if in_check {
                return -MATE_SCORE + ply as i32;
            }
            return 0;
        }

        let flag = if best_score <= alpha_orig {
            TTFlag::UpperBound
        } else if best_score >= beta {
            TTFlag::LowerBound
        } else {
            TTFlag::Exact
        };

        if !is_pv && best_score <= alpha_orig && ply > 0 {
            self.update_fail_low_history(board, ply, depth);
        }

        if excluded_move == Move::NULL && !self.stopped {
            self.tt.store(
                board.tt_hash,
                score_to_tt(best_score, ply),
                depth,
                flag,
                best_move,
                raw_eval_to_store,
                is_pv || flag == TTFlag::Exact,
            );

            let tt_move_quiet = best_move == Move::NULL
                || (board.piece_on[best_move.to()] == Piece::None
                    && best_move.move_type() != MoveType::Promotion
                    && best_move.move_type() != MoveType::EnPassant);

            if !in_check
                && tt_move_quiet
                && best_score.abs() < MATE_SCORE - MAX_PLY as i32
                && !(flag == TTFlag::LowerBound && best_score <= static_eval)
                && !(flag == TTFlag::UpperBound && best_score >= static_eval)
            {
                self.update_corrhist(board, ply, depth, best_score - static_eval);
            }
        }
        best_score
    }
}