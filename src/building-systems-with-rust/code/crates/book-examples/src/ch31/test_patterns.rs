//! Section 31.1: Unit, integration, and doc test architecture.
//!
//! Demonstrates trait-based deterministic fakes (no mocking framework),
//! table-driven tests, RAII cleanup fixtures, `#[should_panic(expected = ...)]`,
//! and doctests that verify API misuse fails to compile:
//!
//! ```compile_fail,E0277
//! use book_examples::ch31::test_patterns::{Clock, RateLimiter};
//!
//! // Passing a plain closure where a `Clock` trait object/impl is required
//! // fails with a clear compile-time trait bound error (E0277).
//! let _limiter = RateLimiter::new(|| 0u64, 5, 10);
//! ```

use std::collections::VecDeque;

/// Abstract clock so time-dependent systems code stays 100% deterministic in tests.
pub trait Clock {
    fn now_ms(&self) -> u64;
}

/// Sliding-window rate limiter parameterized over any [`Clock`].
///
/// # Examples
///
/// ```
/// use book_examples::ch31::test_patterns::{Clock, RateLimiter};
///
/// struct FixedClock(u64);
/// impl Clock for FixedClock {
///     fn now_ms(&self) -> u64 {
///         self.0
///     }
/// }
///
/// let mut limiter = RateLimiter::new(FixedClock(1_000), 2, 500);
/// assert!(limiter.allow());
/// assert!(limiter.allow());
/// assert!(!limiter.allow());
/// ```
#[derive(Debug)]
pub struct RateLimiter<C> {
    clock: C,
    max_requests: usize,
    window_ms: u64,
    timestamps: VecDeque<u64>,
}

impl<C: Clock> RateLimiter<C> {
    /// Creates a limiter allowing at most `max_requests` per `window_ms`.
    ///
    /// # Panics
    ///
    /// Panics if `window_ms == 0`.
    pub fn new(clock: C, max_requests: usize, window_ms: u64) -> Self {
        assert!(window_ms > 0, "rate-limit window_ms must be positive");
        Self {
            clock,
            max_requests,
            window_ms,
            timestamps: VecDeque::with_capacity(max_requests),
        }
    }

    /// Returns `true` if the request is admitted under the current sliding window.
    pub fn allow(&mut self) -> bool {
        let now = self.clock.now_ms();
        let cutoff = now.saturating_sub(self.window_ms);
        while self.timestamps.front().is_some_and(|&ts| ts <= cutoff) {
            self.timestamps.pop_front();
        }
        if self.timestamps.len() < self.max_requests {
            self.timestamps.push_back(now);
            true
        } else {
            false
        }
    }

    pub fn clock_mut(&mut self) -> &mut C {
        &mut self.clock
    }
}

/// Parses a `"key=value"` configuration line (private-friendly helper for table tests).
pub fn parse_kv_line(line: &str) -> Result<(&str, &str), &'static str> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Err("empty or comment line");
    }
    let (k, v) = trimmed.split_once('=').ok_or("missing '=' separator")?;
    let key = k.trim();
    let val = v.trim();
    if key.is_empty() {
        return Err("empty key");
    }
    Ok((key, val))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct FakeClock(Cell<u64>);

    impl FakeClock {
        fn new(start_ms: u64) -> Self {
            Self(Cell::new(start_ms))
        }
        fn advance(&self, delta_ms: u64) {
            self.0.set(self.0.get() + delta_ms);
        }
    }

    impl Clock for FakeClock {
        fn now_ms(&self) -> u64 {
            self.0.get()
        }
    }

    #[test]
    fn rate_limiter_sliding_window_is_deterministic_with_fake_clock() {
        let mut limiter = RateLimiter::new(FakeClock::new(100), 2, 50);
        assert!(limiter.allow()); // t = 100
        limiter.clock_mut().advance(20);
        assert!(limiter.allow()); // t = 120
        assert!(!limiter.allow()); // t = 120, window full

        // Advance past t = 100 + 50 = 150 so the first entry expires.
        limiter.clock_mut().advance(31); // t = 151
        assert!(limiter.allow());
        assert!(!limiter.allow());
    }

    #[test]
    #[should_panic(expected = "rate-limit window_ms must be positive")]
    fn zero_window_panics_with_clear_contract_message() {
        let _ = RateLimiter::new(FakeClock::new(0), 1, 0);
    }

    #[test]
    fn table_driven_parse_kv_line() -> Result<(), &'static str> {
        let valid_cases = [
            ("host=localhost", ("host", "localhost")),
            ("  port = 8080  ", ("port", "8080")),
            ("empty_val=", ("empty_val", "")),
            ("expr=a=b+c", ("expr", "a=b+c")),
        ];
        for (input, expected) in valid_cases {
            assert_eq!(parse_kv_line(input)?, expected, "input: {input:?}");
        }

        let invalid_cases = [
            ("", "empty or comment line"),
            ("   # comment", "empty or comment line"),
            ("no_equals_here", "missing '=' separator"),
            ("=missing_key", "empty key"),
        ];
        for (input, expected_err) in invalid_cases {
            assert_eq!(
                parse_kv_line(input).unwrap_err(),
                expected_err,
                "input: {input:?}"
            );
        }
        Ok(())
    }
}
