mod accumulator;
mod features;
mod forward;
mod loader;
mod simd;
mod threats;
#[cfg(test)]
mod tests;

pub use accumulator::{Accumulator, FeatureDelta, FinnyEntry, FinnyTable, ThreatAccumulator, refresh_side_with_finny};
pub use features::{FeatureBases, feature_index_side, king_bucket, king_bucket_flip, oriented_piece, perspective_mask, psq_phase};
#[allow(unused_imports)]
pub use features::{board_psq_phase, needs_accumulator_refresh};
#[allow(unused_imports)]
pub use loader::{NetFormat, detect_format};
#[allow(unused_imports)]
pub use simd::{prefetch_psq_list, prefetch_threat_delta, prefetch_threat_rows};
#[allow(unused_imports)]
pub(crate) use threats::{
    OccBeforeSliders, SharedThreatScan, append_before_changed_square_threats_both, collect_xray_threat_diffs_both,
};
pub use threats::{
    ThreatList, append_changed_square_threats_both, collect_threats, collect_threats_both_unsorted, collect_threats_unsorted,
};

use crate::alloc::HugeBuffer;
use crate::board::Board;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

pub const HIDDEN_SIZE: usize = 512;
pub const NUM_KING_BUCKETS: usize = 16;
pub const NUM_PHASE_BUCKETS: usize = 4;
pub const NUM_INPUT_BUCKETS: usize = NUM_KING_BUCKETS * NUM_PHASE_BUCKETS;
pub const NUM_OUTPUT_BUCKETS: usize = 8;
pub const FEATURES_PER_BUCKET: usize = 768;
pub const SCALE: i32 = 400;
pub const QA: i16 = 255;
pub const QB: i16 = 64;

pub const LEGACY_NUM_INPUT_BUCKETS: usize = 10;
pub const LEGACY_NET_BYTES: usize =
    FEATURES_PER_BUCKET * LEGACY_NUM_INPUT_BUCKETS * HIDDEN_SIZE * 2 + HIDDEN_SIZE * 2 + NUM_OUTPUT_BUCKETS * 2 * HIDDEN_SIZE * 2 + NUM_OUTPUT_BUCKETS * 2;

pub const PAIR_COUNT: usize = HIDDEN_SIZE / 2;
pub const L1_SIZE: usize = 32;
pub const L1_INPUT_BLOCKS: usize = HIDDEN_SIZE / 4;
pub const L1_OUTPUT_BLOCKS: usize = L1_SIZE / 8;
pub const L1_TRANSPOSED_BLOCKS: usize = L1_INPUT_BLOCKS * L1_OUTPUT_BLOCKS;

pub const L2_IN: usize = 2 * L1_SIZE;
pub const L2_SIZE: usize = 32;
pub const L3_SIZE: usize = 1;

pub const QUANT_BITS: u32 = 6;
pub const QUANT: i32 = 1 << QUANT_BITS;
pub const QUANT_CUBED: i32 = QUANT * QUANT * QUANT;
pub const QUANT_FOURTH: i64 = (QUANT as i64) * (QUANT as i64) * (QUANT as i64) * (QUANT as i64);
pub const FT_SCALE_BITS: u32 = 7;
pub const EVAL_SCALE: i32 = 400;
pub const L1_SHIFT: u32 = 8;

pub const TOTAL_THREATS: usize = 60144;
pub const MAX_THREATS: usize = 384;

pub const MULTILAYER_NET_BYTES: usize = FEATURES_PER_BUCKET * NUM_KING_BUCKETS * HIDDEN_SIZE * 2
    + TOTAL_THREATS * HIDDEN_SIZE
    + HIDDEN_SIZE * 2
    + HIDDEN_SIZE * L1_SIZE * NUM_OUTPUT_BUCKETS
    + NUM_OUTPUT_BUCKETS * L1_SIZE * 4
    + L2_IN * NUM_OUTPUT_BUCKETS * 16 * 4
    + NUM_OUTPUT_BUCKETS * 16 * 4
    + 16 * NUM_OUTPUT_BUCKETS * 4
    + NUM_OUTPUT_BUCKETS * 4;

pub const MULTILAYER_PP_NET_BYTES: usize = MULTILAYER_NET_BYTES + crate::pawn_pairs::PAWN_PAIR_COUNT * HIDDEN_SIZE;

pub const MULTILAYER_V2_NET_BYTES: usize = FEATURES_PER_BUCKET * NUM_INPUT_BUCKETS * HIDDEN_SIZE * 2
    + (TOTAL_THREATS + crate::pawn_pairs::PAWN_PAIR_COUNT) * HIDDEN_SIZE
    + HIDDEN_SIZE * 2
    + HIDDEN_SIZE * L1_SIZE * NUM_OUTPUT_BUCKETS
    + NUM_OUTPUT_BUCKETS * L1_SIZE * 4
    + L2_IN * NUM_OUTPUT_BUCKETS * L2_SIZE * 4
    + NUM_OUTPUT_BUCKETS * L2_SIZE * 4
    + L2_SIZE * NUM_OUTPUT_BUCKETS * 4
    + NUM_OUTPUT_BUCKETS * 4;

#[repr(C, align(64))]
pub struct AccumulatorRaw {
    pub vals: [i16; HIDDEN_SIZE],
}

#[repr(C, align(64))]
pub struct Network {
    pub feature_weights: [AccumulatorRaw; FEATURES_PER_BUCKET * NUM_INPUT_BUCKETS],
    pub feature_bias: AccumulatorRaw,
    pub output_weights: [[i16; 2 * HIDDEN_SIZE]; NUM_OUTPUT_BUCKETS],
    pub output_bias: [i16; NUM_OUTPUT_BUCKETS],
    pub multilayer: Option<Box<MultilayerNet>>,
    pub has_phase_buckets: bool,
}

#[repr(C, align(64))]
pub struct MultilayerNet {
    pub head: MultilayerHead,
    pub threat_weights: Option<Box<ThreatWeights>>,
}

pub struct ThreatWeights {
    pub rows: HugeBuffer<i8>,
    pub has_pawn_pairs: bool,
}

#[cfg(test)]
impl ThreatWeights {
    pub fn random(seed: u64) -> Self {
        let mut state = seed | 1;
        let mut rows = HugeBuffer::<i8>::zeroed(TOTAL_THREATS * HIDDEN_SIZE);
        for value in rows.iter_mut() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *value = (state >> 32) as i8;
        }
        Self { rows, has_pawn_pairs: false }
    }
}

#[repr(C, align(64))]
pub struct MultilayerHead {
    pub l1_weights: [[[i8; HIDDEN_SIZE]; L1_SIZE]; NUM_OUTPUT_BUCKETS],
    pub l1_weights_t: [[[i8; 32]; L1_TRANSPOSED_BLOCKS]; NUM_OUTPUT_BUCKETS],
    pub l1_bias: [[i32; L1_SIZE]; NUM_OUTPUT_BUCKETS],
    pub l2_weights: [[[i16; L2_IN]; L2_SIZE]; NUM_OUTPUT_BUCKETS],
    pub l2_weights_t: [[[[i16; 16]; 4]; L2_IN / 2]; NUM_OUTPUT_BUCKETS],
    pub l2_bias: [[i32; L2_SIZE]; NUM_OUTPUT_BUCKETS],
    pub l3_weights: [[[i32; L3_SIZE]; L2_SIZE]; NUM_OUTPUT_BUCKETS],
    pub l3_bias: [[i32; L3_SIZE]; NUM_OUTPUT_BUCKETS],
    pub l2_size: usize,
}

static NETWORK_PTR: AtomicPtr<Network> = AtomicPtr::new(std::ptr::null_mut());
static NETWORK_INIT: OnceLock<&'static Network> = OnceLock::new();

#[inline(always)]
pub fn network() -> &'static Network {
    let ptr = NETWORK_PTR.load(Ordering::Acquire);
    if !ptr.is_null() {
        return unsafe { &*ptr };
    }
    init_network_cold()
}

#[cold]
#[inline(never)]
fn init_network_cold() -> &'static Network {
    let net = NETWORK_INIT.get_or_init(loader::init_network);
    NETWORK_PTR.store(*net as *const Network as *mut Network, Ordering::Release);
    net
}

static THREAT_WEIGHTS_PTR: AtomicPtr<Option<&'static ThreatWeights>> = AtomicPtr::new(std::ptr::null_mut());
static THREAT_WEIGHTS_INIT: OnceLock<Option<&'static ThreatWeights>> = OnceLock::new();

#[allow(dead_code)]
#[inline(always)]
pub fn threat_weights() -> Option<&'static ThreatWeights> {
    let ptr = THREAT_WEIGHTS_PTR.load(Ordering::Acquire);
    if !ptr.is_null() {
        return unsafe { *ptr };
    }
    init_threat_weights_cold()
}

#[cold]
#[inline(never)]
fn init_threat_weights_cold() -> Option<&'static ThreatWeights> {
    let weights = THREAT_WEIGHTS_INIT.get_or_init(|| network().multilayer.as_deref().and_then(|net| net.threat_weights.as_deref()));
    THREAT_WEIGHTS_PTR.store(
        weights as *const Option<&'static ThreatWeights> as *mut Option<&'static ThreatWeights>,
        Ordering::Release,
    );
    *weights
}

pub fn warmup() {
    let _ = network();
    let _ = threats::threat_tables();
    let _ = threat_weights();
}

#[inline(always)]
pub fn output_bucket(board: &Board) -> usize {
    ((board.occupied.count() as usize - 2) / 4).min(7)
}

#[inline(always)]
pub fn evaluate(board: &mut Board) -> i32 {
    board.ensure_threats_ready();
    board.ensure_accumulator_ready();
    let net = network();
    let bucket = output_bucket(board);
    let us = board.side_to_move as usize;
    let them = us ^ 1;
    if let Some(ml) = net.multilayer.as_deref() {
        let threat_us = board.threat_side_immut(us);
        let threat_them = board.threat_side_immut(them);
        return forward::forward_multilayer(board.accumulator_immut(), threat_us, threat_them, us, them, bucket, &ml.head);
    }
    simd::evaluate_acc(board.accumulator_immut(), us, them, bucket, net)
}

#[inline(always)]
pub fn evaluate_scaled(board: &mut Board, mul: i32, div: i32) -> i32 {
    board.ensure_threats_ready();
    board.ensure_accumulator_ready();
    let net = network();
    let bucket = output_bucket(board);
    let us = board.side_to_move as usize;
    let them = us ^ 1;
    if let Some(ml) = net.multilayer.as_deref() {
        let threat_us = board.threat_side_immut(us);
        let threat_them = board.threat_side_immut(them);
        let raw = forward::forward_multilayer_raw(board.accumulator_immut(), threat_us, threat_them, us, them, bucket, &ml.head);
        return ((raw * i64::from(EVAL_SCALE) * i64::from(mul)) / (QUANT_FOURTH * i64::from(div))) as i32;
    }
    simd::evaluate_acc(board.accumulator_immut(), us, them, bucket, net) * mul / div
}