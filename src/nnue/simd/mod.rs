#[cfg(target_arch = "x86_64")]
mod avx2;
#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
mod avx512;

use super::{Accumulator, HIDDEN_SIZE, Network, QA, QB, SCALE, ThreatWeights};

#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub(crate) fn has_avx2() -> bool {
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
pub(crate) fn has_avx512_vnni() -> bool {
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
pub(crate) fn has_avx_vnni() -> bool {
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
#[inline(always)]
pub(super) unsafe fn prefetch_lines(ptr: *const i8, lines: usize) {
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
        unsafe { avx512::vec_add_avx512(vals, weights) };
        return;
    }

    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { avx2::vec_add_avx2(vals, weights) };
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
        unsafe { avx512::vec_delta_avx512_from(dst, src, add1, add2, sub1, sub2) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { avx2::vec_delta_avx2_from(dst, src, add1, add2, sub1, sub2) };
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
        unsafe { avx512::vec_delta_avx512_11_from(dst, src, add, sub) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { avx2::vec_delta_avx2_11_from(dst, src, add, sub) };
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
        unsafe { avx512::vec_delta_avx512_12_from(dst, src, add, sub1, sub2) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { avx2::vec_delta_avx2_12_from(dst, src, add, sub1, sub2) };
            return;
        }
    }
    for i in 0..HIDDEN_SIZE {
        dst[i] = src[i].wrapping_add(add[i]).wrapping_sub(sub1[i]).wrapping_sub(sub2[i]);
    }
}

#[inline(always)]
pub(super) fn apply_psq_lists(
    vals: &mut [i16; HIDDEN_SIZE],
    dst: Option<&mut [i16; HIDDEN_SIZE]>,
    net: &'static Network,
    adds: &[u16],
    subs: &[u16],
) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { avx512::apply_psq_lists_avx512(vals, dst, net, adds, subs) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { avx2::apply_psq_lists_avx2(vals, dst, net, adds, subs) };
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
    if let Some(d) = dst {
        *d = *vals;
    }
}

#[inline(always)]
pub(super) fn apply_combined_delta_simd(
    dst: &mut [i16; HIDDEN_SIZE],
    src: &[i16; HIDDEN_SIZE],
    net: &'static Network,
    psq_adds: &[u16],
    psq_subs: &[u16],
    weights: &ThreatWeights,
    threat_subs: &[u16],
    threat_adds: &[u16],
) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { avx512::apply_combined_delta_avx512(dst, src, net, psq_adds, psq_subs, weights, threat_subs, threat_adds) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { avx2::apply_combined_delta_avx2(dst, src, net, psq_adds, psq_subs, weights, threat_subs, threat_adds) };
            return;
        }
    }
    *dst = *src;
    for &idx in psq_subs {
        let w = &net.feature_weights[idx as usize].vals;
        for i in 0..HIDDEN_SIZE {
            dst[i] = dst[i].wrapping_sub(w[i]);
        }
    }
    for &idx in psq_adds {
        let w = &net.feature_weights[idx as usize].vals;
        for i in 0..HIDDEN_SIZE {
            dst[i] = dst[i].wrapping_add(w[i]);
        }
    }
    for &index in threat_subs {
        let base = index as usize * HIDDEN_SIZE;
        let row = &weights.rows[base..base + HIDDEN_SIZE];
        for i in 0..HIDDEN_SIZE {
            dst[i] = dst[i].wrapping_sub(i16::from(row[i]));
        }
    }
    for &index in threat_adds {
        let base = index as usize * HIDDEN_SIZE;
        let row = &weights.rows[base..base + HIDDEN_SIZE];
        for i in 0..HIDDEN_SIZE {
            dst[i] = dst[i].wrapping_add(i16::from(row[i]));
        }
    }
}

#[inline(always)]
pub(super) fn refresh_threat_combined_simd(
    dst: &mut [i16; HIDDEN_SIZE],
    psq_base: &[i16; HIDDEN_SIZE],
    weights: &ThreatWeights,
    list: &[u16],
) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
    {
        unsafe { avx512::refresh_threat_combined_avx512(dst, psq_base, weights, list) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            unsafe { avx2::refresh_threat_combined_avx2(dst, psq_base, weights, list) };
            return;
        }
    }
    *dst = *psq_base;
    for &index in list {
        let base = index as usize * HIDDEN_SIZE;
        let row = &weights.rows[base..base + HIDDEN_SIZE];
        for i in 0..HIDDEN_SIZE {
            dst[i] = dst[i].wrapping_add(i16::from(row[i]));
        }
    }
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
        return unsafe { avx512::evaluate_avx512(acc, us, them, bucket, net) };
    }

    #[cfg(all(target_arch = "x86_64", not(all(target_feature = "avx512f", target_feature = "avx512bw"))))]
    {
        if has_avx2() {
            return unsafe { avx2::evaluate_avx2(acc, us, them, bucket, net) };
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