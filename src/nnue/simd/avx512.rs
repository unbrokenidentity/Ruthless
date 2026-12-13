use super::super::{Accumulator, HIDDEN_SIZE, Network, QA, QB, SCALE, ThreatWeights};

#[target_feature(enable = "avx512f,avx512bw")]
#[allow(dead_code)]
pub(super) unsafe fn vec_add_avx512(acc: &mut [i16; HIDDEN_SIZE], weights: &[i16; HIDDEN_SIZE]) {
    use std::arch::x86_64::*;
    unsafe {
        let a_ptr = acc.as_mut_ptr() as *mut __m512i;
        let w_ptr = weights.as_ptr() as *const __m512i;
        for i in 0..(HIDDEN_SIZE / 32) {
            let va = _mm512_loadu_si512(a_ptr.add(i));
            let vw = _mm512_loadu_si512(w_ptr.add(i));
            _mm512_storeu_si512(a_ptr.add(i), _mm512_add_epi16(va, vw));
        }
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn vec_delta_avx512_from(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    add1: &[i16; HIDDEN_SIZE],
    add2: &[i16; HIDDEN_SIZE],
    sub1: &[i16; HIDDEN_SIZE],
    sub2: &[i16; HIDDEN_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let d_ptr = dst.as_mut_ptr() as *mut __m512i;
        let s_ptr = src.as_ptr() as *const __m512i;
        let a1_ptr = add1.as_ptr() as *const __m512i;
        let a2_ptr = add2.as_ptr() as *const __m512i;
        let s1_ptr = sub1.as_ptr() as *const __m512i;
        let s2_ptr = sub2.as_ptr() as *const __m512i;
        for i in 0..(HIDDEN_SIZE / 32) {
            let v = _mm512_load_si512(s_ptr.add(i));
            let v = _mm512_add_epi16(v, _mm512_load_si512(a1_ptr.add(i)));
            let v = _mm512_add_epi16(v, _mm512_load_si512(a2_ptr.add(i)));
            let v = _mm512_sub_epi16(v, _mm512_load_si512(s1_ptr.add(i)));
            let v = _mm512_sub_epi16(v, _mm512_load_si512(s2_ptr.add(i)));
            _mm512_store_si512(d_ptr.add(i), v);
        }
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn vec_delta_avx512_11_from(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    add: &[i16; HIDDEN_SIZE],
    sub: &[i16; HIDDEN_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let d_ptr = dst.as_mut_ptr() as *mut __m512i;
        let s_ptr = src.as_ptr() as *const __m512i;
        let a_ptr = add.as_ptr() as *const __m512i;
        let sub_ptr = sub.as_ptr() as *const __m512i;
        for i in 0..(HIDDEN_SIZE / 32) {
            let v = _mm512_load_si512(s_ptr.add(i));
            let v = _mm512_add_epi16(v, _mm512_load_si512(a_ptr.add(i)));
            let v = _mm512_sub_epi16(v, _mm512_load_si512(sub_ptr.add(i)));
            _mm512_store_si512(d_ptr.add(i), v);
        }
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn vec_delta_avx512_12_from(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    add: &[i16; HIDDEN_SIZE],
    sub1: &[i16; HIDDEN_SIZE],
    sub2: &[i16; HIDDEN_SIZE],
) {
    use std::arch::x86_64::*;
    unsafe {
        let d_ptr = dst.as_mut_ptr() as *mut __m512i;
        let s_ptr = src.as_ptr() as *const __m512i;
        let a_ptr = add.as_ptr() as *const __m512i;
        let s1_ptr = sub1.as_ptr() as *const __m512i;
        let s2_ptr = sub2.as_ptr() as *const __m512i;
        for i in 0..(HIDDEN_SIZE / 32) {
            let v = _mm512_load_si512(s_ptr.add(i));
            let v = _mm512_add_epi16(v, _mm512_load_si512(a_ptr.add(i)));
            let v = _mm512_sub_epi16(v, _mm512_load_si512(s1_ptr.add(i)));
            let v = _mm512_sub_epi16(v, _mm512_load_si512(s2_ptr.add(i)));
            _mm512_store_si512(d_ptr.add(i), v);
        }
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn apply_psq_lists_avx512(
    vals: &mut [i16; HIDDEN_SIZE],
    dst: Option<&mut [i16; HIDDEN_SIZE]>,
    net: &'static Network,
    adds: &[u16],
    subs: &[u16],
) {
    use std::arch::x86_64::*;
    unsafe {
        let s = vals.as_ptr() as *const __m512i;
        let mut a0 = _mm512_load_si512(s);
        let mut a1 = _mm512_load_si512(s.add(1));
        let mut a2 = _mm512_load_si512(s.add(2));
        let mut a3 = _mm512_load_si512(s.add(3));
        let mut a4 = _mm512_load_si512(s.add(4));
        let mut a5 = _mm512_load_si512(s.add(5));
        let mut a6 = _mm512_load_si512(s.add(6));
        let mut a7 = _mm512_load_si512(s.add(7));
        let mut a8 = _mm512_load_si512(s.add(8));
        let mut a9 = _mm512_load_si512(s.add(9));
        let mut a10 = _mm512_load_si512(s.add(10));
        let mut a11 = _mm512_load_si512(s.add(11));
        let mut a12 = _mm512_load_si512(s.add(12));
        let mut a13 = _mm512_load_si512(s.add(13));
        let mut a14 = _mm512_load_si512(s.add(14));
        let mut a15 = _mm512_load_si512(s.add(15));

        const PREFETCH_AHEAD: usize = 3;
        let rows = net.feature_weights.as_ptr() as *const i16;
        for (n, &idx) in subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < subs.len() {
                let p = rows.add(subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE) as *const i8;
                _mm_prefetch(p, _MM_HINT_T0);
                _mm_prefetch(p.add(512), _MM_HINT_T0);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE) as *const __m512i;
            a0 = _mm512_sub_epi16(a0, _mm512_load_si512(r));
            a1 = _mm512_sub_epi16(a1, _mm512_load_si512(r.add(1)));
            a2 = _mm512_sub_epi16(a2, _mm512_load_si512(r.add(2)));
            a3 = _mm512_sub_epi16(a3, _mm512_load_si512(r.add(3)));
            a4 = _mm512_sub_epi16(a4, _mm512_load_si512(r.add(4)));
            a5 = _mm512_sub_epi16(a5, _mm512_load_si512(r.add(5)));
            a6 = _mm512_sub_epi16(a6, _mm512_load_si512(r.add(6)));
            a7 = _mm512_sub_epi16(a7, _mm512_load_si512(r.add(7)));
            a8 = _mm512_sub_epi16(a8, _mm512_load_si512(r.add(8)));
            a9 = _mm512_sub_epi16(a9, _mm512_load_si512(r.add(9)));
            a10 = _mm512_sub_epi16(a10, _mm512_load_si512(r.add(10)));
            a11 = _mm512_sub_epi16(a11, _mm512_load_si512(r.add(11)));
            a12 = _mm512_sub_epi16(a12, _mm512_load_si512(r.add(12)));
            a13 = _mm512_sub_epi16(a13, _mm512_load_si512(r.add(13)));
            a14 = _mm512_sub_epi16(a14, _mm512_load_si512(r.add(14)));
            a15 = _mm512_sub_epi16(a15, _mm512_load_si512(r.add(15)));
        }
        for (n, &idx) in adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < adds.len() {
                let p = rows.add(adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE) as *const i8;
                _mm_prefetch(p, _MM_HINT_T0);
                _mm_prefetch(p.add(512), _MM_HINT_T0);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE) as *const __m512i;
            a0 = _mm512_add_epi16(a0, _mm512_load_si512(r));
            a1 = _mm512_add_epi16(a1, _mm512_load_si512(r.add(1)));
            a2 = _mm512_add_epi16(a2, _mm512_load_si512(r.add(2)));
            a3 = _mm512_add_epi16(a3, _mm512_load_si512(r.add(3)));
            a4 = _mm512_add_epi16(a4, _mm512_load_si512(r.add(4)));
            a5 = _mm512_add_epi16(a5, _mm512_load_si512(r.add(5)));
            a6 = _mm512_add_epi16(a6, _mm512_load_si512(r.add(6)));
            a7 = _mm512_add_epi16(a7, _mm512_load_si512(r.add(7)));
            a8 = _mm512_add_epi16(a8, _mm512_load_si512(r.add(8)));
            a9 = _mm512_add_epi16(a9, _mm512_load_si512(r.add(9)));
            a10 = _mm512_add_epi16(a10, _mm512_load_si512(r.add(10)));
            a11 = _mm512_add_epi16(a11, _mm512_load_si512(r.add(11)));
            a12 = _mm512_add_epi16(a12, _mm512_load_si512(r.add(12)));
            a13 = _mm512_add_epi16(a13, _mm512_load_si512(r.add(13)));
            a14 = _mm512_add_epi16(a14, _mm512_load_si512(r.add(14)));
            a15 = _mm512_add_epi16(a15, _mm512_load_si512(r.add(15)));
        }

        let v = vals.as_mut_ptr() as *mut __m512i;
        _mm512_store_si512(v, a0);
        _mm512_store_si512(v.add(1), a1);
        _mm512_store_si512(v.add(2), a2);
        _mm512_store_si512(v.add(3), a3);
        _mm512_store_si512(v.add(4), a4);
        _mm512_store_si512(v.add(5), a5);
        _mm512_store_si512(v.add(6), a6);
        _mm512_store_si512(v.add(7), a7);
        _mm512_store_si512(v.add(8), a8);
        _mm512_store_si512(v.add(9), a9);
        _mm512_store_si512(v.add(10), a10);
        _mm512_store_si512(v.add(11), a11);
        _mm512_store_si512(v.add(12), a12);
        _mm512_store_si512(v.add(13), a13);
        _mm512_store_si512(v.add(14), a14);
        _mm512_store_si512(v.add(15), a15);
        if let Some(dst_arr) = dst {
            let d = dst_arr.as_mut_ptr() as *mut __m512i;
            _mm512_store_si512(d, a0);
            _mm512_store_si512(d.add(1), a1);
            _mm512_store_si512(d.add(2), a2);
            _mm512_store_si512(d.add(3), a3);
            _mm512_store_si512(d.add(4), a4);
            _mm512_store_si512(d.add(5), a5);
            _mm512_store_si512(d.add(6), a6);
            _mm512_store_si512(d.add(7), a7);
            _mm512_store_si512(d.add(8), a8);
            _mm512_store_si512(d.add(9), a9);
            _mm512_store_si512(d.add(10), a10);
            _mm512_store_si512(d.add(11), a11);
            _mm512_store_si512(d.add(12), a12);
            _mm512_store_si512(d.add(13), a13);
            _mm512_store_si512(d.add(14), a14);
            _mm512_store_si512(d.add(15), a15);
        }
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn apply_combined_delta_avx512(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    net: &'static Network,
    psq_adds: &[u16],
    psq_subs: &[u16],
    weights: &ThreatWeights,
    threat_subs: &[u16],
    threat_adds: &[u16],
) {
    use std::arch::x86_64::*;
    unsafe {
        let s = src.as_ptr() as *const __m512i;
        let mut a0 = _mm512_load_si512(s);
        let mut a1 = _mm512_load_si512(s.add(1));
        let mut a2 = _mm512_load_si512(s.add(2));
        let mut a3 = _mm512_load_si512(s.add(3));
        let mut a4 = _mm512_load_si512(s.add(4));
        let mut a5 = _mm512_load_si512(s.add(5));
        let mut a6 = _mm512_load_si512(s.add(6));
        let mut a7 = _mm512_load_si512(s.add(7));
        let mut a8 = _mm512_load_si512(s.add(8));
        let mut a9 = _mm512_load_si512(s.add(9));
        let mut a10 = _mm512_load_si512(s.add(10));
        let mut a11 = _mm512_load_si512(s.add(11));
        let mut a12 = _mm512_load_si512(s.add(12));
        let mut a13 = _mm512_load_si512(s.add(13));
        let mut a14 = _mm512_load_si512(s.add(14));
        let mut a15 = _mm512_load_si512(s.add(15));

        let psq_rows = net.feature_weights.as_ptr() as *const i16;
        for &idx in psq_subs {
            let r = psq_rows.add(idx as usize * HIDDEN_SIZE) as *const __m512i;
            a0 = _mm512_sub_epi16(a0, _mm512_load_si512(r));
            a1 = _mm512_sub_epi16(a1, _mm512_load_si512(r.add(1)));
            a2 = _mm512_sub_epi16(a2, _mm512_load_si512(r.add(2)));
            a3 = _mm512_sub_epi16(a3, _mm512_load_si512(r.add(3)));
            a4 = _mm512_sub_epi16(a4, _mm512_load_si512(r.add(4)));
            a5 = _mm512_sub_epi16(a5, _mm512_load_si512(r.add(5)));
            a6 = _mm512_sub_epi16(a6, _mm512_load_si512(r.add(6)));
            a7 = _mm512_sub_epi16(a7, _mm512_load_si512(r.add(7)));
            a8 = _mm512_sub_epi16(a8, _mm512_load_si512(r.add(8)));
            a9 = _mm512_sub_epi16(a9, _mm512_load_si512(r.add(9)));
            a10 = _mm512_sub_epi16(a10, _mm512_load_si512(r.add(10)));
            a11 = _mm512_sub_epi16(a11, _mm512_load_si512(r.add(11)));
            a12 = _mm512_sub_epi16(a12, _mm512_load_si512(r.add(12)));
            a13 = _mm512_sub_epi16(a13, _mm512_load_si512(r.add(13)));
            a14 = _mm512_sub_epi16(a14, _mm512_load_si512(r.add(14)));
            a15 = _mm512_sub_epi16(a15, _mm512_load_si512(r.add(15)));
        }
        for &idx in psq_adds {
            let r = psq_rows.add(idx as usize * HIDDEN_SIZE) as *const __m512i;
            a0 = _mm512_add_epi16(a0, _mm512_load_si512(r));
            a1 = _mm512_add_epi16(a1, _mm512_load_si512(r.add(1)));
            a2 = _mm512_add_epi16(a2, _mm512_load_si512(r.add(2)));
            a3 = _mm512_add_epi16(a3, _mm512_load_si512(r.add(3)));
            a4 = _mm512_add_epi16(a4, _mm512_load_si512(r.add(4)));
            a5 = _mm512_add_epi16(a5, _mm512_load_si512(r.add(5)));
            a6 = _mm512_add_epi16(a6, _mm512_load_si512(r.add(6)));
            a7 = _mm512_add_epi16(a7, _mm512_load_si512(r.add(7)));
            a8 = _mm512_add_epi16(a8, _mm512_load_si512(r.add(8)));
            a9 = _mm512_add_epi16(a9, _mm512_load_si512(r.add(9)));
            a10 = _mm512_add_epi16(a10, _mm512_load_si512(r.add(10)));
            a11 = _mm512_add_epi16(a11, _mm512_load_si512(r.add(11)));
            a12 = _mm512_add_epi16(a12, _mm512_load_si512(r.add(12)));
            a13 = _mm512_add_epi16(a13, _mm512_load_si512(r.add(13)));
            a14 = _mm512_add_epi16(a14, _mm512_load_si512(r.add(14)));
            a15 = _mm512_add_epi16(a15, _mm512_load_si512(r.add(15)));
        }

        const PREFETCH_AHEAD: usize = 3;
        let rows = weights.rows.as_ptr();
        for (n, &idx) in threat_subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < threat_subs.len() {
                let p = rows.add(threat_subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE);
                _mm_prefetch(p, _MM_HINT_T0);
                _mm_prefetch(p.add(256), _MM_HINT_T0);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE) as *const __m256i;
            a0 = _mm512_sub_epi16(a0, _mm512_cvtepi8_epi16(_mm256_load_si256(r)));
            a1 = _mm512_sub_epi16(a1, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(1))));
            a2 = _mm512_sub_epi16(a2, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(2))));
            a3 = _mm512_sub_epi16(a3, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(3))));
            a4 = _mm512_sub_epi16(a4, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(4))));
            a5 = _mm512_sub_epi16(a5, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(5))));
            a6 = _mm512_sub_epi16(a6, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(6))));
            a7 = _mm512_sub_epi16(a7, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(7))));
            a8 = _mm512_sub_epi16(a8, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(8))));
            a9 = _mm512_sub_epi16(a9, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(9))));
            a10 = _mm512_sub_epi16(a10, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(10))));
            a11 = _mm512_sub_epi16(a11, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(11))));
            a12 = _mm512_sub_epi16(a12, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(12))));
            a13 = _mm512_sub_epi16(a13, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(13))));
            a14 = _mm512_sub_epi16(a14, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(14))));
            a15 = _mm512_sub_epi16(a15, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(15))));
        }
        for (n, &idx) in threat_adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < threat_adds.len() {
                let p = rows.add(threat_adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE);
                _mm_prefetch(p, _MM_HINT_T0);
                _mm_prefetch(p.add(256), _MM_HINT_T0);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE) as *const __m256i;
            a0 = _mm512_add_epi16(a0, _mm512_cvtepi8_epi16(_mm256_load_si256(r)));
            a1 = _mm512_add_epi16(a1, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(1))));
            a2 = _mm512_add_epi16(a2, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(2))));
            a3 = _mm512_add_epi16(a3, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(3))));
            a4 = _mm512_add_epi16(a4, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(4))));
            a5 = _mm512_add_epi16(a5, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(5))));
            a6 = _mm512_add_epi16(a6, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(6))));
            a7 = _mm512_add_epi16(a7, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(7))));
            a8 = _mm512_add_epi16(a8, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(8))));
            a9 = _mm512_add_epi16(a9, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(9))));
            a10 = _mm512_add_epi16(a10, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(10))));
            a11 = _mm512_add_epi16(a11, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(11))));
            a12 = _mm512_add_epi16(a12, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(12))));
            a13 = _mm512_add_epi16(a13, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(13))));
            a14 = _mm512_add_epi16(a14, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(14))));
            a15 = _mm512_add_epi16(a15, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(15))));
        }

        let d = dst.as_mut_ptr() as *mut __m512i;
        _mm512_store_si512(d, a0);
        _mm512_store_si512(d.add(1), a1);
        _mm512_store_si512(d.add(2), a2);
        _mm512_store_si512(d.add(3), a3);
        _mm512_store_si512(d.add(4), a4);
        _mm512_store_si512(d.add(5), a5);
        _mm512_store_si512(d.add(6), a6);
        _mm512_store_si512(d.add(7), a7);
        _mm512_store_si512(d.add(8), a8);
        _mm512_store_si512(d.add(9), a9);
        _mm512_store_si512(d.add(10), a10);
        _mm512_store_si512(d.add(11), a11);
        _mm512_store_si512(d.add(12), a12);
        _mm512_store_si512(d.add(13), a13);
        _mm512_store_si512(d.add(14), a14);
        _mm512_store_si512(d.add(15), a15);
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn refresh_threat_combined_avx512(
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
            let p = rows.add(idx as usize * HIDDEN_SIZE);
            _mm_prefetch(p, _MM_HINT_T0);
            _mm_prefetch(p.add(256), _MM_HINT_T0);
        }

        let s = psq_base.as_ptr() as *const __m512i;
        let mut a0 = _mm512_load_si512(s);
        let mut a1 = _mm512_load_si512(s.add(1));
        let mut a2 = _mm512_load_si512(s.add(2));
        let mut a3 = _mm512_load_si512(s.add(3));
        let mut a4 = _mm512_load_si512(s.add(4));
        let mut a5 = _mm512_load_si512(s.add(5));
        let mut a6 = _mm512_load_si512(s.add(6));
        let mut a7 = _mm512_load_si512(s.add(7));
        let mut a8 = _mm512_load_si512(s.add(8));
        let mut a9 = _mm512_load_si512(s.add(9));
        let mut a10 = _mm512_load_si512(s.add(10));
        let mut a11 = _mm512_load_si512(s.add(11));
        let mut a12 = _mm512_load_si512(s.add(12));
        let mut a13 = _mm512_load_si512(s.add(13));
        let mut a14 = _mm512_load_si512(s.add(14));
        let mut a15 = _mm512_load_si512(s.add(15));

        for (n, &idx) in list.iter().enumerate() {
            if n < main_end {
                let p = rows.add(list[n + 3] as usize * HIDDEN_SIZE);
                _mm_prefetch(p, _MM_HINT_T0);
                _mm_prefetch(p.add(256), _MM_HINT_T0);
            }
            let r = rows.add(idx as usize * HIDDEN_SIZE) as *const __m256i;
            a0 = _mm512_add_epi16(a0, _mm512_cvtepi8_epi16(_mm256_load_si256(r)));
            a1 = _mm512_add_epi16(a1, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(1))));
            a2 = _mm512_add_epi16(a2, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(2))));
            a3 = _mm512_add_epi16(a3, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(3))));
            a4 = _mm512_add_epi16(a4, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(4))));
            a5 = _mm512_add_epi16(a5, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(5))));
            a6 = _mm512_add_epi16(a6, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(6))));
            a7 = _mm512_add_epi16(a7, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(7))));
            a8 = _mm512_add_epi16(a8, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(8))));
            a9 = _mm512_add_epi16(a9, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(9))));
            a10 = _mm512_add_epi16(a10, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(10))));
            a11 = _mm512_add_epi16(a11, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(11))));
            a12 = _mm512_add_epi16(a12, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(12))));
            a13 = _mm512_add_epi16(a13, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(13))));
            a14 = _mm512_add_epi16(a14, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(14))));
            a15 = _mm512_add_epi16(a15, _mm512_cvtepi8_epi16(_mm256_load_si256(r.add(15))));
        }

        let d = dst.as_mut_ptr() as *mut __m512i;
        _mm512_store_si512(d, a0);
        _mm512_store_si512(d.add(1), a1);
        _mm512_store_si512(d.add(2), a2);
        _mm512_store_si512(d.add(3), a3);
        _mm512_store_si512(d.add(4), a4);
        _mm512_store_si512(d.add(5), a5);
        _mm512_store_si512(d.add(6), a6);
        _mm512_store_si512(d.add(7), a7);
        _mm512_store_si512(d.add(8), a8);
        _mm512_store_si512(d.add(9), a9);
        _mm512_store_si512(d.add(10), a10);
        _mm512_store_si512(d.add(11), a11);
        _mm512_store_si512(d.add(12), a12);
        _mm512_store_si512(d.add(13), a13);
        _mm512_store_si512(d.add(14), a14);
        _mm512_store_si512(d.add(15), a15);
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
pub(in crate::nnue) unsafe fn evaluate_avx512(acc: &Accumulator, us: usize, them: usize, bucket: usize, net: &'static Network) -> i32 {
    use std::arch::x86_64::*;

    unsafe {
        let zero = _mm512_setzero_si512();
        let qa = _mm512_set1_epi16(QA);
        let mut sum = _mm512_setzero_si512();

        let mut evaluate_side = |vals: &[i16; HIDDEN_SIZE], offset: usize| {
            let v_ptr = vals.as_ptr() as *const __m512i;
            let w_ptr = net.output_weights[bucket][offset..].as_ptr() as *const __m512i;

            for chunk in 0..(HIDDEN_SIZE / 32) {
                let v = _mm512_loadu_si512(v_ptr.add(chunk));
                let x = _mm512_min_epi16(_mm512_max_epi16(v, zero), qa);
                let w = _mm512_loadu_si512(w_ptr.add(chunk));
                let xw = _mm512_mullo_epi16(x, w);
                sum = _mm512_add_epi32(sum, _mm512_madd_epi16(x, xw));
            }
        };

        evaluate_side(&acc.vals[us], 0);
        evaluate_side(&acc.vals[them], HIDDEN_SIZE);

        let mut output = i64::from(_mm512_reduce_add_epi32(sum));
        output /= i64::from(QA);
        output += i64::from(net.output_bias[bucket]);
        output *= SCALE as i64;
        output /= i64::from(QA) * i64::from(QB);

        output as i32
    }
}