use super::super::{
    FT_SCALE_BITS, HIDDEN_SIZE, L1_OUTPUT_BLOCKS, L1_SHIFT, L1_SIZE, L1_TRANSPOSED_BLOCKS, L2_IN, L2_SIZE, PAIR_COUNT, QA, QUANT, QUANT_BITS,
};

#[cfg(target_arch = "x86_64")]
const NNZ_TABLE: [[u16; 8]; 256] = {
    let mut table = [[0u16; 8]; 256];
    let mut byte = 0usize;
    while byte < 256 {
        let mut bits = byte;
        let mut k = 0usize;
        while bits != 0 {
            table[byte][k] = bits.trailing_zeros() as u16;
            bits &= bits - 1;
            k += 1;
        }
        byte += 1;
    }
    table
};

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn find_nnz_avx2(nnz: [u64; 2], out: &mut [u16; 136]) -> usize {
    use std::arch::x86_64::*;
    unsafe {
        let mut count = 0usize;
        let mut base = _mm_setzero_si128();
        let inc = _mm_set1_epi16(8);
        let out_ptr = out.as_mut_ptr();

        for &word in &nnz {
            let mut w = word;
            for _ in 0..8 {
                let byte = (w & 0xFF) as usize;
                let offsets = _mm_loadu_si128(NNZ_TABLE[byte].as_ptr() as *const __m128i);
                _mm_storeu_si128(out_ptr.add(count) as *mut __m128i, _mm_add_epi16(offsets, base));
                count += byte.count_ones() as usize;
                base = _mm_add_epi16(base, inc);
                w >>= 8;
            }
        }
        count
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(in crate::nnue) unsafe fn pairwise_side_avx2<const PACKED: bool>(vals: &[i16; HIDDEN_SIZE], out: &mut [u8; PAIR_COUNT]) -> u64 {
    use std::arch::x86_64::*;
    unsafe {
        debug_assert_eq!(vals.as_ptr() as usize % 32, 0);
        let ptr = vals.as_ptr();

        let zero = _mm256_setzero_si256();
        let qa = _mm256_set1_epi16(QA);

        let pair = |offset: usize| {
            let lo = _mm256_load_si256(ptr.add(offset) as *const __m256i);
            let hi = _mm256_load_si256(ptr.add(offset + PAIR_COUNT) as *const __m256i);
            let a = _mm256_min_epi16(_mm256_max_epi16(lo, zero), qa);
            let b = _mm256_min_epi16(hi, qa);
            _mm256_mulhi_epi16(_mm256_slli_epi16::<{ FT_SCALE_BITS as i32 }>(a), b)
        };

        let mut nnz = 0u64;
        let mut i = 0;
        while i < PAIR_COUNT {
            let p0 = pair(i);
            let p1 = pair(i + 16);
            let packed = _mm256_packus_epi16(p0, p1);
            let packed = if PACKED {
                packed
            } else {
                _mm256_permute4x64_epi64::<0b11_01_10_00>(packed)
            };
            _mm256_storeu_si256(out.as_mut_ptr().add(i) as *mut __m256i, packed);
            let zero_dwords = _mm256_castsi256_ps(_mm256_cmpeq_epi32(packed, zero));
            let bits = !(_mm256_movemask_ps(zero_dwords) as u64) & 0xFF;
            nnz |= bits << (i / 4);
            i += 32;
        }
        nnz
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn pairwise_side_avx512<const PACKED: bool>(vals: &[i16; HIDDEN_SIZE], out: &mut [u8; PAIR_COUNT]) -> u64 {
    use std::arch::x86_64::*;
    unsafe {
        debug_assert_eq!(vals.as_ptr() as usize % 64, 0);
        let ptr = vals.as_ptr();

        let zero = _mm512_setzero_si512();
        let qa = _mm512_set1_epi16(QA);
        let perm = if PACKED {
            _mm512_setr_epi64(0, 4, 2, 6, 1, 5, 3, 7)
        } else {
            _mm512_setr_epi64(0, 2, 4, 6, 1, 3, 5, 7)
        };

        let pair = |offset: usize| {
            let lo = _mm512_load_si512(ptr.add(offset) as *const __m512i);
            let hi = _mm512_load_si512(ptr.add(offset + PAIR_COUNT) as *const __m512i);
            let a = _mm512_min_epi16(_mm512_max_epi16(lo, zero), qa);
            let b = _mm512_min_epi16(hi, qa);
            _mm512_mulhi_epi16(_mm512_slli_epi16::<{ FT_SCALE_BITS as i32 }>(a), b)
        };

        let mut nnz = 0u64;
        let mut i = 0;
        while i < PAIR_COUNT {
            let p0 = pair(i);
            let p1 = pair(i + 32);
            let packed = _mm512_permutexvar_epi64(perm, _mm512_packus_epi16(p0, p1));
            _mm512_storeu_si512(out.as_mut_ptr().add(i) as *mut __m512i, packed);
            let nz = _mm512_test_epi32_mask(packed, packed) as u64;
            nnz |= nz << (i / 4);
            i += 64;
        }
        nnz
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(in crate::nnue) unsafe fn l1_forward_avx2(
    weights: &[[i8; 32]; L1_TRANSPOSED_BLOCKS],
    bias: &[i32; L1_SIZE],
    input: &[u8; HIDDEN_SIZE],
    nnz: [u64; 2],
    out: &mut [i16; L2_IN],
) {
    use std::arch::x86_64::*;
    unsafe {
        let ones = _mm256_set1_epi16(1);
        let mut acc0 = _mm256_setzero_si256();
        let mut acc1 = _mm256_setzero_si256();
        let mut acc2 = _mm256_setzero_si256();
        let mut acc3 = _mm256_setzero_si256();
        let mut acc4 = _mm256_setzero_si256();
        let mut acc5 = _mm256_setzero_si256();
        let mut acc6 = _mm256_setzero_si256();
        let mut acc7 = _mm256_setzero_si256();

        macro_rules! block4 {
            ($index:expr, $a0:ident, $a1:ident, $a2:ident, $a3:ident) => {{
                let idx = $index;
                let x = _mm256_set1_epi32(std::ptr::read_unaligned(input.as_ptr().add(idx * 4) as *const i32));
                let w = weights.as_ptr().add(idx * L1_OUTPUT_BLOCKS) as *const __m256i;
                $a0 = _mm256_add_epi32($a0, _mm256_madd_epi16(_mm256_maddubs_epi16(x, _mm256_load_si256(w)), ones));
                $a1 = _mm256_add_epi32($a1, _mm256_madd_epi16(_mm256_maddubs_epi16(x, _mm256_load_si256(w.add(1))), ones));
                $a2 = _mm256_add_epi32($a2, _mm256_madd_epi16(_mm256_maddubs_epi16(x, _mm256_load_si256(w.add(2))), ones));
                $a3 = _mm256_add_epi32($a3, _mm256_madd_epi16(_mm256_maddubs_epi16(x, _mm256_load_si256(w.add(3))), ones));
            }};
        }

        let mut nnz_indices = [0u16; 136];
        let nnz_count = find_nnz_avx2(nnz, &mut nnz_indices);
        let mut i = 0usize;
        while i + 1 < nnz_count {
            let i0 = *nnz_indices.get_unchecked(i) as usize;
            let i1 = *nnz_indices.get_unchecked(i + 1) as usize;
            block4!(i0, acc0, acc1, acc2, acc3);
            block4!(i1, acc4, acc5, acc6, acc7);
            i += 2;
        }
        if i < nnz_count {
            let i0 = *nnz_indices.get_unchecked(i) as usize;
            block4!(i0, acc0, acc1, acc2, acc3);
        }

        acc0 = _mm256_add_epi32(acc0, acc4);
        acc1 = _mm256_add_epi32(acc1, acc5);
        acc2 = _mm256_add_epi32(acc2, acc6);
        acc3 = _mm256_add_epi32(acc3, acc7);

        let zero = _mm256_setzero_si256();
        let quant = _mm256_set1_epi32(QUANT);
        macro_rules! finish {
            ($acc:expr, $group:expr) => {{
                let biased = _mm256_add_epi32($acc, _mm256_loadu_si256(bias.as_ptr().add(($group) * 8) as *const __m256i));
                let shifted = _mm256_srai_epi32::<{ L1_SHIFT as i32 }>(biased);
                let clamped = _mm256_min_epi32(_mm256_max_epi32(shifted, zero), quant);
                let crelu = _mm256_slli_epi32::<{ QUANT_BITS as i32 }>(clamped);
                let screlu = _mm256_mullo_epi32(clamped, clamped);
                let crelu16 = _mm256_permute4x64_epi64::<0b11_01_10_00>(_mm256_packs_epi32(crelu, zero));
                let screlu16 = _mm256_permute4x64_epi64::<0b11_01_10_00>(_mm256_packs_epi32(screlu, zero));
                _mm_storeu_si128(out.as_mut_ptr().add(($group) * 8) as *mut __m128i, _mm256_castsi256_si128(crelu16));
                _mm_storeu_si128(out.as_mut_ptr().add(L1_SIZE + ($group) * 8) as *mut __m128i, _mm256_castsi256_si128(screlu16));
            }};
        }
        finish!(acc0, 0);
        finish!(acc1, 1);
        finish!(acc2, 2);
        finish!(acc3, 3);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avxvnni")]
#[allow(dead_code)]
pub(super) unsafe fn l1_forward_avx2_vnni(
    weights: &[[i8; 32]; L1_TRANSPOSED_BLOCKS],
    bias: &[i32; L1_SIZE],
    input: &[u8; HIDDEN_SIZE],
    nnz: [u64; 2],
    out: &mut [i16; L2_IN],
) {
    use std::arch::x86_64::*;
    unsafe {
        let mut acc0 = _mm256_setzero_si256();
        let mut acc1 = _mm256_setzero_si256();
        let mut acc2 = _mm256_setzero_si256();
        let mut acc3 = _mm256_setzero_si256();
        let mut acc4 = _mm256_setzero_si256();
        let mut acc5 = _mm256_setzero_si256();
        let mut acc6 = _mm256_setzero_si256();
        let mut acc7 = _mm256_setzero_si256();

        macro_rules! block4 {
            ($index:expr, $a0:ident, $a1:ident, $a2:ident, $a3:ident) => {{
                let idx = $index;
                let x = _mm256_set1_epi32(std::ptr::read_unaligned(input.as_ptr().add(idx * 4) as *const i32));
                let w = weights.as_ptr().add(idx * L1_OUTPUT_BLOCKS) as *const __m256i;
                $a0 = _mm256_dpbusd_avx_epi32($a0, x, _mm256_load_si256(w));
                $a1 = _mm256_dpbusd_avx_epi32($a1, x, _mm256_load_si256(w.add(1)));
                $a2 = _mm256_dpbusd_avx_epi32($a2, x, _mm256_load_si256(w.add(2)));
                $a3 = _mm256_dpbusd_avx_epi32($a3, x, _mm256_load_si256(w.add(3)));
            }};
        }

        let mut nnz_indices = [0u16; 136];
        let nnz_count = find_nnz_avx2(nnz, &mut nnz_indices);
        let mut i = 0usize;
        while i + 1 < nnz_count {
            let i0 = *nnz_indices.get_unchecked(i) as usize;
            let i1 = *nnz_indices.get_unchecked(i + 1) as usize;
            block4!(i0, acc0, acc1, acc2, acc3);
            block4!(i1, acc4, acc5, acc6, acc7);
            i += 2;
        }
        if i < nnz_count {
            let i0 = *nnz_indices.get_unchecked(i) as usize;
            block4!(i0, acc0, acc1, acc2, acc3);
        }

        acc0 = _mm256_add_epi32(acc0, acc4);
        acc1 = _mm256_add_epi32(acc1, acc5);
        acc2 = _mm256_add_epi32(acc2, acc6);
        acc3 = _mm256_add_epi32(acc3, acc7);

        let zero = _mm256_setzero_si256();
        let quant = _mm256_set1_epi32(QUANT);
        macro_rules! finish {
            ($acc:expr, $group:expr) => {{
                let biased = _mm256_add_epi32($acc, _mm256_loadu_si256(bias.as_ptr().add(($group) * 8) as *const __m256i));
                let shifted = _mm256_srai_epi32::<{ L1_SHIFT as i32 }>(biased);
                let clamped = _mm256_min_epi32(_mm256_max_epi32(shifted, zero), quant);
                let crelu = _mm256_slli_epi32::<{ QUANT_BITS as i32 }>(clamped);
                let screlu = _mm256_mullo_epi32(clamped, clamped);
                let crelu16 = _mm256_permute4x64_epi64::<0b11_01_10_00>(_mm256_packs_epi32(crelu, zero));
                let screlu16 = _mm256_permute4x64_epi64::<0b11_01_10_00>(_mm256_packs_epi32(screlu, zero));
                _mm_storeu_si128(out.as_mut_ptr().add(($group) * 8) as *mut __m128i, _mm256_castsi256_si128(crelu16));
                _mm_storeu_si128(out.as_mut_ptr().add(L1_SIZE + ($group) * 8) as *mut __m128i, _mm256_castsi256_si128(screlu16));
            }};
        }
        finish!(acc0, 0);
        finish!(acc1, 1);
        finish!(acc2, 2);
        finish!(acc3, 3);
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw,avx2")]
pub(super) unsafe fn l1_forward_avx512(
    weights: &[[i8; 32]; L1_TRANSPOSED_BLOCKS],
    bias: &[i32; L1_SIZE],
    input: &[u8; HIDDEN_SIZE],
    nnz: [u64; 2],
    out: &mut [i16; L2_IN],
) {
    use std::arch::x86_64::*;
    unsafe {
        let ones = _mm512_set1_epi16(1);
        let mut acc0 = _mm512_setzero_si512();
        let mut acc1 = _mm512_setzero_si512();
        let mut acc2 = _mm512_setzero_si512();
        let mut acc3 = _mm512_setzero_si512();

        macro_rules! block4 {
            ($index:expr, $a0:ident, $a1:ident) => {{
                let idx = $index;
                let x = _mm512_set1_epi32(std::ptr::read_unaligned(input.as_ptr().add(idx * 4) as *const i32));
                let w = weights.as_ptr().add(idx * L1_OUTPUT_BLOCKS) as *const __m512i;
                $a0 = _mm512_add_epi32($a0, _mm512_madd_epi16(_mm512_maddubs_epi16(x, _mm512_load_si512(w)), ones));
                $a1 = _mm512_add_epi32($a1, _mm512_madd_epi16(_mm512_maddubs_epi16(x, _mm512_load_si512(w.add(1))), ones));
            }};
        }

        let mut nnz_indices = [0u16; 136];
        let nnz_count = find_nnz_avx2(nnz, &mut nnz_indices);
        let mut i = 0usize;
        while i + 1 < nnz_count {
            let i0 = *nnz_indices.get_unchecked(i) as usize;
            let i1 = *nnz_indices.get_unchecked(i + 1) as usize;
            block4!(i0, acc0, acc1);
            block4!(i1, acc2, acc3);
            i += 2;
        }
        if i < nnz_count {
            let i0 = *nnz_indices.get_unchecked(i) as usize;
            block4!(i0, acc0, acc1);
        }

        acc0 = _mm512_add_epi32(acc0, acc2);
        acc1 = _mm512_add_epi32(acc1, acc3);

        let zero = _mm512_setzero_si512();
        let quant = _mm512_set1_epi32(QUANT);
        macro_rules! finish {
            ($acc:expr, $offset:expr) => {{
                let biased = _mm512_add_epi32($acc, _mm512_loadu_si512(bias.as_ptr().add($offset) as *const __m512i));
                let shifted = _mm512_srai_epi32::<{ L1_SHIFT as i32 }>(biased);
                let clamped = _mm512_min_epi32(_mm512_max_epi32(shifted, zero), quant);
                let crelu = _mm512_slli_epi32::<{ QUANT_BITS as i32 }>(clamped);
                let screlu = _mm512_mullo_epi32(clamped, clamped);
                _mm256_storeu_si256(out.as_mut_ptr().add($offset) as *mut __m256i, _mm512_cvtepi32_epi16(crelu));
                _mm256_storeu_si256(
                    out.as_mut_ptr().add(L1_SIZE + $offset) as *mut __m256i,
                    _mm512_cvtepi32_epi16(screlu),
                );
            }};
        }
        finish!(acc0, 0);
        finish!(acc1, 16);
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni,avx2")]
pub(super) unsafe fn l1_forward_avx512_vnni(
    weights: &[[i8; 32]; L1_TRANSPOSED_BLOCKS],
    bias: &[i32; L1_SIZE],
    input: &[u8; HIDDEN_SIZE],
    nnz: [u64; 2],
    out: &mut [i16; L2_IN],
) {
    use std::arch::x86_64::*;
    unsafe {
        let mut acc0 = _mm512_setzero_si512();
        let mut acc1 = _mm512_setzero_si512();
        let mut acc2 = _mm512_setzero_si512();
        let mut acc3 = _mm512_setzero_si512();
        let mut acc4 = _mm512_setzero_si512();
        let mut acc5 = _mm512_setzero_si512();
        let mut acc6 = _mm512_setzero_si512();
        let mut acc7 = _mm512_setzero_si512();

        macro_rules! block4 {
            ($index:expr, $a0:ident, $a1:ident) => {{
                let idx = $index;
                let x = _mm512_set1_epi32(std::ptr::read_unaligned(input.as_ptr().add(idx * 4) as *const i32));
                let w = weights.as_ptr().add(idx * L1_OUTPUT_BLOCKS) as *const __m512i;
                $a0 = _mm512_dpbusd_epi32($a0, x, _mm512_load_si512(w));
                $a1 = _mm512_dpbusd_epi32($a1, x, _mm512_load_si512(w.add(1)));
            }};
        }

        let mut nnz_indices = [0u16; 136];
        let nnz_count = find_nnz_avx2(nnz, &mut nnz_indices);
        let mut i = 0usize;
        while i + 3 < nnz_count {
            let i0 = *nnz_indices.get_unchecked(i) as usize;
            let i1 = *nnz_indices.get_unchecked(i + 1) as usize;
            let i2 = *nnz_indices.get_unchecked(i + 2) as usize;
            let i3 = *nnz_indices.get_unchecked(i + 3) as usize;
            block4!(i0, acc0, acc1);
            block4!(i1, acc2, acc3);
            block4!(i2, acc4, acc5);
            block4!(i3, acc6, acc7);
            i += 4;
        }
        while i < nnz_count {
            let i0 = *nnz_indices.get_unchecked(i) as usize;
            block4!(i0, acc0, acc1);
            i += 1;
        }

        acc0 = _mm512_add_epi32(_mm512_add_epi32(acc0, acc2), _mm512_add_epi32(acc4, acc6));
        acc1 = _mm512_add_epi32(_mm512_add_epi32(acc1, acc3), _mm512_add_epi32(acc5, acc7));

        let zero = _mm512_setzero_si512();
        let quant = _mm512_set1_epi32(QUANT);
        macro_rules! finish {
            ($acc:expr, $offset:expr) => {{
                let biased = _mm512_add_epi32($acc, _mm512_loadu_si512(bias.as_ptr().add($offset) as *const __m512i));
                let shifted = _mm512_srai_epi32::<{ L1_SHIFT as i32 }>(biased);
                let clamped = _mm512_min_epi32(_mm512_max_epi32(shifted, zero), quant);
                let crelu = _mm512_slli_epi32::<{ QUANT_BITS as i32 }>(clamped);
                let screlu = _mm512_mullo_epi32(clamped, clamped);
                _mm256_storeu_si256(out.as_mut_ptr().add($offset) as *mut __m256i, _mm512_cvtepi32_epi16(crelu));
                _mm256_storeu_si256(
                    out.as_mut_ptr().add(L1_SIZE + $offset) as *mut __m256i,
                    _mm512_cvtepi32_epi16(screlu),
                );
            }};
        }
        finish!(acc0, 0);
        finish!(acc1, 16);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn l2_forward_avx2_16(
    transposed: &[[[i16; 16]; 4]; L2_IN / 2],
    bias: &[i32; L2_SIZE],
    input: &[i16; L2_IN],
    out: &mut [i32; L2_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let mut acc0 = _mm256_setzero_si256();
        let mut acc1 = _mm256_setzero_si256();
        let mut acc2 = _mm256_setzero_si256();
        let mut acc3 = _mm256_setzero_si256();

        let in_ptr = input.as_ptr() as *const i32;
        let w_ptr = transposed.as_ptr() as *const __m256i;
        let mut pair = 0usize;
        while pair < L2_IN / 2 {
            let x0 = _mm256_set1_epi32(std::ptr::read_unaligned(in_ptr.add(pair)));
            let x1 = _mm256_set1_epi32(std::ptr::read_unaligned(in_ptr.add(pair + 1)));
            let w = w_ptr.add(pair * 4);
            acc0 = _mm256_add_epi32(acc0, _mm256_madd_epi16(x0, _mm256_load_si256(w)));
            acc1 = _mm256_add_epi32(acc1, _mm256_madd_epi16(x0, _mm256_load_si256(w.add(1))));
            acc2 = _mm256_add_epi32(acc2, _mm256_madd_epi16(x1, _mm256_load_si256(w.add(4))));
            acc3 = _mm256_add_epi32(acc3, _mm256_madd_epi16(x1, _mm256_load_si256(w.add(5))));
            pair += 2;
        }

        acc0 = _mm256_add_epi32(acc0, acc2);
        acc1 = _mm256_add_epi32(acc1, acc3);

        let b0 = _mm256_loadu_si256(bias.as_ptr() as *const __m256i);
        let b1 = _mm256_loadu_si256(bias.as_ptr().add(8) as *const __m256i);
        _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, _mm256_add_epi32(acc0, b0));
        _mm256_storeu_si256(out.as_mut_ptr().add(8) as *mut __m256i, _mm256_add_epi32(acc1, b1));
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(in crate::nnue) unsafe fn l2_forward_avx2_32(
    transposed: &[[[i16; 16]; 4]; L2_IN / 2],
    bias: &[i32; L2_SIZE],
    input: &[i16; L2_IN],
    out: &mut [i32; L2_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let mut acc0 = _mm256_setzero_si256();
        let mut acc1 = _mm256_setzero_si256();
        let mut acc2 = _mm256_setzero_si256();
        let mut acc3 = _mm256_setzero_si256();
        let mut acc4 = _mm256_setzero_si256();
        let mut acc5 = _mm256_setzero_si256();
        let mut acc6 = _mm256_setzero_si256();
        let mut acc7 = _mm256_setzero_si256();

        let in_ptr = input.as_ptr() as *const i32;
        let w_ptr = transposed.as_ptr() as *const __m256i;
        let mut pair = 0usize;
        while pair < L2_IN / 2 {
            let x0 = _mm256_set1_epi32(std::ptr::read_unaligned(in_ptr.add(pair)));
            let x1 = _mm256_set1_epi32(std::ptr::read_unaligned(in_ptr.add(pair + 1)));
            let w = w_ptr.add(pair * 4);
            acc0 = _mm256_add_epi32(acc0, _mm256_madd_epi16(x0, _mm256_load_si256(w)));
            acc1 = _mm256_add_epi32(acc1, _mm256_madd_epi16(x0, _mm256_load_si256(w.add(1))));
            acc2 = _mm256_add_epi32(acc2, _mm256_madd_epi16(x0, _mm256_load_si256(w.add(2))));
            acc3 = _mm256_add_epi32(acc3, _mm256_madd_epi16(x0, _mm256_load_si256(w.add(3))));
            acc4 = _mm256_add_epi32(acc4, _mm256_madd_epi16(x1, _mm256_load_si256(w.add(4))));
            acc5 = _mm256_add_epi32(acc5, _mm256_madd_epi16(x1, _mm256_load_si256(w.add(5))));
            acc6 = _mm256_add_epi32(acc6, _mm256_madd_epi16(x1, _mm256_load_si256(w.add(6))));
            acc7 = _mm256_add_epi32(acc7, _mm256_madd_epi16(x1, _mm256_load_si256(w.add(7))));
            pair += 2;
        }

        acc0 = _mm256_add_epi32(acc0, acc4);
        acc1 = _mm256_add_epi32(acc1, acc5);
        acc2 = _mm256_add_epi32(acc2, acc6);
        acc3 = _mm256_add_epi32(acc3, acc7);

        let b_ptr = bias.as_ptr() as *const __m256i;
        let o_ptr = out.as_mut_ptr() as *mut __m256i;
        _mm256_storeu_si256(o_ptr, _mm256_add_epi32(acc0, _mm256_loadu_si256(b_ptr)));
        _mm256_storeu_si256(o_ptr.add(1), _mm256_add_epi32(acc1, _mm256_loadu_si256(b_ptr.add(1))));
        _mm256_storeu_si256(o_ptr.add(2), _mm256_add_epi32(acc2, _mm256_loadu_si256(b_ptr.add(2))));
        _mm256_storeu_si256(o_ptr.add(3), _mm256_add_epi32(acc3, _mm256_loadu_si256(b_ptr.add(3))));
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn l2_forward_avx512_16(
    transposed: &[[[i16; 16]; 4]; L2_IN / 2],
    bias: &[i32; L2_SIZE],
    input: &[i16; L2_IN],
    out: &mut [i32; L2_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let mut acc0 = _mm512_setzero_si512();
        let mut acc1 = _mm512_setzero_si512();

        let in_ptr = input.as_ptr() as *const i32;
        let w_ptr = transposed.as_ptr() as *const __m512i;
        let mut pair = 0usize;
        while pair < L2_IN / 2 {
            let x0 = _mm512_set1_epi32(std::ptr::read_unaligned(in_ptr.add(pair)));
            let x1 = _mm512_set1_epi32(std::ptr::read_unaligned(in_ptr.add(pair + 1)));
            let w = w_ptr.add(pair * 2);
            acc0 = _mm512_add_epi32(acc0, _mm512_madd_epi16(x0, _mm512_load_si512(w)));
            acc1 = _mm512_add_epi32(acc1, _mm512_madd_epi16(x1, _mm512_load_si512(w.add(2))));
            pair += 2;
        }

        acc0 = _mm512_add_epi32(acc0, acc1);
        let b0 = _mm512_loadu_si512(bias.as_ptr() as *const __m512i);
        _mm512_storeu_si512(out.as_mut_ptr() as *mut __m512i, _mm512_add_epi32(acc0, b0));
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn l2_forward_avx512_32(
    transposed: &[[[i16; 16]; 4]; L2_IN / 2],
    bias: &[i32; L2_SIZE],
    input: &[i16; L2_IN],
    out: &mut [i32; L2_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let mut acc0 = _mm512_setzero_si512();
        let mut acc1 = _mm512_setzero_si512();
        let mut acc2 = _mm512_setzero_si512();
        let mut acc3 = _mm512_setzero_si512();

        let in_ptr = input.as_ptr() as *const i32;
        let w_ptr = transposed.as_ptr() as *const __m512i;
        let mut pair = 0usize;
        while pair < L2_IN / 2 {
            let x0 = _mm512_set1_epi32(std::ptr::read_unaligned(in_ptr.add(pair)));
            let x1 = _mm512_set1_epi32(std::ptr::read_unaligned(in_ptr.add(pair + 1)));
            let w = w_ptr.add(pair * 2);
            acc0 = _mm512_add_epi32(acc0, _mm512_madd_epi16(x0, _mm512_load_si512(w)));
            acc1 = _mm512_add_epi32(acc1, _mm512_madd_epi16(x0, _mm512_load_si512(w.add(1))));
            acc2 = _mm512_add_epi32(acc2, _mm512_madd_epi16(x1, _mm512_load_si512(w.add(2))));
            acc3 = _mm512_add_epi32(acc3, _mm512_madd_epi16(x1, _mm512_load_si512(w.add(3))));
            pair += 2;
        }

        acc0 = _mm512_add_epi32(acc0, acc2);
        acc1 = _mm512_add_epi32(acc1, acc3);

        let b_ptr = bias.as_ptr() as *const __m512i;
        let o_ptr = out.as_mut_ptr() as *mut __m512i;
        _mm512_storeu_si512(o_ptr, _mm512_add_epi32(acc0, _mm512_loadu_si512(b_ptr)));
        _mm512_storeu_si512(o_ptr.add(1), _mm512_add_epi32(acc1, _mm512_loadu_si512(b_ptr.add(1))));
    }
}