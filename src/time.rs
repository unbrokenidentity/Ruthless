use std::sync::atomic::{AtomicU64, Ordering};

use crate::board::Board;
use crate::types::Color;

pub static MOVE_OVERHEAD_MS: AtomicU64 = AtomicU64::new(15);

#[inline(always)]
pub fn move_overhead() -> u128 {
    MOVE_OVERHEAD_MS.load(Ordering::Relaxed) as u128
}

pub fn set_move_overhead(ms: u64) {
    MOVE_OVERHEAD_MS.store(ms, Ordering::Relaxed);
}

#[derive(Clone, Default, Debug)]
pub struct TimeControl {
    pub wtime: Option<u128>,
    pub btime: Option<u128>,
    pub winc: u128,
    pub binc: u128,
    pub movestogo: Option<u128>,
    pub movetime: Option<u128>,
    pub nodes: Option<u64>,
}

pub struct TimeLimits {
    pub soft_limit: Option<u128>,
    pub hard_limit: Option<u128>,
    pub fixed: bool,
    pub node_limit: Option<u64>,
}

pub struct TimeManager;

impl TimeManager {
    pub fn allocate(board: &Board, tc: &TimeControl) -> TimeLimits {
        let overhead = move_overhead();

        if let Some(nodes) = tc.nodes {
            return TimeLimits {
                soft_limit: None,
                hard_limit: None,
                fixed: false,
                node_limit: Some(nodes.max(1)),
            };
        }

        if let Some(mt) = tc.movetime {
            let t = mt.saturating_sub(overhead).max(1);
            return TimeLimits {
                soft_limit: Some(t),
                hard_limit: Some(t),
                fixed: true,
                node_limit: None,
            };
        }

        let (my_time, my_inc) = match board.side_to_move {
            Color::White => (tc.wtime, tc.winc),
            Color::Black => (tc.btime, tc.binc),
        };

        let Some(time) = my_time else {
            return TimeLimits {
                soft_limit: None,
                hard_limit: None,
                fixed: false,
                node_limit: None,
            };
        };

        if time <= overhead + 2 {
            return TimeLimits {
                soft_limit: Some(1),
                hard_limit: Some(1),
                fixed: false,
                node_limit: None,
            };
        }

        let usable_time = (time - overhead) as f64;
        let inc = my_inc as f64;

        if let Some(moves) = tc.movestogo {
            let moves = moves.clamp(2, 50) as f64;
            let base = (usable_time / moves) + 0.8 * inc;
            let soft = (base.min(usable_time * 0.35).max(1.0) as u128).min(time - overhead);
            let hard = ((base * 2.2).min(usable_time * 0.65).max(soft as f64) as u128).min(time - overhead);

            return TimeLimits {
                soft_limit: Some(soft),
                hard_limit: Some(hard),
                fixed: false,
                node_limit: None,
            };
        }

        let move_num = board.fullmove_number as f64;
        let remaining_moves = 20.0 + 35.0 * f64::exp(-0.035 * move_num);

        // keep a small increment reserve in fast games so clock doesnt bleed out early
        let inc_weight = if usable_time > inc * 15.0 { 0.82 } else { 0.72 };
        let base_time = (usable_time / remaining_moves) + inc_weight * inc;

        let min_time = (inc * 0.65).max(5.0);
        let max_soft = (usable_time * 0.30).max((inc * 0.70).min(usable_time * 0.60));
        let soft_f = base_time.max(min_time).min(max_soft).max(1.0);
        let hard_f = (base_time * 2.6).min(usable_time * 0.55).max(soft_f);

        let cap = (time - overhead).max(1);
        let soft = (soft_f as u128).clamp(1, cap);
        let hard = (hard_f as u128).clamp(soft, cap);

        TimeLimits {
            soft_limit: Some(soft),
            hard_limit: Some(hard),
            fixed: false,
            node_limit: None,
        }
    }

    #[allow(dead_code)]
    pub fn dynamic_soft_limit(
        soft_limit: u128,
        hard_limit: Option<u128>,
        prev_score: i32,
        score: i32,
        stable_iterations: u32,
        best_move_node_share: f32,
    ) -> u128 {
        let score_diff = (prev_score - score).clamp(-100, 100) as f32;
        let score_trend = if score < -100 {
            1.25
        } else {
            (0.95 + 0.0035 * score_diff).clamp(0.8, 1.3)
        };
        let pv_factor = (1.25 - 0.05 * (stable_iterations as f32)).clamp(0.7, 1.25);
        let eval_factor = if (prev_score - score).abs() < 15 { 0.85 } else { 1.15 };
        let node_factor = if best_move_node_share > 0.70 {
            0.75
        } else if best_move_node_share < 0.40 {
            1.25
        } else {
            1.0
        };

        let scaled = ((soft_limit as f32) * score_trend * pv_factor * eval_factor * node_factor)
            .min((soft_limit as f32) * 1.45) as u128;

        match hard_limit {
            Some(hard) => scaled.min(hard),
            None => scaled,
        }
    }

    #[allow(dead_code)]
    pub fn should_stop_after_iter(
        elapsed_ms: u128,
        depth: u8,
        dynamic_soft_ms: u128,
        hard_limit_ms: Option<u128>,
        stable_iterations: u32,
        score_drop: i32,
    ) -> bool {
        if elapsed_ms >= hard_limit_ms.unwrap_or(u128::MAX) {
            return true;
        }
        if depth < 3 {
            return false;
        }
        if elapsed_ms >= dynamic_soft_ms {
            return true;
        }
        // skip launching a new depth when stable and unlikely to finish within soft time
        if depth >= 6 && stable_iterations >= 2 && score_drop < 25 {
            return elapsed_ms * 100 >= dynamic_soft_ms * 62;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_fischer_allocation_stays_bounded() {
        let board = Board::default();
        let tc = TimeControl {
            wtime: Some(10_000),
            btime: Some(10_000),
            winc: 100,
            binc: 100,
            ..Default::default()
        };
        let limits = TimeManager::allocate(&board, &tc);
        let soft = limits.soft_limit.unwrap();
        let hard = limits.hard_limit.unwrap();
        assert!(soft >= 200 && soft <= 320, "unexpected 10+0.1 soft: {soft}");
        assert!(hard >= soft && hard <= 800, "unexpected 10+0.1 hard: {hard}");
    }

    #[test]
    fn critical_low_time_never_exceeds_remaining() {
        let board = Board::default();
        let tc = TimeControl {
            wtime: Some(15),
            winc: 100,
            ..Default::default()
        };
        let limits = TimeManager::allocate(&board, &tc);
        assert_eq!(limits.soft_limit, Some(1));
        assert_eq!(limits.hard_limit, Some(1));
    }

    #[test]
    fn early_stop_triggers_on_stable_iterations() {
        assert!(TimeManager::should_stop_after_iter(170, 8, 250, Some(600), 2, 5));
        assert!(!TimeManager::should_stop_after_iter(170, 8, 250, Some(600), 1, 5));
        assert!(!TimeManager::should_stop_after_iter(170, 8, 250, Some(600), 3, 40));
    }
}