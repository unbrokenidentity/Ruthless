use super::{INFINITY, MATE_SCORE, MAX_PLY, RootMove, Searcher};
use crate::board::Board;
use crate::movegen::generate_legal_moves;
use crate::time::TimeManager;
use crate::tt::TTFlag;
use crate::types::Move;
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
}