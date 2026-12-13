use super::prefetch_lines;
use super::super::{Accumulator, HIDDEN_SIZE, Network, QA, QB, SCALE, ThreatWeights};

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn vec_add_avx2(acc: &mut [i16; HIDDEN_SIZE], weights: &[i16; HIDDEN_SIZE]) {
    use std::arch::x86_64::*;
    unsafe {
        let a_ptr = acc.as_mut_ptr() as *mut __m256i;
        let w_ptr = weights.as_ptr() as *const __m256i;
        for i in 0..(HIDDEN_SIZE / 16) {
            let va = _mm256_load_si256(a_ptr.add(i));
            let vw = _mm256_load_si256(w_ptr.add(i));
            _mm256_store_si256(a_ptr.add(i), _mm256_add_epi16(va, vw));
        }
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn vec_delta_avx2_from(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    add1: &[i16; HIDDEN_SIZE],
    add2: &[i16; HIDDEN_SIZE],
    sub1: &[i16; HIDDEN_SIZE],
    sub2: &[i16; HIDDEN_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let d_ptr = dst.as_mut_ptr() as *mut __m256i;
        let s_ptr = src.as_ptr() as *const __m256i;
        let a1_ptr = add1.as_ptr() as *const __m256i;
        let a2_ptr = add2.as_ptr() as *const __m256i;
        let s1_ptr = sub1.as_ptr() as *const __m256i;
        let s2_ptr = sub2.as_ptr() as *const __m256i;
        for i in 0..(HIDDEN_SIZE / 16) {
            let v = _mm256_load_si256(s_ptr.add(i));
            let v = _mm256_add_epi16(v, _mm256_load_si256(a1_ptr.add(i)));
            let v = _mm256_add_epi16(v, _mm256_load_si256(a2_ptr.add(i)));
            let v = _mm256_sub_epi16(v, _mm256_load_si256(s1_ptr.add(i)));
            let v = _mm256_sub_epi16(v, _mm256_load_si256(s2_ptr.add(i)));
            _mm256_store_si256(d_ptr.add(i), v);
        }
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn vec_delta_avx2_11_from(dst: &mut [i16; HIDDEN_SIZE], src: &[i16; HIDDEN_SIZE], add: &[i16; HIDDEN_SIZE], sub: &[i16; HIDDEN_SIZE]) {
    use std::arch::x86_64::*;
    unsafe {
        let d_ptr = dst.as_mut_ptr() as *mut __m256i;
        let s_ptr = src.as_ptr() as *const __m256i;
        let a_ptr = add.as_ptr() as *const __m256i;
        let sub_ptr = sub.as_ptr() as *const __m256i;
        for i in 0..(HIDDEN_SIZE / 16) {
            let v = _mm256_load_si256(s_ptr.add(i));
            let v = _mm256_add_epi16(v, _mm256_load_si256(a_ptr.add(i)));
            let v = _mm256_sub_epi16(v, _mm256_load_si256(sub_ptr.add(i)));
            _mm256_store_si256(d_ptr.add(i), v);
        }
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn vec_delta_avx2_12_from(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    add: &[i16; HIDDEN_SIZE],
    sub1: &[i16; HIDDEN_SIZE],
    sub2: &[i16; HIDDEN_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let d_ptr = dst.as_mut_ptr() as *mut __m256i;
        let s_ptr = src.as_ptr() as *const __m256i;
        let a_ptr = add.as_ptr() as *const __m256i;
        let s1_ptr = sub1.as_ptr() as *const __m256i;
        let s2_ptr = sub2.as_ptr() as *const __m256i;
        for i in 0..(HIDDEN_SIZE / 16) {
            let v = _mm256_load_si256(s_ptr.add(i));
            let v = _mm256_add_epi16(v, _mm256_load_si256(a_ptr.add(i)));
            let v = _mm256_sub_epi16(v, _mm256_load_si256(s1_ptr.add(i)));
            let v = _mm256_sub_epi16(v, _mm256_load_si256(s2_ptr.add(i)));
            _mm256_store_si256(d_ptr.add(i), v);
        }
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_psq_chunk_12(
    vals: &mut [i16; HIDDEN_SIZE],
    dst: Option<&mut [i16; HIDDEN_SIZE]>,
    net: &'static Network,
    adds: &[u16],
    subs: &[u16],
    base: usize,
) {
    use std::arch::x86_64::*;
    unsafe {
        let s = vals.as_ptr().add(base) as *const __m256i;
        let mut a0 = _mm256_load_si256(s);
        let mut a1 = _mm256_load_si256(s.add(1));
        let mut a2 = _mm256_load_si256(s.add(2));
        let mut a3 = _mm256_load_si256(s.add(3));
        let mut a4 = _mm256_load_si256(s.add(4));
        let mut a5 = _mm256_load_si256(s.add(5));
        let mut a6 = _mm256_load_si256(s.add(6));
        let mut a7 = _mm256_load_si256(s.add(7));
        let mut a8 = _mm256_load_si256(s.add(8));
        let mut a9 = _mm256_load_si256(s.add(9));
        let mut a10 = _mm256_load_si256(s.add(10));
        let mut a11 = _mm256_load_si256(s.add(11));

        const PREFETCH_AHEAD: usize = 3;
        let rows = net.feature_weights.as_ptr() as *const i16;
        for (n, &idx) in subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < subs.len() {
                prefetch_lines(rows.add(subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base) as *const i8, 6);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + base) as *const __m256i;
            a0 = _mm256_sub_epi16(a0, _mm256_load_si256(r));
            a1 = _mm256_sub_epi16(a1, _mm256_load_si256(r.add(1)));
            a2 = _mm256_sub_epi16(a2, _mm256_load_si256(r.add(2)));
            a3 = _mm256_sub_epi16(a3, _mm256_load_si256(r.add(3)));
            a4 = _mm256_sub_epi16(a4, _mm256_load_si256(r.add(4)));
            a5 = _mm256_sub_epi16(a5, _mm256_load_si256(r.add(5)));
            a6 = _mm256_sub_epi16(a6, _mm256_load_si256(r.add(6)));
            a7 = _mm256_sub_epi16(a7, _mm256_load_si256(r.add(7)));
            a8 = _mm256_sub_epi16(a8, _mm256_load_si256(r.add(8)));
            a9 = _mm256_sub_epi16(a9, _mm256_load_si256(r.add(9)));
            a10 = _mm256_sub_epi16(a10, _mm256_load_si256(r.add(10)));
            a11 = _mm256_sub_epi16(a11, _mm256_load_si256(r.add(11)));
        }
        for (n, &idx) in adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < adds.len() {
                prefetch_lines(rows.add(adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base) as *const i8, 6);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + base) as *const __m256i;
            a0 = _mm256_add_epi16(a0, _mm256_load_si256(r));
            a1 = _mm256_add_epi16(a1, _mm256_load_si256(r.add(1)));
            a2 = _mm256_add_epi16(a2, _mm256_load_si256(r.add(2)));
            a3 = _mm256_add_epi16(a3, _mm256_load_si256(r.add(3)));
            a4 = _mm256_add_epi16(a4, _mm256_load_si256(r.add(4)));
            a5 = _mm256_add_epi16(a5, _mm256_load_si256(r.add(5)));
            a6 = _mm256_add_epi16(a6, _mm256_load_si256(r.add(6)));
            a7 = _mm256_add_epi16(a7, _mm256_load_si256(r.add(7)));
            a8 = _mm256_add_epi16(a8, _mm256_load_si256(r.add(8)));
            a9 = _mm256_add_epi16(a9, _mm256_load_si256(r.add(9)));
            a10 = _mm256_add_epi16(a10, _mm256_load_si256(r.add(10)));
            a11 = _mm256_add_epi16(a11, _mm256_load_si256(r.add(11)));
        }

        let v = vals.as_mut_ptr().add(base) as *mut __m256i;
        _mm256_store_si256(v, a0);
        _mm256_store_si256(v.add(1), a1);
        _mm256_store_si256(v.add(2), a2);
        _mm256_store_si256(v.add(3), a3);
        _mm256_store_si256(v.add(4), a4);
        _mm256_store_si256(v.add(5), a5);
        _mm256_store_si256(v.add(6), a6);
        _mm256_store_si256(v.add(7), a7);
        _mm256_store_si256(v.add(8), a8);
        _mm256_store_si256(v.add(9), a9);
        _mm256_store_si256(v.add(10), a10);
        _mm256_store_si256(v.add(11), a11);
        if let Some(dst_arr) = dst {
            let d = dst_arr.as_mut_ptr().add(base) as *mut __m256i;
            _mm256_store_si256(d, a0);
            _mm256_store_si256(d.add(1), a1);
            _mm256_store_si256(d.add(2), a2);
            _mm256_store_si256(d.add(3), a3);
            _mm256_store_si256(d.add(4), a4);
            _mm256_store_si256(d.add(5), a5);
            _mm256_store_si256(d.add(6), a6);
            _mm256_store_si256(d.add(7), a7);
            _mm256_store_si256(d.add(8), a8);
            _mm256_store_si256(d.add(9), a9);
            _mm256_store_si256(d.add(10), a10);
            _mm256_store_si256(d.add(11), a11);
        }
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_psq_chunk_8(
    vals: &mut [i16; HIDDEN_SIZE],
    dst: Option<&mut [i16; HIDDEN_SIZE]>,
    net: &'static Network,
    adds: &[u16],
    subs: &[u16],
    base: usize,
) {
    use std::arch::x86_64::*;
    unsafe {
        let s = vals.as_ptr().add(base) as *const __m256i;
        let mut a0 = _mm256_load_si256(s);
        let mut a1 = _mm256_load_si256(s.add(1));
        let mut a2 = _mm256_load_si256(s.add(2));
        let mut a3 = _mm256_load_si256(s.add(3));
        let mut a4 = _mm256_load_si256(s.add(4));
        let mut a5 = _mm256_load_si256(s.add(5));
        let mut a6 = _mm256_load_si256(s.add(6));
        let mut a7 = _mm256_load_si256(s.add(7));

        const PREFETCH_AHEAD: usize = 3;
        let rows = net.feature_weights.as_ptr() as *const i16;
        for (n, &idx) in subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < subs.len() {
                prefetch_lines(rows.add(subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base) as *const i8, 4);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + base) as *const __m256i;
            a0 = _mm256_sub_epi16(a0, _mm256_load_si256(r));
            a1 = _mm256_sub_epi16(a1, _mm256_load_si256(r.add(1)));
            a2 = _mm256_sub_epi16(a2, _mm256_load_si256(r.add(2)));
            a3 = _mm256_sub_epi16(a3, _mm256_load_si256(r.add(3)));
            a4 = _mm256_sub_epi16(a4, _mm256_load_si256(r.add(4)));
            a5 = _mm256_sub_epi16(a5, _mm256_load_si256(r.add(5)));
            a6 = _mm256_sub_epi16(a6, _mm256_load_si256(r.add(6)));
            a7 = _mm256_sub_epi16(a7, _mm256_load_si256(r.add(7)));
        }
        for (n, &idx) in adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < adds.len() {
                prefetch_lines(rows.add(adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base) as *const i8, 4);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + base) as *const __m256i;
            a0 = _mm256_add_epi16(a0, _mm256_load_si256(r));
            a1 = _mm256_add_epi16(a1, _mm256_load_si256(r.add(1)));
            a2 = _mm256_add_epi16(a2, _mm256_load_si256(r.add(2)));
            a3 = _mm256_add_epi16(a3, _mm256_load_si256(r.add(3)));
            a4 = _mm256_add_epi16(a4, _mm256_load_si256(r.add(4)));
            a5 = _mm256_add_epi16(a5, _mm256_load_si256(r.add(5)));
            a6 = _mm256_add_epi16(a6, _mm256_load_si256(r.add(6)));
            a7 = _mm256_add_epi16(a7, _mm256_load_si256(r.add(7)));
        }

        let v = vals.as_mut_ptr().add(base) as *mut __m256i;
        _mm256_store_si256(v, a0);
        _mm256_store_si256(v.add(1), a1);
        _mm256_store_si256(v.add(2), a2);
        _mm256_store_si256(v.add(3), a3);
        _mm256_store_si256(v.add(4), a4);
        _mm256_store_si256(v.add(5), a5);
        _mm256_store_si256(v.add(6), a6);
        _mm256_store_si256(v.add(7), a7);
        if let Some(dst_arr) = dst {
            let d = dst_arr.as_mut_ptr().add(base) as *mut __m256i;
            _mm256_store_si256(d, a0);
            _mm256_store_si256(d.add(1), a1);
            _mm256_store_si256(d.add(2), a2);
            _mm256_store_si256(d.add(3), a3);
            _mm256_store_si256(d.add(4), a4);
            _mm256_store_si256(d.add(5), a5);
            _mm256_store_si256(d.add(6), a6);
            _mm256_store_si256(d.add(7), a7);
        }
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn apply_psq_lists_avx2(
    vals: &mut [i16; HIDDEN_SIZE],
    mut dst: Option<&mut [i16; HIDDEN_SIZE]>,
    net: &'static Network,
    adds: &[u16],
    subs: &[u16],
) {
    unsafe {
        apply_psq_chunk_12(vals, dst.as_deref_mut(), net, adds, subs, 0);
        apply_psq_chunk_12(vals, dst.as_deref_mut(), net, adds, subs, 192);
        apply_psq_chunk_8(vals, dst, net, adds, subs, 384);
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_combined_chunk_12(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    net: &'static Network,
    psq_adds: &[u16],
    psq_subs: &[u16],
    weights: &ThreatWeights,
    threat_subs: &[u16],
    threat_adds: &[u16],
    base: usize,
) {
    use std::arch::x86_64::*;
    unsafe {
        let s = src.as_ptr().add(base) as *const __m256i;
        let mut a0 = _mm256_load_si256(s);
        let mut a1 = _mm256_load_si256(s.add(1));
        let mut a2 = _mm256_load_si256(s.add(2));
        let mut a3 = _mm256_load_si256(s.add(3));
        let mut a4 = _mm256_load_si256(s.add(4));
        let mut a5 = _mm256_load_si256(s.add(5));
        let mut a6 = _mm256_load_si256(s.add(6));
        let mut a7 = _mm256_load_si256(s.add(7));
        let mut a8 = _mm256_load_si256(s.add(8));
        let mut a9 = _mm256_load_si256(s.add(9));
        let mut a10 = _mm256_load_si256(s.add(10));
        let mut a11 = _mm256_load_si256(s.add(11));

        let psq_rows = net.feature_weights.as_ptr() as *const i16;
        for &idx in psq_subs {
            let r = psq_rows.add(idx as usize * HIDDEN_SIZE + base) as *const __m256i;
            a0 = _mm256_sub_epi16(a0, _mm256_load_si256(r));
            a1 = _mm256_sub_epi16(a1, _mm256_load_si256(r.add(1)));
            a2 = _mm256_sub_epi16(a2, _mm256_load_si256(r.add(2)));
            a3 = _mm256_sub_epi16(a3, _mm256_load_si256(r.add(3)));
            a4 = _mm256_sub_epi16(a4, _mm256_load_si256(r.add(4)));
            a5 = _mm256_sub_epi16(a5, _mm256_load_si256(r.add(5)));
            a6 = _mm256_sub_epi16(a6, _mm256_load_si256(r.add(6)));
            a7 = _mm256_sub_epi16(a7, _mm256_load_si256(r.add(7)));
            a8 = _mm256_sub_epi16(a8, _mm256_load_si256(r.add(8)));
            a9 = _mm256_sub_epi16(a9, _mm256_load_si256(r.add(9)));
            a10 = _mm256_sub_epi16(a10, _mm256_load_si256(r.add(10)));
            a11 = _mm256_sub_epi16(a11, _mm256_load_si256(r.add(11)));
        }
        for &idx in psq_adds {
            let r = psq_rows.add(idx as usize * HIDDEN_SIZE + base) as *const __m256i;
            a0 = _mm256_add_epi16(a0, _mm256_load_si256(r));
            a1 = _mm256_add_epi16(a1, _mm256_load_si256(r.add(1)));
            a2 = _mm256_add_epi16(a2, _mm256_load_si256(r.add(2)));
            a3 = _mm256_add_epi16(a3, _mm256_load_si256(r.add(3)));
            a4 = _mm256_add_epi16(a4, _mm256_load_si256(r.add(4)));
            a5 = _mm256_add_epi16(a5, _mm256_load_si256(r.add(5)));
            a6 = _mm256_add_epi16(a6, _mm256_load_si256(r.add(6)));
            a7 = _mm256_add_epi16(a7, _mm256_load_si256(r.add(7)));
            a8 = _mm256_add_epi16(a8, _mm256_load_si256(r.add(8)));
            a9 = _mm256_add_epi16(a9, _mm256_load_si256(r.add(9)));
            a10 = _mm256_add_epi16(a10, _mm256_load_si256(r.add(10)));
            a11 = _mm256_add_epi16(a11, _mm256_load_si256(r.add(11)));
        }

        const PREFETCH_AHEAD: usize = 3;
        let rows = weights.rows.as_ptr();
        for &idx in threat_subs.iter().take(PREFETCH_AHEAD) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE + base), 3);
        }
        for (n, &idx) in threat_subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < threat_subs.len() {
                prefetch_lines(rows.add(threat_subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base), 3);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + base);
            a0 = _mm256_sub_epi16(a0, _mm256_cvtepi8_epi16(_mm_load_si128(r as *const __m128i)));
            a1 = _mm256_sub_epi16(a1, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(16) as *const __m128i)));
            a2 = _mm256_sub_epi16(a2, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(32) as *const __m128i)));
            a3 = _mm256_sub_epi16(a3, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(48) as *const __m128i)));
            a4 = _mm256_sub_epi16(a4, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(64) as *const __m128i)));
            a5 = _mm256_sub_epi16(a5, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(80) as *const __m128i)));
            a6 = _mm256_sub_epi16(a6, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(96) as *const __m128i)));
            a7 = _mm256_sub_epi16(a7, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(112) as *const __m128i)));
            a8 = _mm256_sub_epi16(a8, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(128) as *const __m128i)));
            a9 = _mm256_sub_epi16(a9, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(144) as *const __m128i)));
            a10 = _mm256_sub_epi16(a10, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(160) as *const __m128i)));
            a11 = _mm256_sub_epi16(a11, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(176) as *const __m128i)));
        }
        for &idx in threat_adds.iter().take(PREFETCH_AHEAD) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE + base), 3);
        }
        for (n, &idx) in threat_adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < threat_adds.len() {
                prefetch_lines(rows.add(threat_adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base), 3);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + base);
            a0 = _mm256_add_epi16(a0, _mm256_cvtepi8_epi16(_mm_load_si128(r as *const __m128i)));
            a1 = _mm256_add_epi16(a1, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(16) as *const __m128i)));
            a2 = _mm256_add_epi16(a2, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(32) as *const __m128i)));
            a3 = _mm256_add_epi16(a3, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(48) as *const __m128i)));
            a4 = _mm256_add_epi16(a4, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(64) as *const __m128i)));
            a5 = _mm256_add_epi16(a5, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(80) as *const __m128i)));
            a6 = _mm256_add_epi16(a6, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(96) as *const __m128i)));
            a7 = _mm256_add_epi16(a7, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(112) as *const __m128i)));
            a8 = _mm256_add_epi16(a8, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(128) as *const __m128i)));
            a9 = _mm256_add_epi16(a9, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(144) as *const __m128i)));
            a10 = _mm256_add_epi16(a10, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(160) as *const __m128i)));
            a11 = _mm256_add_epi16(a11, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(176) as *const __m128i)));
        }

        let d = dst.as_mut_ptr().add(base) as *mut __m256i;
        _mm256_store_si256(d, a0);
        _mm256_store_si256(d.add(1), a1);
        _mm256_store_si256(d.add(2), a2);
        _mm256_store_si256(d.add(3), a3);
        _mm256_store_si256(d.add(4), a4);
        _mm256_store_si256(d.add(5), a5);
        _mm256_store_si256(d.add(6), a6);
        _mm256_store_si256(d.add(7), a7);
        _mm256_store_si256(d.add(8), a8);
        _mm256_store_si256(d.add(9), a9);
        _mm256_store_si256(d.add(10), a10);
        _mm256_store_si256(d.add(11), a11);
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_combined_chunk_8(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    net: &'static Network,
    psq_adds: &[u16],
    psq_subs: &[u16],
    weights: &ThreatWeights,
    threat_subs: &[u16],
    threat_adds: &[u16],
    base: usize,
) {
    use std::arch::x86_64::*;
    unsafe {
        let s = src.as_ptr().add(base) as *const __m256i;
        let mut a0 = _mm256_load_si256(s);
        let mut a1 = _mm256_load_si256(s.add(1));
        let mut a2 = _mm256_load_si256(s.add(2));
        let mut a3 = _mm256_load_si256(s.add(3));
        let mut a4 = _mm256_load_si256(s.add(4));
        let mut a5 = _mm256_load_si256(s.add(5));
        let mut a6 = _mm256_load_si256(s.add(6));
        let mut a7 = _mm256_load_si256(s.add(7));

        let psq_rows = net.feature_weights.as_ptr() as *const i16;
        for &idx in psq_subs {
            let r = psq_rows.add(idx as usize * HIDDEN_SIZE + base) as *const __m256i;
            a0 = _mm256_sub_epi16(a0, _mm256_load_si256(r));
            a1 = _mm256_sub_epi16(a1, _mm256_load_si256(r.add(1)));
            a2 = _mm256_sub_epi16(a2, _mm256_load_si256(r.add(2)));
            a3 = _mm256_sub_epi16(a3, _mm256_load_si256(r.add(3)));
            a4 = _mm256_sub_epi16(a4, _mm256_load_si256(r.add(4)));
            a5 = _mm256_sub_epi16(a5, _mm256_load_si256(r.add(5)));
            a6 = _mm256_sub_epi16(a6, _mm256_load_si256(r.add(6)));
            a7 = _mm256_sub_epi16(a7, _mm256_load_si256(r.add(7)));
        }
        for &idx in psq_adds {
            let r = psq_rows.add(idx as usize * HIDDEN_SIZE + base) as *const __m256i;
            a0 = _mm256_add_epi16(a0, _mm256_load_si256(r));
            a1 = _mm256_add_epi16(a1, _mm256_load_si256(r.add(1)));
            a2 = _mm256_add_epi16(a2, _mm256_load_si256(r.add(2)));
            a3 = _mm256_add_epi16(a3, _mm256_load_si256(r.add(3)));
            a4 = _mm256_add_epi16(a4, _mm256_load_si256(r.add(4)));
            a5 = _mm256_add_epi16(a5, _mm256_load_si256(r.add(5)));
            a6 = _mm256_add_epi16(a6, _mm256_load_si256(r.add(6)));
            a7 = _mm256_add_epi16(a7, _mm256_load_si256(r.add(7)));
        }

        const PREFETCH_AHEAD: usize = 3;
        let rows = weights.rows.as_ptr();
        for &idx in threat_subs.iter().take(PREFETCH_AHEAD) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE + base), 2);
        }
        for (n, &idx) in threat_subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < threat_subs.len() {
                prefetch_lines(rows.add(threat_subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base), 2);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + base);
            a0 = _mm256_sub_epi16(a0, _mm256_cvtepi8_epi16(_mm_load_si128(r as *const __m128i)));
            a1 = _mm256_sub_epi16(a1, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(16) as *const __m128i)));
            a2 = _mm256_sub_epi16(a2, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(32) as *const __m128i)));
            a3 = _mm256_sub_epi16(a3, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(48) as *const __m128i)));
            a4 = _mm256_sub_epi16(a4, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(64) as *const __m128i)));
            a5 = _mm256_sub_epi16(a5, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(80) as *const __m128i)));
            a6 = _mm256_sub_epi16(a6, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(96) as *const __m128i)));
            a7 = _mm256_sub_epi16(a7, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(112) as *const __m128i)));
        }
        for &idx in threat_adds.iter().take(PREFETCH_AHEAD) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE + base), 2);
        }
        for (n, &idx) in threat_adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < threat_adds.len() {
                prefetch_lines(rows.add(threat_adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base), 2);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + base);
            a0 = _mm256_add_epi16(a0, _mm256_cvtepi8_epi16(_mm_load_si128(r as *const __m128i)));
            a1 = _mm256_add_epi16(a1, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(16) as *const __m128i)));
            a2 = _mm256_add_epi16(a2, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(32) as *const __m128i)));
            a3 = _mm256_add_epi16(a3, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(48) as *const __m128i)));
            a4 = _mm256_add_epi16(a4, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(64) as *const __m128i)));
            a5 = _mm256_add_epi16(a5, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(80) as *const __m128i)));
            a6 = _mm256_add_epi16(a6, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(96) as *const __m128i)));
            a7 = _mm256_add_epi16(a7, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(112) as *const __m128i)));
        }

        let d = dst.as_mut_ptr().add(base) as *mut __m256i;
        _mm256_store_si256(d, a0);
        _mm256_store_si256(d.add(1), a1);
        _mm256_store_si256(d.add(2), a2);
        _mm256_store_si256(d.add(3), a3);
        _mm256_store_si256(d.add(4), a4);
        _mm256_store_si256(d.add(5), a5);
        _mm256_store_si256(d.add(6), a6);
        _mm256_store_si256(d.add(7), a7);
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn apply_combined_delta_avx2(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    net: &'static Network,
    psq_adds: &[u16],
    psq_subs: &[u16],
    weights: &ThreatWeights,
    threat_subs: &[u16],
    threat_adds: &[u16],
) {
    unsafe {
        apply_combined_chunk_12(dst, src, net, psq_adds, psq_subs, weights, threat_subs, threat_adds, 0);
        apply_combined_chunk_12(dst, src, net, psq_adds, psq_subs, weights, threat_subs, threat_adds, 192);
        apply_combined_chunk_8(dst, src, net, psq_adds, psq_subs, weights, threat_subs, threat_adds, 384);
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn refresh_threat_combined_avx2(
    dst: &mut [i16; HIDDEN_SIZE],
    psq_base: &[i16; HIDDEN_SIZE],
    weights: &ThreatWeights,
    list: &[u16],
) {
    use std::arch::x86_64::*;
    unsafe {
        let rows = weights.rows.as_ptr();
        let len = list.len();
        let main_end = len.saturating_sub(3);

        for &idx in list.iter().take(3) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE), 3);
        }

        let s = psq_base.as_ptr() as *const __m256i;
        let mut a0 = _mm256_load_si256(s);
        let mut a1 = _mm256_load_si256(s.add(1));
        let mut a2 = _mm256_load_si256(s.add(2));
        let mut a3 = _mm256_load_si256(s.add(3));
        let mut a4 = _mm256_load_si256(s.add(4));
        let mut a5 = _mm256_load_si256(s.add(5));
        let mut a6 = _mm256_load_si256(s.add(6));
        let mut a7 = _mm256_load_si256(s.add(7));
        let mut a8 = _mm256_load_si256(s.add(8));
        let mut a9 = _mm256_load_si256(s.add(9));
        let mut a10 = _mm256_load_si256(s.add(10));
        let mut a11 = _mm256_load_si256(s.add(11));

        for (n, &idx) in list.iter().enumerate() {
            if n < main_end {
                prefetch_lines(rows.add(list[n + 3] as usize * HIDDEN_SIZE), 3);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE);
            a0 = _mm256_add_epi16(a0, _mm256_cvtepi8_epi16(_mm_load_si128(r as *const __m128i)));
            a1 = _mm256_add_epi16(a1, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(16) as *const __m128i)));
            a2 = _mm256_add_epi16(a2, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(32) as *const __m128i)));
            a3 = _mm256_add_epi16(a3, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(48) as *const __m128i)));
            a4 = _mm256_add_epi16(a4, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(64) as *const __m128i)));
            a5 = _mm256_add_epi16(a5, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(80) as *const __m128i)));
            a6 = _mm256_add_epi16(a6, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(96) as *const __m128i)));
            a7 = _mm256_add_epi16(a7, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(112) as *const __m128i)));
            a8 = _mm256_add_epi16(a8, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(128) as *const __m128i)));
            a9 = _mm256_add_epi16(a9, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(144) as *const __m128i)));
            a10 = _mm256_add_epi16(a10, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(160) as *const __m128i)));
            a11 = _mm256_add_epi16(a11, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(176) as *const __m128i)));
        }

        let d = dst.as_mut_ptr() as *mut __m256i;
        _mm256_store_si256(d, a0);
        _mm256_store_si256(d.add(1), a1);
        _mm256_store_si256(d.add(2), a2);
        _mm256_store_si256(d.add(3), a3);
        _mm256_store_si256(d.add(4), a4);
        _mm256_store_si256(d.add(5), a5);
        _mm256_store_si256(d.add(6), a6);
        _mm256_store_si256(d.add(7), a7);
        _mm256_store_si256(d.add(8), a8);
        _mm256_store_si256(d.add(9), a9);
        _mm256_store_si256(d.add(10), a10);
        _mm256_store_si256(d.add(11), a11);

        let s = psq_base.as_ptr().add(192) as *const __m256i;
        a0 = _mm256_load_si256(s);
        a1 = _mm256_load_si256(s.add(1));
        a2 = _mm256_load_si256(s.add(2));
        a3 = _mm256_load_si256(s.add(3));
        a4 = _mm256_load_si256(s.add(4));
        a5 = _mm256_load_si256(s.add(5));
        a6 = _mm256_load_si256(s.add(6));
        a7 = _mm256_load_si256(s.add(7));
        a8 = _mm256_load_si256(s.add(8));
        a9 = _mm256_load_si256(s.add(9));
        a10 = _mm256_load_si256(s.add(10));
        a11 = _mm256_load_si256(s.add(11));

        for (n, &idx) in list.iter().enumerate() {
            if n < main_end {
                prefetch_lines(rows.add(list[n + 3] as usize * HIDDEN_SIZE + 192), 3);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + 192);
            a0 = _mm256_add_epi16(a0, _mm256_cvtepi8_epi16(_mm_load_si128(r as *const __m128i)));
            a1 = _mm256_add_epi16(a1, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(16) as *const __m128i)));
            a2 = _mm256_add_epi16(a2, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(32) as *const __m128i)));
            a3 = _mm256_add_epi16(a3, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(48) as *const __m128i)));
            a4 = _mm256_add_epi16(a4, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(64) as *const __m128i)));
            a5 = _mm256_add_epi16(a5, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(80) as *const __m128i)));
            a6 = _mm256_add_epi16(a6, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(96) as *const __m128i)));
            a7 = _mm256_add_epi16(a7, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(112) as *const __m128i)));
            a8 = _mm256_add_epi16(a8, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(128) as *const __m128i)));
            a9 = _mm256_add_epi16(a9, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(144) as *const __m128i)));
            a10 = _mm256_add_epi16(a10, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(160) as *const __m128i)));
            a11 = _mm256_add_epi16(a11, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(176) as *const __m128i)));
        }

        let d = dst.as_mut_ptr().add(192) as *mut __m256i;
        _mm256_store_si256(d, a0);
        _mm256_store_si256(d.add(1), a1);
        _mm256_store_si256(d.add(2), a2);
        _mm256_store_si256(d.add(3), a3);
        _mm256_store_si256(d.add(4), a4);
        _mm256_store_si256(d.add(5), a5);
        _mm256_store_si256(d.add(6), a6);
        _mm256_store_si256(d.add(7), a7);
        _mm256_store_si256(d.add(8), a8);
        _mm256_store_si256(d.add(9), a9);
        _mm256_store_si256(d.add(10), a10);
        _mm256_store_si256(d.add(11), a11);

        let s = psq_base.as_ptr().add(384) as *const __m256i;
        let mut a0 = _mm256_load_si256(s);
        let mut a1 = _mm256_load_si256(s.add(1));
        let mut a2 = _mm256_load_si256(s.add(2));
        let mut a3 = _mm256_load_si256(s.add(3));
        let mut a4 = _mm256_load_si256(s.add(4));
        let mut a5 = _mm256_load_si256(s.add(5));
        let mut a6 = _mm256_load_si256(s.add(6));
        let mut a7 = _mm256_load_si256(s.add(7));

        for (n, &idx) in list.iter().enumerate() {
            if n < main_end {
                prefetch_lines(rows.add(list[n + 3] as usize * HIDDEN_SIZE + 384), 2);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE + 384);
            a0 = _mm256_add_epi16(a0, _mm256_cvtepi8_epi16(_mm_load_si128(r as *const __m128i)));
            a1 = _mm256_add_epi16(a1, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(16) as *const __m128i)));
            a2 = _mm256_add_epi16(a2, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(32) as *const __m128i)));
            a3 = _mm256_add_epi16(a3, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(48) as *const __m128i)));
            a4 = _mm256_add_epi16(a4, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(64) as *const __m128i)));
            a5 = _mm256_add_epi16(a5, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(80) as *const __m128i)));
            a6 = _mm256_add_epi16(a6, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(96) as *const __m128i)));
            a7 = _mm256_add_epi16(a7, _mm256_cvtepi8_epi16(_mm_load_si128(r.add(112) as *const __m128i)));
        }

        let d = dst.as_mut_ptr().add(384) as *mut __m256i;
        _mm256_store_si256(d, a0);
        _mm256_store_si256(d.add(1), a1);
        _mm256_store_si256(d.add(2), a2);
        _mm256_store_si256(d.add(3), a3);
        _mm256_store_si256(d.add(4), a4);
        _mm256_store_si256(d.add(5), a5);
        _mm256_store_si256(d.add(6), a6);
        _mm256_store_si256(d.add(7), a7);
    }
}

#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(in crate::nnue) unsafe fn evaluate_avx2(acc: &Accumulator, us: usize, them: usize, bucket: usize, net: &'static Network) -> i32 {
    use std::arch::x86_64::*;

    unsafe {
        let zero = _mm256_setzero_si256();
        let qa = _mm256_set1_epi16(QA);
        let mut sum = _mm256_setzero_si256();

        let mut evaluate_side = |vals: &[i16; HIDDEN_SIZE], offset: usize| {
            let v_ptr = vals.as_ptr() as *const __m256i;
            let w_ptr = net.output_weights[bucket][offset..].as_ptr() as *const __m256i;

            for chunk in 0..(HIDDEN_SIZE / 16) {
                let v = _mm256_load_si256(v_ptr.add(chunk));
                let x = _mm256_min_epi16(_mm256_max_epi16(v, zero), qa);
                let w = _mm256_loadu_si256(w_ptr.add(chunk));
                let xw = _mm256_mullo_epi16(x, w);
                sum = _mm256_add_epi32(sum, _mm256_madd_epi16(x, xw));
            }
        };

        evaluate_side(&acc.vals[us], 0);
        evaluate_side(&acc.vals[them], HIDDEN_SIZE);

        let mut arr = [0i32; 8];
        _mm256_storeu_si256(arr.as_mut_ptr() as *mut _, sum);

        let mut output = 0i64;
        for &lane in arr.iter() {
            output += i64::from(lane);
        }

        output /= i64::from(QA);
        output += i64::from(net.output_bias[bucket]);
        output *= SCALE as i64;
        output /= i64::from(QA) * i64::from(QB);

        output as i32
    }
}