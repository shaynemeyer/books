//! Signal-safe cooperative shutdown for `kvstore`.
//!
//! On Unix, [`install_signal_handlers`] registers an async-signal-safe
//! `sigaction` handler for `SIGINT` and `SIGTERM` that flips a single
//! `AtomicBool` — never allocating, locking, or calling non-signal-safe APIs
//! inside the signal context. The engine checks [`ShutdownSignal::is_requested`]
//! between record batches and closes its `DataFileGuard` cleanly.

#![warn(clippy::undocumented_unsafe_blocks)]

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Handle for observing or cooperatively requesting a `kvstore` shutdown.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShutdownSignal;

impl ShutdownSignal {
    /// Returns `true` once a termination signal (`SIGINT`/`SIGTERM` on Unix) or
    /// programmatic [`ShutdownSignal::request`] has been observed.
    pub fn is_requested(&self) -> bool {
        SHUTDOWN_REQUESTED.load(Ordering::Relaxed)
    }

    /// Requests cooperative shutdown from application code, tests, or a
    /// platform-specific console handler.
    pub fn request(&self) {
        SHUTDOWN_REQUESTED.store(true, Ordering::Relaxed);
    }

    /// Clears the shutdown flag (useful for tests or restarting an embedded
    /// engine in the same process).
    pub fn reset(&self) {
        SHUTDOWN_REQUESTED.store(false, Ordering::Relaxed);
    }

    /// Repeatedly calls `step()` until `step` returns `Ok(false)` (no more
    /// work) or shutdown is requested, returning the number of completed steps.
    pub fn run_until_shutdown<F>(&self, mut step: F) -> io::Result<usize>
    where
        F: FnMut() -> io::Result<bool>,
    {
        let mut completed = 0;
        while !self.is_requested() {
            if !step()? {
                break;
            }
            completed += 1;
        }
        Ok(completed)
    }
}

#[cfg(unix)]
extern "C" fn handle_termination_signal(_sig: libc::c_int) {
    // Async-signal-safe: a single lock-free atomic store.
    SHUTDOWN_REQUESTED.store(true, Ordering::Relaxed);
}

/// Installs async-signal-safe `SIGINT` and `SIGTERM` handlers on Unix and
/// returns a [`ShutdownSignal`] handle.
///
/// On non-Unix platforms (such as Windows), this resets and returns the
/// cooperative [`ShutdownSignal`] handle without touching POSIX signals.
pub fn install_signal_handlers() -> io::Result<ShutdownSignal> {
    let signal = ShutdownSignal;
    signal.reset();

    #[cfg(unix)]
    {
        install_unix_handler(libc::SIGINT)?;
        install_unix_handler(libc::SIGTERM)?;
    }

    Ok(signal)
}

#[cfg(unix)]
fn install_unix_handler(signum: libc::c_int) -> io::Result<()> {
    // SAFETY: A zeroed `libc::sigaction` has valid representation before we
    // assign `sa_sigaction`, `sa_flags` and initialize `sa_mask`.
    let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
    action.sa_sigaction = handle_termination_signal as *const () as usize;
    // Leave `SA_RESTART` unset so blocking syscalls return `EINTR` promptly
    // when shutdown is requested.
    action.sa_flags = 0;
    // SAFETY: `sigemptyset` initializes `action.sa_mask` in place.
    if unsafe { libc::sigemptyset(&raw mut action.sa_mask) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `action` is fully initialized and `oldact` is null because we
    // do not need the previous handler.
    let rc = unsafe { libc::sigaction(signum, &raw const action, std::ptr::null_mut()) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guard::DataFileGuard;
    use crate::record::{RecordKind, encode_record};
    use crate::sync::SyncMode;
    use std::fs;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    // Process-wide signal flag tests must serialize access to `SHUTDOWN_REQUESTED`.
    static SIGNAL_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn temp_path(label: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kvstore-sig-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn cooperative_shutdown_stops_loop_and_flushes_guard() {
        let _serial = SIGNAL_TEST_LOCK.lock().unwrap();
        let path = temp_path("coop");
        let _ = fs::remove_file(&path);

        let shutdown = ShutdownSignal;
        shutdown.reset();
        let mut guard = DataFileGuard::open_append(&path).unwrap();

        let mut seq = 0_u64;
        let written = shutdown
            .run_until_shutdown(|| {
                seq += 1;
                let key = format!("k{seq}");
                let bytes = encode_record(RecordKind::Put, seq, key.as_bytes(), b"val").unwrap();
                guard.append_bytes(&bytes)?;
                if seq == 3 {
                    // Simulate receiving SIGINT/SIGTERM after the third record.
                    shutdown.request();
                }
                Ok(true)
            })
            .unwrap();

        assert_eq!(written, 3);
        assert!(shutdown.is_requested());
        guard.close_with_sync(SyncMode::Full).unwrap();
        shutdown.reset();

        assert!(!fs::read(&path).unwrap().is_empty());
        fs::remove_file(&path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn unix_sigaction_handler_flips_flag_on_sigusr2() {
        let _serial = SIGNAL_TEST_LOCK.lock().unwrap();
        // Test our `install_unix_handler` helper with `SIGUSR2` and restore
        // the prior action afterward so we never interfere with test runners.
        let mut prev = std::mem::MaybeUninit::<libc::sigaction>::uninit();
        // SAFETY: `prev` is a valid out-pointer to capture the current handler.
        let rc = unsafe { libc::sigaction(libc::SIGUSR2, std::ptr::null(), prev.as_mut_ptr()) };
        assert_eq!(rc, 0);
        // SAFETY: `sigaction` succeeded and initialized `prev`.
        let prev = unsafe { prev.assume_init() };

        let shutdown = ShutdownSignal;
        shutdown.reset();
        install_unix_handler(libc::SIGUSR2).unwrap();
        // SAFETY: `SIGUSR2` now invokes `handle_termination_signal`.
        let rc = unsafe { libc::raise(libc::SIGUSR2) };
        assert_eq!(rc, 0);
        assert!(shutdown.is_requested());

        // SAFETY: Restores the exact handler captured before the test.
        unsafe {
            libc::sigaction(libc::SIGUSR2, &raw const prev, std::ptr::null_mut());
        }
        shutdown.reset();
    }
}
