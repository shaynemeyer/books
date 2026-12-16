//! Section 16.5: Signals and interrupt handling.
//!
//! Demonstrates async-signal-safe flag delivery on Unix using `libc::sigaction`
//! and `AtomicBool` (with an RAII restore guard so tests leave the process
//! signal table clean), plus a portable cooperative flag on non-Unix targets.

use std::sync::atomic::{AtomicBool, Ordering};

static DEMO_SIGNAL_RECEIVED: AtomicBool = AtomicBool::new(false);

/// Returns whether the demo signal flag has been set.
pub fn signal_received() -> bool {
    DEMO_SIGNAL_RECEIVED.load(Ordering::Relaxed)
}

/// Resets the demo signal flag.
pub fn clear_signal_flag() {
    DEMO_SIGNAL_RECEIVED.store(false, Ordering::Relaxed);
}

#[cfg(unix)]
extern "C" fn handle_demo_signal(_sig: libc::c_int) {
    // Async-signal-safe: a single atomic store does not allocate, lock a
    // mutex, format strings, or unwind.
    DEMO_SIGNAL_RECEIVED.store(true, Ordering::Relaxed);
}

/// RAII guard that restores the previous `sigaction` handler when dropped.
#[cfg(unix)]
pub struct SignalGuard {
    signal: libc::c_int,
    previous: libc::sigaction,
}

#[cfg(unix)]
impl SignalGuard {
    /// Installs `handle_demo_signal` for `signal` and saves the prior handler.
    pub fn install(signal: libc::c_int) -> std::io::Result<Self> {
        use std::mem::MaybeUninit;

        // SAFETY: Zeroing `sigaction` produces a valid C struct layout before
        // we initialize `sa_sigaction`, `sa_flags` and `sa_mask`.
        let mut new_action: libc::sigaction = unsafe { std::mem::zeroed() };
        new_action.sa_sigaction = handle_demo_signal as *const () as usize;
        new_action.sa_flags = 0;
        // SAFETY: `sigemptyset` initializes `sa_mask` in place.
        if unsafe { libc::sigemptyset(&raw mut new_action.sa_mask) } != 0 {
            return Err(std::io::Error::last_os_error());
        }

        let mut old_action = MaybeUninit::<libc::sigaction>::uninit();
        // SAFETY: `new_action` is initialized and `old_action` is a valid out-pointer.
        let rc = unsafe { libc::sigaction(signal, &raw const new_action, old_action.as_mut_ptr()) };
        if rc != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: `sigaction` returned `0`, so `old_action` was initialized by the OS.
        let previous = unsafe { old_action.assume_init() };
        Ok(Self { signal, previous })
    }
}

#[cfg(unix)]
impl Drop for SignalGuard {
    fn drop(&mut self) {
        // SAFETY: Restores the exact `sigaction` previously saved by the OS.
        unsafe {
            libc::sigaction(self.signal, &raw const self.previous, std::ptr::null_mut());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn sigusr1_sets_atomic_flag_and_restores_handler() {
        clear_signal_flag();
        let _guard = SignalGuard::install(libc::SIGUSR1).unwrap();
        assert!(!signal_received());

        // SAFETY: `SIGUSR1` is handled by `handle_demo_signal` for the lifetime of `_guard`.
        let rc = unsafe { libc::raise(libc::SIGUSR1) };
        assert_eq!(rc, 0);
        assert!(signal_received());
    }

    #[cfg(not(unix))]
    #[test]
    fn cooperative_flag_toggles_portably() {
        clear_signal_flag();
        assert!(!signal_received());
        DEMO_SIGNAL_RECEIVED.store(true, Ordering::Relaxed);
        assert!(signal_received());
        clear_signal_flag();
    }
}
