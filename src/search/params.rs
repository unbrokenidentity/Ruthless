use std::sync::atomic::{AtomicI32, Ordering};

pub static RFP_BASE: AtomicI32 = AtomicI32::new(80);
pub static RFP_IMPROVING: AtomicI32 = AtomicI32::new(20);
pub static FUTILITY_BASE: AtomicI32 = AtomicI32::new(70);
pub static FUTILITY_MARGIN: AtomicI32 = AtomicI32::new(75);
pub static NMP_BASE: AtomicI32 = AtomicI32::new(3);
pub static NMP_EVAL_DIV: AtomicI32 = AtomicI32::new(200);
pub static CORR_WEIGHT: AtomicI32 = AtomicI32::new(153);
pub static CORR_LIMIT: AtomicI32 = AtomicI32::new(80);

pub const DEFAULT_LMR_BASE: i32 = 30;
pub const DEFAULT_LMR_DIVISOR: i32 = 225;
pub static LMR_BASE: AtomicI32 = AtomicI32::new(DEFAULT_LMR_BASE);
pub static LMR_DIVISOR: AtomicI32 = AtomicI32::new(DEFAULT_LMR_DIVISOR);

pub(super) const LMR_TABLE_LEN: usize = 64 * 64;
pub(super) static LMR_TABLE: [AtomicI32; LMR_TABLE_LEN] = [const { AtomicI32::new(1024) }; LMR_TABLE_LEN];

pub fn rebuild_lmr_table() {
    let base = LMR_BASE.load(Ordering::Relaxed) as f32 / 100.0;
    let div = (LMR_DIVISOR.load(Ordering::Relaxed) as f32 / 100.0).max(0.1);
    for depth in 0..64 {
        for moves in 0..64 {
            let r = if depth == 0 || moves == 0 {
                1024
            } else {
                let ln_prod = (depth as f32).ln() * (moves as f32).ln();
                (((base + ln_prod / div) * 1024.0) as i32).max(1024)
            };
            LMR_TABLE[depth * 64 + moves].store(r, Ordering::Relaxed);
        }
    }
}