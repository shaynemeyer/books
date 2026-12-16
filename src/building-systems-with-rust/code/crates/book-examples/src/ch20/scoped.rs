//! Section 20.2: Scoped Threads.

use std::thread;

/// Sums `data` across up to `workers` scoped threads that borrow slices of
/// `data` directly — zero `Arc`s and zero cloning.
pub fn parallel_sum_chunks(data: &[u64], workers: usize) -> u64 {
    if data.is_empty() {
        return 0;
    }
    let workers = workers.max(1);
    let chunk_size = data.len().div_ceil(workers);

    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk_size)
            .map(|chunk| s.spawn(move || chunk.iter().copied().sum::<u64>()))
            .collect();

        handles
            .into_iter()
            .map(|h| h.join().expect("chunk worker panicked"))
            .sum()
    })
}

/// Multiplies every element of `data` in place by `factor` across disjoint
/// mutable slices using `thread::scope` — zero locks needed.
pub fn scale_in_place(data: &mut [u64], factor: u64, workers: usize) {
    if data.is_empty() {
        return;
    }
    let workers = workers.max(1);
    let chunk_size = data.len().div_ceil(workers);

    thread::scope(|s| {
        for chunk in data.chunks_mut(chunk_size) {
            s.spawn(move || {
                for item in chunk {
                    *item = item.saturating_mul(factor);
                }
            });
        }
    });
}

/// A scoped thread cannot borrow a local created *inside* `thread::scope`'s
/// closure because that local drops before the scope joins its threads.
///
/// ```compile_fail,E0373
/// use std::thread;
///
/// thread::scope(|s| {
///     let inside = String::from("too short-lived");
///     s.spawn(|| {
///         println!("{inside}");
///     });
/// });
/// ```
pub fn _doc_scope_local_borrow_rejected() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_sum_matches_sequential() {
        let data: Vec<u64> = (1..=1_000).collect();
        assert_eq!(parallel_sum_chunks(&data, 4), 500_500);
        assert_eq!(parallel_sum_chunks(&[], 4), 0);
    }

    #[test]
    fn scale_in_place_updates_all_elements() {
        let mut data: Vec<u64> = (1..=100).collect();
        scale_in_place(&mut data, 3, 4);
        let expected: Vec<u64> = (1..=100).map(|n| n * 3).collect();
        assert_eq!(data, expected);
    }

    #[test]
    fn unjoined_scoped_thread_panic_propagates_out_of_scope() {
        let result = std::panic::catch_unwind(|| {
            thread::scope(|s| {
                s.spawn(|| {
                    panic!("unjoined scoped boom");
                });
            });
        });
        assert!(result.is_err());
    }
}
