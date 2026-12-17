//! Section 29.5: Auto-vectorization and portable `std::arch` SIMD with runtime
//! CPU feature detection and safe scalar fallback.

/// Naive left-to-right `f32` dot product. Because IEEE 754 floating-point
/// addition is not associative, LLVM must preserve strict sequential order and
/// cannot auto-vectorize this reduction into parallel SIMD lanes.
#[inline(never)]
pub fn dot_product_scalar(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = 0.0_f32;
    for (&x, &y) in a.iter().zip(b.iter()) {
        sum += x * y;
    }
    sum
}

/// Safe 4-lane unrolled dot product using `slice::as_chunks::<4>()`. Breaking
/// the serial dependency chain into four independent accumulators allows LLVM
/// to auto-vectorize into 128-bit NEON / SSE / AVX lanes in 100% safe Rust.
#[inline(never)]
pub fn dot_product_lanes4(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len().min(b.len());
    let (a_chunks, a_rem) = a[..len].as_chunks::<4>();
    let (b_chunks, b_rem) = b[..len].as_chunks::<4>();

    let mut acc = [0.0_f32; 4];
    for (ac, bc) in a_chunks.iter().zip(b_chunks.iter()) {
        acc[0] += ac[0] * bc[0];
        acc[1] += ac[1] * bc[1];
        acc[2] += ac[2] * bc[2];
        acc[3] += ac[3] * bc[3];
    }

    let mut total = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    for (&x, &y) in a_rem.iter().zip(b_rem.iter()) {
        total += x * y;
    }
    total
}

/// Safe scalar `u32` sum accumulating into `u64` (LLVM auto-vectorizes this
/// nicely under `--release` because integer addition IS associative).
#[inline(never)]
pub fn sum_u32_scalar(data: &[u32]) -> u64 {
    let mut total = 0_u64;
    for &x in data {
        total = total.wrapping_add(u64::from(x));
    }
    total
}

/// Portable runtime-dispatched `u32 -> u64` SIMD sum:
/// - On `aarch64` with NEON, runs 128-bit widening NEON vector intrinsics.
/// - On `x86_64` with AVX2, runs 256-bit AVX2 vector intrinsics.
/// - On every other CPU/target, falls back cleanly to [`sum_u32_scalar`].
pub fn sum_u32_simd(data: &[u32]) -> u64 {
    #[cfg(target_arch = "aarch64")]
    {
        if std::arch::is_aarch64_feature_detected!("neon") {
            // SAFETY: Runtime feature detection confirmed NEON is available.
            return unsafe { sum_u32_neon(data) };
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: Runtime feature detection confirmed AVX2 is available.
            return unsafe { sum_u32_avx2(data) };
        }
    }
    sum_u32_scalar(data)
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn sum_u32_neon(data: &[u32]) -> u64 {
    use std::arch::aarch64::{vaddq_u64, vdupq_n_u64, vgetq_lane_u64, vld1q_u32, vpaddlq_u32};

    // Unroll 4 independent 128-bit accumulators (16 u32s per iteration) to
    // hide NEON add latency and saturate superscalar execution pipes.
    let (chunks16, tail) = data.as_chunks::<16>();
    let mut a0 = vdupq_n_u64(0);
    let mut a1 = vdupq_n_u64(0);
    let mut a2 = vdupq_n_u64(0);
    let mut a3 = vdupq_n_u64(0);

    for chunk in chunks16 {
        let p = chunk.as_ptr();
        // SAFETY: `chunk` holds 16 contiguous `u32`s (64 readable bytes).
        unsafe {
            a0 = vaddq_u64(a0, vpaddlq_u32(vld1q_u32(p)));
            a1 = vaddq_u64(a1, vpaddlq_u32(vld1q_u32(p.add(4))));
            a2 = vaddq_u64(a2, vpaddlq_u32(vld1q_u32(p.add(8))));
            a3 = vaddq_u64(a3, vpaddlq_u32(vld1q_u32(p.add(12))));
        }
    }

    let acc = vaddq_u64(vaddq_u64(a0, a1), vaddq_u64(a2, a3));
    let mut total = vgetq_lane_u64::<0>(acc).wrapping_add(vgetq_lane_u64::<1>(acc));
    for &x in tail {
        total = total.wrapping_add(u64::from(x));
    }
    total
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn sum_u32_avx2(data: &[u32]) -> u64 {
    use std::arch::x86_64::{
        __m256i, _mm256_add_epi64, _mm256_and_si256, _mm256_loadu_si256, _mm256_set1_epi64x,
        _mm256_setzero_si256, _mm256_srli_epi64, _mm256_storeu_si256,
    };

    let (chunks, rem) = data.as_chunks::<8>();
    let mut acc = _mm256_setzero_si256();
    let low_mask = _mm256_set1_epi64x(0x0000_0000_FFFF_FFFF_u64 as i64);

    for chunk in chunks {
        // SAFETY: `chunk` is `[u32; 8]` (32 readable bytes); unaligned load is safe.
        let v = unsafe { _mm256_loadu_si256(chunk.as_ptr().cast::<__m256i>()) };
        let lo = _mm256_and_si256(v, low_mask);
        let hi = _mm256_srli_epi64::<32>(v);
        acc = _mm256_add_epi64(acc, lo);
        acc = _mm256_add_epi64(acc, hi);
    }

    let mut lanes = [0_u64; 4];
    // SAFETY: `lanes` holds 32 writable bytes for an unaligned 256-bit store.
    unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast::<__m256i>(), acc) };
    let mut total = lanes[0]
        .wrapping_add(lanes[1])
        .wrapping_add(lanes[2])
        .wrapping_add(lanes[3]);
    for &x in rem {
        total = total.wrapping_add(u64::from(x));
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_product_lanes4_matches_scalar_within_float_tolerance() {
        let a: Vec<f32> = (0..1_003).map(|i| (i as f32) * 0.25).collect();
        let b: Vec<f32> = (0..1_003).map(|i| ((i % 17) as f32) * 0.5).collect();

        let s = dot_product_scalar(&a, &b);
        let v = dot_product_lanes4(&a, &b);
        let rel_err = (s - v).abs() / s.abs().max(1.0);
        assert!(rel_err < 1e-5, "scalar={s}, lanes4={v}, rel_err={rel_err}");
    }

    #[test]
    fn simd_sum_matches_scalar_across_lengths_and_max_values() {
        for len in [0, 1, 3, 4, 7, 8, 9, 15, 16, 17, 1_023] {
            let data: Vec<u32> = (0..len)
                .map(|i| (i as u32).wrapping_mul(2654435761))
                .collect();
            assert_eq!(sum_u32_simd(&data), sum_u32_scalar(&data), "len={len}");
        }
        // Verify widening prevents 32-bit overflow even on `u32::MAX` elements.
        let huge = [u32::MAX; 19];
        assert_eq!(sum_u32_simd(&huge), u64::from(u32::MAX) * 19);
    }
}
