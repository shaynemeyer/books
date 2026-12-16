//! Section 16.1: The role of `libc` and syscalls.
//!
//! Calling a foreign `extern` function (including `libc` wrappers) requires an
//! `unsafe` block (E0133):
//!
//! ```compile_fail,E0133
//! #[cfg(unix)]
//! fn missing_unsafe() -> i32 {
//!     libc::getpid()
//! }
//! #[cfg(not(unix))]
//! fn missing_unsafe() -> i32 {
//!     unsafe extern "C" { fn fake_syscall() -> i32; }
//!     fake_syscall()
//! }
//! ```

use std::io;

/// Converts a C-style syscall return value (`-1` on failure) into `io::Result`.
///
/// Must be called immediately after the syscall so `errno` / `GetLastError`
/// has not been overwritten by any intervening OS call.
pub fn check_syscall(ret: i32) -> io::Result<i32> {
    if ret < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(ret)
    }
}

/// Retries a fallible syscall wrapper whenever it fails with `EINTR`
/// (`io::ErrorKind::Interrupted`).
pub fn retry_eintr<F>(mut op: F) -> io::Result<i32>
where
    F: FnMut() -> io::Result<i32>,
{
    loop {
        match op() {
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            other => return other,
        }
    }
}

/// Returns the current process ID via `libc::getpid()` on Unix, or
/// `std::process::id()` on non-Unix platforms.
pub fn current_pid() -> u32 {
    #[cfg(unix)]
    {
        // SAFETY: `getpid(2)` has no preconditions and cannot fail.
        let pid = unsafe { libc::getpid() };
        u32::try_from(pid).expect("POSIX process IDs are non-negative")
    }
    #[cfg(not(unix))]
    {
        std::process::id()
    }
}

/// Demonstrates raw `libc::open` error conversion via `io::Error::last_os_error()`.
#[cfg(unix)]
pub fn open_missing_file_raw(path: &std::ffi::CStr) -> io::Result<std::os::fd::OwnedFd> {
    use std::os::fd::FromRawFd;
    // SAFETY: `path` is a valid NUL-terminated C string; `open(2)` returns a
    // brand-new file descriptor or `-1` with `errno` set.
    let fd = retry_eintr(|| check_syscall(unsafe { libc::open(path.as_ptr(), libc::O_RDONLY) }))?;
    // SAFETY: `fd` is a valid, freshly opened file descriptor owned exclusively
    // by this function and not shared anywhere else.
    Ok(unsafe { std::os::fd::OwnedFd::from_raw_fd(fd) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_pid_matches_std() {
        assert_eq!(current_pid(), std::process::id());
    }

    #[test]
    fn retry_eintr_retries_until_success() {
        let mut attempts = 0;
        let value = retry_eintr(|| {
            attempts += 1;
            if attempts < 3 {
                Err(io::Error::from(io::ErrorKind::Interrupted))
            } else {
                Ok(42)
            }
        })
        .unwrap();
        assert_eq!(attempts, 3);
        assert_eq!(value, 42);
    }

    #[cfg(unix)]
    #[test]
    fn raw_open_captures_enoent_and_owned_fd_has_niche() {
        use std::mem::size_of;
        use std::os::fd::{AsFd, AsRawFd, OwnedFd};

        let missing = c"/definitely/not/a/real/path/bswr-ch16";
        let err = open_missing_file_raw(missing).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert_eq!(err.raw_os_error(), Some(libc::ENOENT));

        // `OwnedFd` is `#[repr(transparent)]` over a non-`-1` raw fd, enabling
        // the niche optimization for `Option<OwnedFd>`.
        assert_eq!(size_of::<OwnedFd>(), size_of::<i32>());
        assert_eq!(size_of::<Option<OwnedFd>>(), size_of::<OwnedFd>());

        // Borrowing an owned descriptor through `AsFd` enforces I/O safety.
        let dev_null = open_missing_file_raw(c"/dev/null").unwrap();
        let borrowed = dev_null.as_fd();
        assert!(borrowed.as_raw_fd() >= 0);
    }
}
