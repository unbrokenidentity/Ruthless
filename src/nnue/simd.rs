use super::{Accumulator, HIDDEN_SIZE, Network, QA, QB, SCALE, ThreatWeights};

#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub(super) fn has_avx2() -> bool {
    #[cfg(target_feature = "avx2")]
    {
        true
    }

    #[cfg(not(target_feature = "avx2"))]
    {
        use std::sync::atomic::{AtomicU8, Ordering};
        static AVX2: AtomicU8 = AtomicU8::new(0);

        match AVX2.load(Ordering::Relaxed) {
            1 => false,
            2 => true,
            _ => {
                let supported = std::arch::is_x86_feature_detected!("avx2");
                AVX2.store(if supported { 2 } else { 1 }, Ordering::Relaxed);
                supported
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
#[inline(always)]
pub(super) fn has_avx512_vnni() -> bool {
    #[cfg(target_feature = "avx512vnni")]
    {
        return true;
    }
    #[cfg(not(target_feature = "avx512vnni"))]
    {
        use std::sync::atomic::{AtomicU8, Ordering};
        static VNNI: AtomicU8 = AtomicU8::new(0);

        match VNNI.load(Ordering::Relaxed) {
            1 => false,
            2 => true,
            _ => {
                let supported = std::arch::is_x86_feature_detected!("avx512vnni");
                VNNI.store(if supported { 2 } else { 1 }, Ordering::Relaxed);
                supported
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
#[inline(always)]
pub(super) fn has_avx_vnni() -> bool {
    #[cfg(target_feature = "avxvnni")]
    {
        return true;
    }
    #[cfg(not(target_feature = "avxvnni"))]
    {
        use std::sync::atomic::{AtomicU8, Ordering};
        static VNNI: AtomicU8 = AtomicU8::new(0);

        match VNNI.load(Ordering::Relaxed) {
            1 => false,
            2 => true,
            _ => {
                let supported = std::arch::is_x86_feature_detected!("avxvnni");
                VNNI.store(if supported { 2 } else { 1 }, Ordering::Relaxed);
                supported
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
#[inline(always)]
unsafe fn prefetch_stride_128(ptr: *const i8, count: usize) {
    use std::arch::x86_64::*;
    unsafe {
        let mut i = 0;
        while i < count {
            _mm_prefetch(ptr.add(i * 128), _MM_HINT_T0);
            i += 1;
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
unsafe fn prefetch_lines(ptr: *const i8, lines: usize) {
    use std::arch::x86_64::*;
    unsafe {
        let mut i = 0;
        while i < lines {
            _mm_prefetch(ptr.add(i * 64), _MM_HINT_T0);
            i += 1;
        }
    }
}

#[inline(always)]
#[allow(dead_code)]
pub(super) fn add_feature_weights(vals: &mut [i16; HIDDEN_SIZE], weights: &[i16; HIDDEN_SIZE]) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { vec_add_avx512(vals, weights) };
        return;
    }

    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { vec_add_avx2(vals, weights) };
            return;
        }
        for (dst, &w) in vals.iter_mut().zip(weights.iter()) {
            *dst += w;
        }
        return;
    }

    #[cfg(target_arch = "aarch64")]
    {
        unsafe { vec_add_neon(vals, weights) };
        return;
    }

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        for (dst, &w) in vals.iter_mut().zip(weights.iter()) {
            *dst += w;
        }
    }
}

#[inline(always)]
pub(super) fn apply_delta_weights_from(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    add1: &[i16; HIDDEN_SIZE],
    add2: &[i16; HIDDEN_SIZE],
    sub1: &[i16; HIDDEN_SIZE],
    sub2: &[i16; HIDDEN_SIZE],
) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { vec_delta_avx512_from(dst, src, add1, add2, sub1, sub2) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { vec_delta_avx2_from(dst, src, add1, add2, sub1, sub2) };
            return;
        }
    }
    for i in 0..HIDDEN_SIZE {
        dst[i] = src[i].wrapping_add(add1[i]).wrapping_add(add2[i]).wrapping_sub(sub1[i]).wrapping_sub(sub2[i]);
    }
}

#[inline(always)]
pub(super) fn apply_delta_weights_11_from(dst: &mut [i16; HIDDEN_SIZE], src: &[i16; HIDDEN_SIZE], add: &[i16; HIDDEN_SIZE], sub: &[i16; HIDDEN_SIZE]) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { vec_delta_avx512_11_from(dst, src, add, sub) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { vec_delta_avx2_11_from(dst, src, add, sub) };
            return;
        }
    }
    for i in 0..HIDDEN_SIZE {
        dst[i] = src[i].wrapping_add(add[i]).wrapping_sub(sub[i]);
    }
}

#[inline(always)]
pub(super) fn apply_delta_weights_12_from(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    add: &[i16; HIDDEN_SIZE],
    sub1: &[i16; HIDDEN_SIZE],
    sub2: &[i16; HIDDEN_SIZE],
) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { vec_delta_avx512_12_from(dst, src, add, sub1, sub2) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { vec_delta_avx2_12_from(dst, src, add, sub1, sub2) };
            return;
        }
    }
    for i in 0..HIDDEN_SIZE {
        dst[i] = src[i].wrapping_add(add[i]).wrapping_sub(sub1[i]).wrapping_sub(sub2[i]);
    }
}

#[inline(always)]
pub(super) fn apply_psq_lists(vals: &mut [i16; HIDDEN_SIZE], dst: &mut [i16; HIDDEN_SIZE], net: &'static Network, adds: &[u16], subs: &[u16]) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { apply_psq_lists_avx512(vals, dst, net, adds, subs) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { apply_psq_lists_avx2(vals, dst, net, adds, subs) };
            return;
        }
    }
    for &idx in adds {
        let w = &net.feature_weights[idx as usize].vals;
        for i in 0..HIDDEN_SIZE {
            vals[i] = vals[i].wrapping_add(w[i]);
        }
    }
    for &idx in subs {
        let w = &net.feature_weights[idx as usize].vals;
        for i in 0..HIDDEN_SIZE {
            vals[i] = vals[i].wrapping_sub(w[i]);
        }
    }
    *dst = *vals;
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub unsafe fn prefetch_psq_list(net: &'static Network, list: &[u16]) {
    use std::arch::x86_64::*;
    unsafe {
        for &idx in list {
            let chunk = net.feature_weights.as_ptr().add(idx as usize) as *const i8;
            for line in (0..(HIDDEN_SIZE * 2)).step_by(128) {
                _mm_prefetch(chunk.add(line), _MM_HINT_T0);
            }
        }
    }
}

#[inline(always)]
pub fn prefetch_threat_delta(weights: &ThreatWeights, subs: &[u16], adds: &[u16]) {
    #[cfg(target_arch = "x86_64")]
    if has_avx2() {
        unsafe {
            let rows = weights.rows.as_ptr();
            let mut rem = 3usize;
            for &idx in subs {
                if rem == 0 {
                    return;
                }
                prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE), 3);
                rem -= 1;
            }
            for &idx in adds {
                if rem == 0 {
                    return;
                }
                prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE), 3);
                rem -= 1;
            }
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = (weights, subs, adds);
}

#[allow(dead_code)]
pub fn prefetch_threat_rows(weights: &ThreatWeights, list: &[u16]) {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::*;
        for &idx in list {
            let p = weights.rows.as_ptr().add(idx as usize * HIDDEN_SIZE);
            for line in (0..HIDDEN_SIZE).step_by(128) {
                _mm_prefetch(p.add(line) as *const i8, _MM_HINT_T0);
            }
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = (weights, list);
}

#[allow(dead_code)]
fn apply_threat_rows_scalar(acc: &mut [i16; HIDDEN_SIZE], weights: &ThreatWeights, list: &[u16], add: bool) {
    for &index in list {
        let base = index as usize * HIDDEN_SIZE;
        let row = &weights.rows[base..base + HIDDEN_SIZE];
        for i in 0..HIDDEN_SIZE {
            let w = i16::from(row[i]);
            acc[i] = if add { acc[i].wrapping_add(w) } else { acc[i].wrapping_sub(w) };
        }
    }
}

#[inline(always)]
pub(super) fn apply_threat_rows(acc: &mut [i16; HIDDEN_SIZE], weights: &ThreatWeights, list: &[u16], add: bool) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { apply_threat_rows_avx512(acc, weights, list, add) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { apply_threat_rows_avx2(acc, weights, list, add) };
            return;
        }
    }
    apply_threat_rows_scalar(acc, weights, list, add);
}

#[inline(always)]
pub(super) fn refresh_threat_side_simd(dst: &mut [i16; HIDDEN_SIZE], weights: &ThreatWeights, list: &[u16]) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { refresh_threat_side_avx512(dst, weights, list) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { refresh_threat_side_avx2(dst, weights, list) };
            return;
        }
    }
    dst.fill(0);
    apply_threat_rows_scalar(dst, weights, list, true);
}

#[inline(always)]
pub(super) fn apply_threat_delta_from_simd(dst: &mut [i16; HIDDEN_SIZE], src: &[i16; HIDDEN_SIZE], weights: &ThreatWeights, subs: &[u16], adds: &[u16]) -> bool {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { apply_threat_delta_from_avx512(dst, src, weights, subs, adds) };
        return true;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { apply_threat_delta_from_avx2(dst, src, weights, subs, adds) };
            return true;
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = (dst, src, weights, subs, adds);
    false
}

#[inline(always)]
pub(super) fn screlu(x: i16) -> i32 {
    let y = i32::from(x).max(0).min(i32::from(QA));
    y * y
}

#[allow(dead_code)]
pub(super) fn evaluate_scalar(acc: &Accumulator, us: usize, them: usize, bucket: usize, net: &'static Network) -> i32 {
    let mut output = 0i64;
    for i in 0..HIDDEN_SIZE {
        output += screlu(acc.vals[us][i]) as i64 * i64::from(net.output_weights[bucket][i]);
    }
    for i in 0..HIDDEN_SIZE {
        output += screlu(acc.vals[them][i]) as i64 * i64::from(net.output_weights[bucket][HIDDEN_SIZE + i]);
    }
    output /= i64::from(QA);
    output += i64::from(net.output_bias[bucket]);
    output *= SCALE as i64;
    output /= i64::from(QA) * i64::from(QB);
    output as i32
}

#[inline(always)]
pub(super) fn evaluate_acc(acc: &Accumulator, us: usize, them: usize, bucket: usize, net: &'static Network) -> i32 {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        return unsafe { evaluate_avx512(acc, us, them, bucket, net) };
    }

    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            return unsafe { evaluate_avx2(acc, us, them, bucket, net) };
        }
        return evaluate_scalar(acc, us, them, bucket, net);
    }

    #[cfg(target_arch = "aarch64")]
    {
        return unsafe { evaluate_neon(acc, us, them, bucket, net) };
    }

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        evaluate_scalar(acc, us, them, bucket, net)
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn vec_add_avx2(acc: &mut [i16; HIDDEN_SIZE], weights: &[i16; HIDDEN_SIZE]) {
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn vec_delta_avx2_from(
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn vec_delta_avx2_11_from(dst: &mut [i16; HIDDEN_SIZE], src: &[i16; HIDDEN_SIZE], add: &[i16; HIDDEN_SIZE], sub: &[i16; HIDDEN_SIZE]) {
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn vec_delta_avx2_12_from(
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_psq_chunk_12(
    vals: &mut [i16; HIDDEN_SIZE],
    dst: &mut [i16; HIDDEN_SIZE],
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
        let d = dst.as_mut_ptr().add(base) as *mut __m256i;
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_psq_chunk_8(vals: &mut [i16; HIDDEN_SIZE], dst: &mut [i16; HIDDEN_SIZE], net: &'static Network, adds: &[u16], subs: &[u16], base: usize) {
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
        let d = dst.as_mut_ptr().add(base) as *mut __m256i;
        _mm256_store_si256(v, a0);
        _mm256_store_si256(v.add(1), a1);
        _mm256_store_si256(v.add(2), a2);
        _mm256_store_si256(v.add(3), a3);
        _mm256_store_si256(v.add(4), a4);
        _mm256_store_si256(v.add(5), a5);
        _mm256_store_si256(v.add(6), a6);
        _mm256_store_si256(v.add(7), a7);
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_psq_lists_avx2(vals: &mut [i16; HIDDEN_SIZE], dst: &mut [i16; HIDDEN_SIZE], net: &'static Network, adds: &[u16], subs: &[u16]) {
    unsafe {
        apply_psq_chunk_12(vals, dst, net, adds, subs, 0);
        apply_psq_chunk_12(vals, dst, net, adds, subs, 192);
        apply_psq_chunk_8(vals, dst, net, adds, subs, 384);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_threat_chunk_12(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    weights: &ThreatWeights,
    subs: &[u16],
    adds: &[u16],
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

        const PREFETCH_AHEAD: usize = 3;
        let rows = weights.rows.as_ptr();
        for &idx in subs.iter().take(PREFETCH_AHEAD) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE + base), 3);
        }
        for (n, &idx) in subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < subs.len() {
                prefetch_lines(rows.add(subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base), 3);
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
        for &idx in adds.iter().take(PREFETCH_AHEAD) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE + base), 3);
        }
        for (n, &idx) in adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < adds.len() {
                prefetch_lines(rows.add(adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base), 3);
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_threat_chunk_8(dst: &mut [i16; HIDDEN_SIZE], src: &[i16; HIDDEN_SIZE], weights: &ThreatWeights, subs: &[u16], adds: &[u16], base: usize) {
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

        const PREFETCH_AHEAD: usize = 3;
        let rows = weights.rows.as_ptr();
        for &idx in subs.iter().take(PREFETCH_AHEAD) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE + base), 2);
        }
        for (n, &idx) in subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < subs.len() {
                prefetch_lines(rows.add(subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base), 2);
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
        for &idx in adds.iter().take(PREFETCH_AHEAD) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE + base), 2);
        }
        for (n, &idx) in adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < adds.len() {
                prefetch_lines(rows.add(adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE + base), 2);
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_threat_delta_from_avx2(dst: &mut [i16; HIDDEN_SIZE], src: &[i16; HIDDEN_SIZE], weights: &ThreatWeights, subs: &[u16], adds: &[u16]) {
    unsafe {
        apply_threat_chunk_12(dst, src, weights, subs, adds, 0);
        apply_threat_chunk_12(dst, src, weights, subs, adds, 192);
        apply_threat_chunk_8(dst, src, weights, subs, adds, 384);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn apply_threat_rows_avx2(acc: &mut [i16; HIDDEN_SIZE], weights: &ThreatWeights, list: &[u16], add: bool) {
    use std::arch::x86_64::*;
    const PREFETCH_AHEAD: usize = 3;
    unsafe {
        for (n, &index) in list.iter().enumerate() {
            if let Some(&ahead) = list.get(n + PREFETCH_AHEAD) {
                prefetch_lines(weights.rows.as_ptr().add(ahead as usize * HIDDEN_SIZE), 8);
            }
            let row = weights.rows.as_ptr().add(index as usize * HIDDEN_SIZE);
            let mut i = 0;
            while i < HIDDEN_SIZE {
                let w = _mm256_cvtepi8_epi16(_mm_loadu_si128(row.add(i) as *const __m128i));
                let a = _mm256_loadu_si256(acc.as_ptr().add(i) as *const __m256i);
                let r = if add { _mm256_add_epi16(a, w) } else { _mm256_sub_epi16(a, w) };
                _mm256_storeu_si256(acc.as_mut_ptr().add(i) as *mut __m256i, r);
                i += 16;
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
unsafe fn refresh_threat_side_avx2(dst: &mut [i16; HIDDEN_SIZE], weights: &ThreatWeights, list: &[u16]) {
    use std::arch::x86_64::*;
    unsafe {
        let rows = weights.rows.as_ptr();
        let len = list.len();
        let main_end = len.saturating_sub(3);

        for &idx in list.iter().take(3) {
            prefetch_lines(rows.add(idx as usize * HIDDEN_SIZE), 3);
        }

        let mut a0 = _mm256_setzero_si256();
        let mut a1 = _mm256_setzero_si256();
        let mut a2 = _mm256_setzero_si256();
        let mut a3 = _mm256_setzero_si256();
        let mut a4 = _mm256_setzero_si256();
        let mut a5 = _mm256_setzero_si256();
        let mut a6 = _mm256_setzero_si256();
        let mut a7 = _mm256_setzero_si256();
        let mut a8 = _mm256_setzero_si256();
        let mut a9 = _mm256_setzero_si256();
        let mut a10 = _mm256_setzero_si256();
        let mut a11 = _mm256_setzero_si256();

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

        a0 = _mm256_setzero_si256();
        a1 = _mm256_setzero_si256();
        a2 = _mm256_setzero_si256();
        a3 = _mm256_setzero_si256();
        a4 = _mm256_setzero_si256();
        a5 = _mm256_setzero_si256();
        a6 = _mm256_setzero_si256();
        a7 = _mm256_setzero_si256();
        a8 = _mm256_setzero_si256();
        a9 = _mm256_setzero_si256();
        a10 = _mm256_setzero_si256();
        a11 = _mm256_setzero_si256();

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

        let mut a0 = _mm256_setzero_si256();
        let mut a1 = _mm256_setzero_si256();
        let mut a2 = _mm256_setzero_si256();
        let mut a3 = _mm256_setzero_si256();
        let mut a4 = _mm256_setzero_si256();
        let mut a5 = _mm256_setzero_si256();
        let mut a6 = _mm256_setzero_si256();
        let mut a7 = _mm256_setzero_si256();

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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(dead_code)]
pub(super) unsafe fn evaluate_avx2(acc: &Accumulator, us: usize, them: usize, bucket: usize, net: &'static Network) -> i32 {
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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
#[allow(dead_code)]
unsafe fn vec_add_avx512(acc: &mut [i16; HIDDEN_SIZE], weights: &[i16; HIDDEN_SIZE]) {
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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn vec_delta_avx512_from(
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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn vec_delta_avx512_11_from(dst: &mut [i16; HIDDEN_SIZE], src: &[i16; HIDDEN_SIZE], add: &[i16; HIDDEN_SIZE], sub: &[i16; HIDDEN_SIZE]) {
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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn vec_delta_avx512_12_from(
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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn apply_psq_lists_avx512(vals: &mut [i16; HIDDEN_SIZE], dst: &mut [i16; HIDDEN_SIZE], net: &'static Network, adds: &[u16], subs: &[u16]) {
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
        let d = dst.as_mut_ptr() as *mut __m512i;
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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn apply_threat_delta_from_avx512(dst: &mut [i16; HIDDEN_SIZE], src: &[i16; HIDDEN_SIZE], weights: &ThreatWeights, subs: &[u16], adds: &[u16]) {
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

        const PREFETCH_AHEAD: usize = 3;
        let rows = weights.rows.as_ptr();
        for (n, &idx) in subs.iter().enumerate() {
            if n + PREFETCH_AHEAD < subs.len() {
                let p = rows.add(subs[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE);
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
        for (n, &idx) in adds.iter().enumerate() {
            if n + PREFETCH_AHEAD < adds.len() {
                let p = rows.add(adds[n + PREFETCH_AHEAD] as usize * HIDDEN_SIZE);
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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn apply_threat_rows_avx512(acc: &mut [i16; HIDDEN_SIZE], weights: &ThreatWeights, list: &[u16], add: bool) {
    use std::arch::x86_64::*;
    const PREFETCH_AHEAD: usize = 3;
    unsafe {
        for (n, &index) in list.iter().enumerate() {
            if let Some(&ahead) = list.get(n + PREFETCH_AHEAD) {
                let p = weights.rows.as_ptr().add(ahead as usize * HIDDEN_SIZE);
                _mm_prefetch(p, _MM_HINT_T0);
                _mm_prefetch(p.add(256), _MM_HINT_T0);
            }
            let row = weights.rows.as_ptr().add(index as usize * HIDDEN_SIZE) as *const __m256i;
            let a_ptr = acc.as_mut_ptr() as *mut __m512i;
            for i in 0..(HIDDEN_SIZE / 32) {
                let w = _mm512_cvtepi8_epi16(_mm256_load_si256(row.add(i)));
                let a = _mm512_loadu_si512(a_ptr.add(i));
                let r = if add { _mm512_add_epi16(a, w) } else { _mm512_sub_epi16(a, w) };
                _mm512_storeu_si512(a_ptr.add(i), r);
            }
        }
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn refresh_threat_side_avx512(dst: &mut [i16; HIDDEN_SIZE], weights: &ThreatWeights, list: &[u16]) {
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

        let mut a0 = _mm512_setzero_si512();
        let mut a1 = _mm512_setzero_si512();
        let mut a2 = _mm512_setzero_si512();
        let mut a3 = _mm512_setzero_si512();
        let mut a4 = _mm512_setzero_si512();
        let mut a5 = _mm512_setzero_si512();
        let mut a6 = _mm512_setzero_si512();
        let mut a7 = _mm512_setzero_si512();
        let mut a8 = _mm512_setzero_si512();
        let mut a9 = _mm512_setzero_si512();
        let mut a10 = _mm512_setzero_si512();
        let mut a11 = _mm512_setzero_si512();
        let mut a12 = _mm512_setzero_si512();
        let mut a13 = _mm512_setzero_si512();
        let mut a14 = _mm512_setzero_si512();
        let mut a15 = _mm512_setzero_si512();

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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn evaluate_avx512(acc: &Accumulator, us: usize, them: usize, bucket: usize, net: &'static Network) -> i32 {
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

#[cfg(target_arch = "aarch64")]
#[allow(dead_code)]
unsafe fn vec_add_neon(acc: &mut [i16; HIDDEN_SIZE], weights: &[i16; HIDDEN_SIZE]) {
    use std::arch::aarch64::*;
    unsafe {
        let a_ptr = acc.as_mut_ptr();
        let w_ptr = weights.as_ptr();
        for i in (0..HIDDEN_SIZE).step_by(8) {
            let va = vld1q_s16(a_ptr.add(i));
            let vw = vld1q_s16(w_ptr.add(i));
            vst1q_s16(a_ptr.add(i), vaddq_s16(va, vw));
        }
    }
}

#[cfg(target_arch = "aarch64")]
unsafe fn evaluate_neon(acc: &Accumulator, us: usize, them: usize, bucket: usize, net: &'static Network) -> i32 {
    use std::arch::aarch64::*;
    unsafe {
        let qa = vdupq_n_s16(QA);
        let zero = vdupq_n_s16(0);
        let mut sum0 = vdupq_n_s32(0);
        let mut sum1 = vdupq_n_s32(0);

        let mut evaluate_side = |vals: &[i16; HIDDEN_SIZE], offset: usize| {
            let v_ptr = vals.as_ptr();
            let w_ptr = net.output_weights[bucket][offset..].as_ptr();

            for chunk in (0..HIDDEN_SIZE).step_by(8) {
                let v = vld1q_s16(v_ptr.add(chunk));
                let clamped = vminq_s16(vmaxq_s16(v, zero), qa);

                let y_low = vmovl_s16(vget_low_s16(clamped));
                let y_high = vmovl_high_s16(clamped);

                let w = vld1q_s16(w_ptr.add(chunk));
                let w_low = vmovl_s16(vget_low_s16(w));
                let w_high = vmovl_high_s16(w);

                let sq_low = vmulq_s32(y_low, y_low);
                let sq_high = vmulq_s32(y_high, y_high);

                sum0 = vaddq_s32(sum0, vmulq_s32(sq_low, w_low));
                sum1 = vaddq_s32(sum1, vmulq_s32(sq_high, w_high));
            }
        };

        evaluate_side(&acc.vals[us], 0);
        evaluate_side(&acc.vals[them], HIDDEN_SIZE);

        let mut arr = [0i32; 8];
        vst1q_s32(arr.as_mut_ptr(), sum0);
        vst1q_s32(arr.as_mut_ptr().add(4), sum1);

        let mut output = 0i64;
        for i in 0..8 {
            output += arr[i] as i64;
        }

        output /= i64::from(QA);
        output += i64::from(net.output_bias[bucket]);
        output *= SCALE as i64;
        output /= i64::from(QA) * i64::from(QB);

        output as i32
    }
}