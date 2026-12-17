//! Section 24.4: Backpressure and flow control.

use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Bounds concurrent in-flight operations with either wait-based backpressure
/// or immediate load shedding.
#[derive(Clone)]
pub struct ConcurrencyGate {
    semaphore: Arc<Semaphore>,
}

impl ConcurrencyGate {
    pub fn new(max_in_flight: usize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_in_flight.max(1))),
        }
    }

    /// Backpressure: suspends the caller until a concurrency permit is available.
    pub async fn acquire_wait(&self) -> Result<OwnedSemaphorePermit, &'static str> {
        Arc::clone(&self.semaphore)
            .acquire_owned()
            .await
            .map_err(|_| "gate closed")
    }

    /// Load shedding: returns `None` immediately when all permits are in use.
    pub fn try_acquire_shed(&self) -> Option<OwnedSemaphorePermit> {
        Arc::clone(&self.semaphore).try_acquire_owned().ok()
    }

    pub fn available(&self) -> usize {
        self.semaphore.available_permits()
    }
}

/// Deterministic integer token-bucket rate limiter (microsecond clock input).
///
/// Accepts `now_us` explicitly so callers can supply monotonic wall time in
/// production and deterministic synthetic timestamps in unit tests.
pub struct TokenBucket {
    capacity: u64,
    tokens: u64,
    refill_per_sec: u64,
    last_refill_us: u64,
}

impl TokenBucket {
    pub fn new(capacity: u64, refill_per_sec: u64, start_us: u64) -> Self {
        Self {
            capacity,
            tokens: capacity,
            refill_per_sec,
            last_refill_us: start_us,
        }
    }

    /// Attempts to consume `cost` tokens at timestamp `now_us` (microseconds).
    pub fn try_take(&mut self, cost: u64, now_us: u64) -> bool {
        let elapsed_us = now_us.saturating_sub(self.last_refill_us);
        let added = elapsed_us.saturating_mul(self.refill_per_sec) / 1_000_000;
        if added > 0 {
            self.tokens = self.tokens.saturating_add(added).min(self.capacity);
            let consumed_us = (added * 1_000_000) / self.refill_per_sec.max(1);
            self.last_refill_us = self.last_refill_us.saturating_add(consumed_us);
        }

        if self.tokens >= cost {
            self.tokens -= cost;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn semaphore_gate_supports_load_shedding_and_backpressure() {
        let gate = ConcurrencyGate::new(2);
        let p1 = gate.try_acquire_shed().unwrap();
        let p2 = gate.try_acquire_shed().unwrap();
        // Saturated -> immediate load shed returns None.
        assert!(gate.try_acquire_shed().is_none());

        // Dropping p1 frees a slot for a waiting caller.
        drop(p1);
        let p3 = gate.acquire_wait().await.unwrap();
        assert_eq!(gate.available(), 0);
        drop((p2, p3));
        assert_eq!(gate.available(), 2);
    }

    #[test]
    fn token_bucket_paces_bursts_and_refills_over_time() {
        // Capacity 3 tokens, refill 10 tokens/sec (1 token every 100,000 us).
        let mut bucket = TokenBucket::new(3, 10, 0);
        assert!(bucket.try_take(1, 0));
        assert!(bucket.try_take(1, 0));
        assert!(bucket.try_take(1, 0));
        // Burst exhausted at t = 0.
        assert!(!bucket.try_take(1, 0));
        // Still too early at 50 ms.
        assert!(!bucket.try_take(1, 50_000));
        // At 100 ms, 1 token has refilled.
        assert!(bucket.try_take(1, 100_000));
        assert!(!bucket.try_take(1, 100_000));
    }
}
