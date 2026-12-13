mod kernels;

#[allow(unused_imports)]
pub(super) use kernels::{l1_forward_avx2, l2_forward_avx2_32, pairwise_side_avx2};

use super::simd::{has_avx_vnni, has_avx2, has_avx512_vnni};
use super::{
    Accumulator, EVAL_SCALE, FT_SCALE_BITS, HIDDEN_SIZE, L1_INPUT_BLOCKS, L1_OUTPUT_BLOCKS, L1_SHIFT, L1_SIZE, L1_TRANSPOSED_BLOCKS, L2_IN,
    L2_SIZE, L3_SIZE, MultilayerHead, NUM_OUTPUT_BUCKETS, PAIR_COUNT, QA, QUANT, QUANT_BITS, QUANT_CUBED, QUANT_FOURTH,
};

pub(super) const PAIRWISE_PACK_ORDER: [usize; 32] = {
    let mut order = [0usize; 32];
    let mut i = 0;
    while i < 8 {
        order[i] = i;
        order[8 + i] = 16 + i;
        order[16 + i] = 8 + i;
        order[24 + i] = 24 + i;
        i += 1;
    }
    order
};

pub(super) fn rebuild_l1_transposed(head: &mut MultilayerHead) {
    for bucket in 0..NUM_OUTPUT_BUCKETS {
        for input_block in 0..L1_INPUT_BLOCKS {
            let chunk = input_block / 8;
            let pos = (input_block % 8) * 4;
            for output_block in 0..L1_OUTPUT_BLOCKS {
                let mut block = [0i8; 32];
                for jj in 0..8 {
                    let output = output_block * 8 + jj;
                    for ii in 0..4 {
                        let input = chunk * 32 + PAIRWISE_PACK_ORDER[pos + ii];
                        block[jj * 4 + ii] = head.l1_weights[bucket][output][input];
                    }
                }
                head.l1_weights_t[bucket][input_block * L1_OUTPUT_BLOCKS + output_block] = block;
            }
        }
    }
}

pub(super) fn rebuild_l2_transposed(head: &mut MultilayerHead) {
    for bucket in 0..NUM_OUTPUT_BUCKETS {
        for pair in 0..(L2_IN / 2) {
            let i0 = pair * 2;
            let i1 = i0 + 1;
            for half in 0..4 {
                let mut block = [0i16; 16];
                for jj in 0..8 {
                    let out = half * 8 + jj;
                    block[jj * 2] = head.l2_weights[bucket][out][i0];
                    block[jj * 2 + 1] = head.l2_weights[bucket][out][i1];
                }
                head.l2_weights_t[bucket][pair][half] = block;
            }
        }
    }
}

#[allow(dead_code)]
pub(super) fn pairwise_side_scalar(vals: &[i16; HIDDEN_SIZE], out: &mut [u8; PAIR_COUNT]) -> u64 {
    let mut nnz = 0u64;
    for i in 0..PAIR_COUNT {
        let a = i32::from(vals[i]).max(0).min(i32::from(QA));
        let b = i32::from(vals[i + PAIR_COUNT]).min(i32::from(QA));
        out[i] = (((a << FT_SCALE_BITS) * b) >> 16).max(0).min(255) as u8;
        if out[i] != 0 {
            nnz |= 1u64 << (i / 4);
        }
    }
    nnz
}

#[allow(dead_code)]
pub(super) fn l1_forward_scalar(weights: &[[i8; HIDDEN_SIZE]; L1_SIZE], bias: &[i32; L1_SIZE], input: &[u8; HIDDEN_SIZE], out: &mut [i16; L2_IN]) {
    for j in 0..L1_SIZE {
        let mut sum = 0i64;
        for i in 0..HIDDEN_SIZE {
            sum += i64::from(input[i]) * i64::from(weights[j][i]);
        }
        let output = ((sum as i32).wrapping_add(bias[j])) >> L1_SHIFT;
        let clamped = output.max(0).min(QUANT);
        out[j] = (clamped << QUANT_BITS) as i16;
        out[L1_SIZE + j] = (clamped * clamped) as i16;
    }
}

#[allow(dead_code)]
pub(super) fn l2_forward_scalar(weights: &[[i16; L2_IN]; L2_SIZE], bias: &[i32; L2_SIZE], input: &[i16; L2_IN], l2_size: usize, out: &mut [i32; L2_SIZE]) {
    for j in 0..l2_size {
        let mut sum = i64::from(bias[j]);
        for i in 0..L2_IN {
            sum += i64::from(input[i]) * i64::from(weights[j][i]);
        }
        out[j] = sum as i32;
    }
}

#[inline(always)]
fn l3_forward_raw(weights: &[[i32; L3_SIZE]; L2_SIZE], bias: &[i32; L3_SIZE], input: &[i32; L2_SIZE], l2_size: usize) -> i64 {
    let mut result = i64::from(bias[0]);
    for i in 0..l2_size {
        let activated = input[i].max(0).min(QUANT_CUBED);
        result += i64::from(activated) * i64::from(weights[i][0]);
    }
    result
}

#[cfg(test)]
fn l3_forward_scalar(weights: &[[i32; L3_SIZE]; L2_SIZE], bias: &[i32; L3_SIZE], input: &[i32; L2_SIZE], l2_size: usize) -> i32 {
    let result = l3_forward_raw(weights, bias, input, l2_size);
    (result * i64::from(EVAL_SCALE) / QUANT_FOURTH) as i32
}

#[cfg(test)]
pub(super) fn forward_scalar(acc: &Accumulator, us: usize, them: usize, bucket: usize, head: &MultilayerHead) -> i32 {
    let mut input = [0u8; HIDDEN_SIZE];
    pairwise_side_scalar(&acc.vals[us], (&mut input[..PAIR_COUNT]).try_into().unwrap());
    pairwise_side_scalar(&acc.vals[them], (&mut input[PAIR_COUNT..]).try_into().unwrap());

    let mut l1 = [0i16; L2_IN];
    l1_forward_scalar(&head.l1_weights[bucket], &head.l1_bias[bucket], &input, &mut l1);

    let mut l2 = [0i32; L2_SIZE];
    l2_forward_scalar(&head.l2_weights[bucket], &head.l2_bias[bucket], &l1, head.l2_size, &mut l2);

    l3_forward_scalar(&head.l3_weights[bucket], &head.l3_bias[bucket], &l2, head.l2_size)
}

#[inline(always)]
fn pairwise_side(vals: &[i16; HIDDEN_SIZE], out: &mut [u8; PAIR_COUNT]) -> u64 {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        return unsafe { kernels::pairwise_side_avx512::<true>(vals, out) };
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            return unsafe { kernels::pairwise_side_avx2::<true>(vals, out) };
        }
    }
    pairwise_side_scalar(vals, out)
}

#[inline(always)]
fn l1_forward(
    weights: &[[i8; HIDDEN_SIZE]; L1_SIZE],
    transposed: &[[i8; 32]; L1_TRANSPOSED_BLOCKS],
    bias: &[i32; L1_SIZE],
    input: &[u8; HIDDEN_SIZE],
    nnz: [u64; 2],
    out: &mut [i16; L2_IN],
) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        if has_avx512_vnni() {
            unsafe { kernels::l1_forward_avx512_vnni(transposed, bias, input, nnz, out) };
        } else {
            unsafe { kernels::l1_forward_avx512(transposed, bias, input, nnz, out) };
        }
        let _ = weights;
        return;
    }

    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            if has_avx_vnni() {
                unsafe { kernels::l1_forward_avx2_vnni(transposed, bias, input, nnz, out) };
            } else {
                unsafe { kernels::l1_forward_avx2(transposed, bias, input, nnz, out) };
            }
            return;
        }
    }

    let _ = (transposed, nnz);
    l1_forward_scalar(weights, bias, input, out);
}

#[inline(always)]
fn l2_forward(
    weights: &[[i16; L2_IN]; L2_SIZE],
    transposed: &[[[i16; 16]; 4]; L2_IN / 2],
    bias: &[i32; L2_SIZE],
    input: &[i16; L2_IN],
    l2_size: usize,
    out: &mut [i32; L2_SIZE],
) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        if l2_size == 32 {
            unsafe { kernels::l2_forward_avx512_32(transposed, bias, input, out) };
        } else {
            unsafe { kernels::l2_forward_avx512_16(transposed, bias, input, out) };
        }
        let _ = weights;
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            if l2_size == 32 {
                unsafe { kernels::l2_forward_avx2_32(transposed, bias, input, out) };
            } else {
                unsafe { kernels::l2_forward_avx2_16(transposed, bias, input, out) };
            }
            return;
        }
    }
    let _ = transposed;
    l2_forward_scalar(weights, bias, input, l2_size, out);
}

#[repr(C, align(64))]
struct Align64<T>(T);

pub(super) fn forward_multilayer_raw(acc: &Accumulator, us: usize, them: usize, bucket: usize, head: &MultilayerHead) -> i64 {
    let mut input = Align64([0u8; HIDDEN_SIZE]);
    let nnz_us = pairwise_side(&acc.vals[us], (&mut input.0[..PAIR_COUNT]).try_into().unwrap());
    let nnz_them = pairwise_side(&acc.vals[them], (&mut input.0[PAIR_COUNT..]).try_into().unwrap());

    let mut l1 = Align64([0i16; L2_IN]);
    l1_forward(&head.l1_weights[bucket], &head.l1_weights_t[bucket], &head.l1_bias[bucket], &input.0, [nnz_us, nnz_them], &mut l1.0);

    let mut l2 = Align64([0i32; L2_SIZE]);
    l2_forward(&head.l2_weights[bucket], &head.l2_weights_t[bucket], &head.l2_bias[bucket], &l1.0, head.l2_size, &mut l2.0);

    l3_forward_raw(&head.l3_weights[bucket], &head.l3_bias[bucket], &l2.0, head.l2_size)
}

pub(super) fn forward_multilayer(acc: &Accumulator, us: usize, them: usize, bucket: usize, head: &MultilayerHead) -> i32 {
    let raw = forward_multilayer_raw(acc, us, them, bucket, head);
    (raw * i64::from(EVAL_SCALE) / QUANT_FOURTH) as i32
}