//! Section 28.2: Integer overflow, wrapping arithmetic, and safe numeric conversions.

#![forbid(unsafe_code)]

/// Errors returned when untrusted integer arithmetic overflows or fails narrowing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathError {
    Overflow,
    OutOfRange,
    ExceedsCap { requested: usize, max: usize },
}

/// Computes `header_bytes + count * elem_size` with overflow protection and a hard cap.
///
/// Prevents the classic C/release-Rust allocation wraparound bug where
/// `count * elem_size` wraps to a tiny number while subsequent reads assume
/// `count` elements fit.
pub fn checked_allocation_bytes(
    header_bytes: usize,
    count: u64,
    elem_size: usize,
    max_bytes: usize,
) -> Result<usize, MathError> {
    let count_usize = usize::try_from(count).map_err(|_| MathError::OutOfRange)?;
    let body = count_usize
        .checked_mul(elem_size)
        .ok_or(MathError::Overflow)?;
    let total = header_bytes.checked_add(body).ok_or(MathError::Overflow)?;
    if total > max_bytes {
        return Err(MathError::ExceedsCap {
            requested: total,
            max: max_bytes,
        });
    }
    Ok(total)
}

/// Demonstrates what happens if an allocator calculation wraps modulo 2^32
/// (matching Rust `--release` `+`/`*` without `overflow-checks = true`).
pub fn wrapped_u32_allocation(count: u32, elem_size: u32) -> u32 {
    count.wrapping_mul(elem_size)
}

/// Converts a signed wire offset into an unsigned `u64`, rejecting negatives
/// instead of silently turning `-1_i64 as u64` into `u64::MAX`.
pub fn parse_non_negative_offset(raw: i64) -> Result<u64, MathError> {
    u64::try_from(raw).map_err(|_| MathError::OutOfRange)
}

/// Saturating quota tracker that never wraps around on debit or credit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuotaBudget {
    remaining: u64,
    cap: u64,
}

impl QuotaBudget {
    pub fn new(cap: u64) -> Self {
        Self {
            remaining: cap,
            cap,
        }
    }

    /// Consumes `cost` units if available; returns `false` without underflowing.
    pub fn try_spend(&mut self, cost: u64) -> bool {
        match self.remaining.checked_sub(cost) {
            Some(next) => {
                self.remaining = next;
                true
            }
            None => false,
        }
    }

    /// Replenishes up to `self.cap` without ever wrapping past `u64::MAX`.
    pub fn refill(&mut self, amount: u64) {
        self.remaining = self.remaining.saturating_add(amount).min(self.cap);
    }

    pub fn remaining(&self) -> u64 {
        self.remaining
    }
}

/// Uses Rust 1.91+'s `strict_add` to guarantee a panic on overflow in *both*
/// debug and release builds when overflow indicates a fatal internal bug.
pub fn strict_sequence_next(seq: u64) -> u64 {
    seq.strict_add(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_multiplication_demonstrates_release_underallocation_bug() {
        // 0x4000_0001 * 4 = 0x1_0000_0004, which wraps to 4 bytes in u32!
        assert_eq!(wrapped_u32_allocation(0x4000_0001, 4), 4);
    }

    #[test]
    fn checked_allocation_rejects_overflow_and_excessive_requests() {
        assert_eq!(
            checked_allocation_bytes(24, 100, 16, 4096),
            Ok(24 + 100 * 16)
        );
        assert_eq!(
            checked_allocation_bytes(24, u64::MAX, 16, 4096),
            Err(MathError::Overflow)
        );
        assert_eq!(
            checked_allocation_bytes(24, 1_000, 16, 4096),
            Err(MathError::ExceedsCap {
                requested: 16_024,
                max: 4096,
            })
        );
    }

    #[test]
    fn try_from_prevents_silent_as_truncation_and_sign_flip() {
        assert_eq!(parse_non_negative_offset(42), Ok(42));
        assert_eq!(parse_non_negative_offset(-1), Err(MathError::OutOfRange));
        // Contrast with `as`, which silently reinterprets -1 as u64::MAX and truncates u32 -> u16:
        assert_eq!((-1_i64) as u64, u64::MAX);
        assert_eq!((65_537_u32) as u16, 1);
        assert!(u16::try_from(65_537_u32).is_err());
    }

    #[test]
    fn quota_budget_saturates_and_never_underflows() {
        let mut budget = QuotaBudget::new(100);
        assert!(budget.try_spend(60));
        assert_eq!(budget.remaining(), 40);
        assert!(!budget.try_spend(50));
        assert_eq!(budget.remaining(), 40);
        budget.refill(u64::MAX);
        assert_eq!(budget.remaining(), 100);
    }

    #[test]
    #[should_panic]
    fn strict_add_always_panics_on_overflow_even_in_release() {
        let _ = strict_sequence_next(u64::MAX);
    }
}
