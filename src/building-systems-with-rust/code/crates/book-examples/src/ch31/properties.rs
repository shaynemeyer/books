//! Section 31.2: Property-based testing with `proptest`.
//!
//! Demonstrates round-trip, idempotence, model-based testing, custom
//! strategies, and deterministic shrinking via `ValueTree`.

/// Run-length encodes a byte slice into `(byte, run_len)` pairs where
/// `run_len` fits in `1..=255`.
pub fn rle_encode(input: &[u8]) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let byte = input[i];
        let mut count = 1u8;
        while i + usize::from(count) < input.len()
            && input[i + usize::from(count)] == byte
            && count < u8::MAX
        {
            count += 1;
        }
        out.push((byte, count));
        i += usize::from(count);
    }
    out
}

/// Decodes an RLE stream produced by [`rle_encode`].
pub fn rle_decode(runs: &[(u8, u8)]) -> Vec<u8> {
    let total: usize = runs.iter().map(|&(_, c)| usize::from(c)).sum();
    let mut out = Vec::with_capacity(total);
    for &(byte, count) in runs {
        out.resize(out.len() + usize::from(count), byte);
    }
    out
}

/// Normalizes a slash-delimited logical path: collapses repeated `/` and
/// strips trailing `/` (preserving a lone `"/"`).
pub fn normalize_slashes(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut prev_slash = false;
    for ch in path.chars() {
        if ch == '/' {
            if !prev_slash {
                out.push('/');
            }
            prev_slash = true;
        } else {
            out.push(ch);
            prev_slash = false;
        }
    }
    while out.len() > 1 && out.ends_with('/') {
        out.pop();
    }
    out
}

/// A small bounded FIFO queue verified against `VecDeque` by a stateful
/// model-based property test.
#[derive(Debug, Clone)]
pub struct BoundedQueue<T> {
    cap: usize,
    buf: Vec<T>,
}

impl<T> BoundedQueue<T> {
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            buf: Vec::with_capacity(cap),
        }
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.buf.len() == self.cap {
            return Err(value);
        }
        self.buf.push(value);
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.buf.is_empty() {
            None
        } else {
            Some(self.buf.remove(0))
        }
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
}

/// Deliberately buggy function (fails when `a + b` wraps `u8`) used in a
/// non-failing test to demonstrate `proptest`'s exact `ValueTree` shrinking.
pub fn buggy_average(a: u8, b: u8) -> u8 {
    a.wrapping_add(b) / 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use proptest::test_runner::{Config, TestError, TestRunner};
    use std::collections::VecDeque;

    #[derive(Clone, Debug)]
    enum QueueOp {
        Push(u16),
        Pop,
    }

    fn queue_op_strategy() -> impl Strategy<Value = QueueOp> {
        prop_oneof![
            3 => any::<u16>().prop_map(QueueOp::Push),
            2 => Just(QueueOp::Pop),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 256,
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn rle_round_trip_and_non_empty_runs(input in prop::collection::vec(any::<u8>(), 0..=1024)) {
            let encoded = rle_encode(&input);
            // Invariant 1: no zero-length runs.
            prop_assert!(encoded.iter().all(|&(_, count)| count >= 1));
            // Invariant 2: lossless round-trip.
            prop_assert_eq!(rle_decode(&encoded), input);
        }

        #[test]
        fn normalize_slashes_is_idempotent(path in "[a-z0-9/]{0,64}") {
            let once = normalize_slashes(&path);
            let twice = normalize_slashes(&once);
            prop_assert_eq!(&once, &twice);
            prop_assert!(!once.contains("//"));
            if once.len() > 1 {
                prop_assert!(!once.ends_with('/'));
            }
        }

        #[test]
        fn bounded_queue_matches_vecdeque_oracle(
            cap in 1usize..=8,
            ops in prop::collection::vec(queue_op_strategy(), 0..=64),
        ) {
            let mut sut = BoundedQueue::new(cap);
            let mut oracle = VecDeque::with_capacity(cap);

            for op in ops {
                match op {
                    QueueOp::Push(v) => {
                        let sut_res = sut.push(v);
                        let oracle_res = if oracle.len() == cap {
                            Err(v)
                        } else {
                            oracle.push_back(v);
                            Ok(())
                        };
                        prop_assert_eq!(sut_res, oracle_res);
                    }
                    QueueOp::Pop => {
                        prop_assert_eq!(sut.pop(), oracle.pop_front());
                    }
                }
                prop_assert_eq!(sut.len(), oracle.len());
                prop_assert_eq!(sut.is_empty(), oracle.is_empty());
            }
        }
    }

    #[test]
    fn proptest_shrinks_overflow_bug_to_minimal_counterexample() {
        let mut runner = TestRunner::new(Config {
            cases: 256,
            failure_persistence: None,
            ..Config::default()
        });
        let result = runner.run(&(any::<u8>(), any::<u8>()), |(a, b)| {
            let expected = ((u16::from(a) + u16::from(b)) / 2) as u8;
            prop_assert_eq!(buggy_average(a, b), expected);
            Ok(())
        });

        match result {
            Err(TestError::Fail(_, (a, b))) => {
                // Coordinate-wise shrinking lowers `a` first, then `b`, stopping
                // on the exact failure boundary `a + b == 256` where decrementing
                // either element by 1 would make the test pass.
                assert_eq!(u16::from(a) + u16::from(b), 256);
            }
            other => panic!("expected shrunk failure, got {other:?}"),
        }
    }
}
