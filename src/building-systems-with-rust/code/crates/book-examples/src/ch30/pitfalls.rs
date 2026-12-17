//! Section 30.6: Microbenchmarking pitfalls — dead-code elimination, constant
//! folding, mutated-input reuse (sorting already-sorted data), setup pollution,
//! and measuring sub-nanosecond work without batching.

#![forbid(unsafe_code)]

use std::hint::black_box;

/// Deterministic pseudo-random unsorted vector for sorting benchmarks.
pub fn unsorted_numbers(len: usize) -> Vec<u64> {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push(state);
    }
    out
}

/// Pure function that LLVM will constant-fold or eliminate completely if its
/// input is a constant and its output is not passed through `black_box`.
pub fn checksum_mix(n: u64) -> u64 {
    let mut acc = n.wrapping_mul(0x517C_C1B7_2722_0A95);
    for i in 0..64_u64 {
        acc = acc.rotate_left(7).wrapping_add(i ^ n);
    }
    acc
}

/// Pitfall 1 fix: guard BOTH the input and output with `std::hint::black_box`
/// so LLVM cannot constant-fold `n` or dead-code-eliminate the return value.
pub fn guarded_checksum_mix(n: u64) -> u64 {
    black_box(checksum_mix(black_box(n)))
}

/// Counts inversions in a short slice to demonstrate why re-sorting the same
/// mutated buffer across benchmark iterations destroys benchmark validity.
pub fn is_non_decreasing(values: &[u64]) -> bool {
    values.windows(2).all(|w| w[0] <= w[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutated_sort_pitfall_turns_unsorted_input_into_presorted_input() {
        let mut data = unsorted_numbers(256);
        assert!(!is_non_decreasing(&data));

        // Iteration 1 sorts unsorted data (O(n log n) real work).
        data.sort_unstable();
        assert!(is_non_decreasing(&data));

        // Every subsequent iteration on the same `&mut data` sorts ALREADY-SORTED
        // data, measuring the best-case presorted path instead of random input!
        // Criterion's `iter_batched` fixes this by cloning a fresh unsorted input
        // outside the timed closure.
        let fresh = unsorted_numbers(256);
        assert!(!is_non_decreasing(&fresh));
    }

    #[test]
    fn guarded_checksum_matches_plain_checksum() {
        assert_eq!(guarded_checksum_mix(42), checksum_mix(42));
    }
}
