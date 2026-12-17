//! Section 30.5: Assembly-level analysis — small `#[inline(never)]` kernels
//! inspected with `rustc --emit=asm` / `cargo-show-asm` to verify bounds-check
//! elimination, branchless `csel`/`cmov`, and SIMD vectorization.

#![forbid(unsafe_code)]

use std::hint::select_unpredictable;

/// Indirect gather indexing (`data[idx]`): because `indices` holds arbitrary
/// runtime positions, LLVM cannot prove bounds upfront and MUST emit a call to
/// `core::panicking::panic_bounds_check` inside the loop.
#[inline(never)]
pub fn sum_gathered_indexed(data: &[u32], indices: &[usize]) -> u64 {
    let mut sum = 0_u64;
    for &idx in indices {
        sum = sum.wrapping_add(u64::from(data[idx]));
    }
    sum
}

/// Strided index loop where a runtime `stride` prevents auto-vectorization
/// even after LLVM eliminates the inner bounds check.
#[inline(never)]
pub fn sum_strided_indexed(data: &[u32], stride: usize) -> u64 {
    if stride == 0 {
        return 0;
    }
    let mut sum = 0_u64;
    let mut i = 0_usize;
    while i < data.len() {
        sum = sum.wrapping_add(u64::from(data[i]));
        i += stride;
    }
    sum
}

/// Iterator-based contiguous sum: LLVM eliminates bounds checks and
/// auto-vectorizes across SIMD lanes.
#[inline(never)]
pub fn sum_slice_iter(data: &[u32]) -> u64 {
    data.iter()
        .fold(0_u64, |acc, &x| acc.wrapping_add(u64::from(x)))
}

/// Branchy threshold filter (compiles to a conditional jump `b.lo` / `jb` or
/// compiler-selected conditional instruction depending on surrounding code).
#[inline(never)]
pub fn accumulate_branchy(data: &[u32], threshold: u32) -> u64 {
    let mut acc = 0_u64;
    for &x in data {
        if x >= threshold {
            let v = u64::from(x);
            acc = acc.wrapping_add(v.wrapping_mul(v));
        }
    }
    acc
}

/// Branchless threshold filter using `std::hint::select_unpredictable`
/// (compiles to `csel` on AArch64 / `cmov` on x86-64 with zero jump).
#[inline(never)]
pub fn accumulate_branchless(data: &[u32], threshold: u32) -> u64 {
    let mut acc = 0_u64;
    for &x in data {
        let v = u64::from(x);
        let add = select_unpredictable(x >= threshold, v.wrapping_mul(v), 0_u64);
        acc = acc.wrapping_add(add);
    }
    acc
}

/// Scalar `f32` dot product (strict IEEE 754 left-to-right rounding forces
/// scalar `fmadd` / `vfmadd231ss`).
#[inline(never)]
pub fn dot_f32_scalar(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = 0.0_f32;
    for (&x, &y) in a.iter().zip(b.iter()) {
        sum += x * y;
    }
    sum
}

/// 4-lane `f32` dot product using `slice::as_chunks::<4>()` (lowers to vector
/// `fmla.4s` on AArch64 NEON / `vfmadd231ps` on x86-64 AVX2).
#[inline(never)]
pub fn dot_f32_lanes4(a: &[f32], b: &[f32]) -> f32 {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asm_kernels_produce_matching_results() {
        let data: Vec<u32> = (0..1_024).map(|i| (i * 37) % 256).collect();
        let indices: Vec<usize> = (0..data.len()).collect();
        assert_eq!(sum_gathered_indexed(&data, &indices), sum_slice_iter(&data));
        assert_eq!(sum_strided_indexed(&data, 1), sum_slice_iter(&data));
        assert_eq!(
            accumulate_branchy(&data, 128),
            accumulate_branchless(&data, 128)
        );

        let a: Vec<f32> = (0..257).map(|i| (i as f32) * 0.25).collect();
        let b: Vec<f32> = (0..257).map(|i| ((i % 7) as f32) * 0.5).collect();
        let s = dot_f32_scalar(&a, &b);
        let v = dot_f32_lanes4(&a, &b);
        assert!((s - v).abs() / s.abs().max(1.0) < 1e-5);
    }
}
