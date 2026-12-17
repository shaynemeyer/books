//! Lock-free atomic progress counters and cooperative cancellation for Project C (`diskmap`).
//!
//! Uses `Ordering::Relaxed` for independent monotonic telemetry counters
//! (`dirs_scanned`, `files_scanned`, `bytes_scanned`, `errors`) and
//! `Ordering::Release` / `Ordering::Acquire` on `cancelled` so workers and
//! hashers can check cancellation in nanoseconds with zero lock contention.

#![forbid(unsafe_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Point-in-time snapshot of a running or completed `diskmap` scan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProgressSnapshot {
    pub dirs_scanned: u64,
    pub files_scanned: u64,
    pub bytes_scanned: u64,
    pub errors: u64,
    pub cancelled: bool,
}

/// Shared lock-free control block for live scan telemetry and instant cancellation.
#[derive(Debug, Default)]
pub struct ScanControl {
    cancelled: Arc<AtomicBool>,
    dirs_scanned: AtomicU64,
    files_scanned: AtomicU64,
    bytes_scanned: AtomicU64,
    errors: AtomicU64,
}

impl ScanControl {
    pub fn new() -> Self {
        Self::default()
    }

    /// Uses the caller's flag, so one flag can stop this scan along with other work.
    pub fn with_cancel_flag(cancelled: Arc<AtomicBool>) -> Self {
        Self {
            cancelled,
            ..Self::default()
        }
    }

    /// Requests cooperative cancellation from any thread (for example, UI quit or Ctrl+C).
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// Returns `true` once cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    /// Records one completed directory (independent counter: `Ordering::Relaxed`).
    pub fn record_dir(&self) {
        self.dirs_scanned.fetch_add(1, Ordering::Relaxed);
    }

    /// Records one inspected regular file and its logical byte length.
    pub fn record_file(&self, logical_bytes: u64) {
        self.files_scanned.fetch_add(1, Ordering::Relaxed);
        self.bytes_scanned
            .fetch_add(logical_bytes, Ordering::Relaxed);
    }

    /// Records one filesystem error encountered during scanning.
    pub fn record_error(&self) {
        self.errors.fetch_add(1, Ordering::Relaxed);
    }

    /// Reads all live telemetry fields without acquiring any mutex.
    pub fn snapshot(&self) -> ProgressSnapshot {
        ProgressSnapshot {
            dirs_scanned: self.dirs_scanned.load(Ordering::Relaxed),
            files_scanned: self.files_scanned.load(Ordering::Relaxed),
            bytes_scanned: self.bytes_scanned.load(Ordering::Relaxed),
            errors: self.errors.load(Ordering::Relaxed),
            cancelled: self.is_cancelled(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn scan_control_aggregates_concurrent_counters_and_cancellation() {
        let control = ScanControl::new();
        assert!(!control.is_cancelled());

        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..250 {
                        control.record_file(1_024);
                    }
                    control.record_dir();
                });
            }
        });

        let snap = control.snapshot();
        assert_eq!(snap.dirs_scanned, 4);
        assert_eq!(snap.files_scanned, 1_000);
        assert_eq!(snap.bytes_scanned, 1_024_000);
        assert_eq!(snap.errors, 0);
        assert!(!snap.cancelled);

        control.cancel();
        assert!(control.is_cancelled());
        assert!(control.snapshot().cancelled);
    }

    #[test]
    fn a_shared_flag_stops_the_scan_from_outside() {
        let flag = Arc::new(AtomicBool::new(false));
        let control = ScanControl::with_cancel_flag(Arc::clone(&flag));
        assert!(!control.is_cancelled());
        flag.store(true, Ordering::Release);
        assert!(control.is_cancelled());
    }
}
