//! Section 16.3: Processes and subprocess management.
//!
//! Scheduling a `pre_exec` hook on Unix requires `unsafe` because it runs
//! between `fork` and `exec` in a multithreaded address space (E0133):
//!
//! ```compile_fail,E0133
//! #[cfg(unix)]
//! fn missing_unsafe_pre_exec() {
//!     use std::os::unix::process::CommandExt;
//!     use std::process::Command;
//!
//!     let mut cmd = Command::new("/bin/true");
//!     cmd.pre_exec(|| Ok(()));
//! }
//! #[cfg(not(unix))]
//! fn missing_unsafe_pre_exec() {
//!     unsafe fn pre_exec_stub() {}
//!     pre_exec_stub();
//! }
//! ```

use std::io;
#[cfg(unix)]
use std::process::Output;
use std::process::{Command, Stdio};

/// Runs `rustc --version` with captured output and returns its trimmed line.
pub fn rustc_version_line() -> io::Result<String> {
    let output = Command::new("rustc")
        .arg("--version")
        .stdin(Stdio::null())
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "rustc exited with status {}",
            output.status
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Pipes `input` into a child process's stdin, closes stdin so the child sees
/// EOF, and collects stdout/stderr via `wait_with_output` (which also reaps
/// the child process so no zombie remains).
#[cfg(unix)]
pub fn pipe_through_cat(input: &[u8]) -> io::Result<Output> {
    use std::io::Write;

    let mut child = Command::new("/bin/cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input)?;
        // Dropping `stdin` closes the write end of the pipe so `cat` sees EOF.
    }

    child.wait_with_output()
}

/// Spawns a child that terminates itself with `SIGTERM` and inspects its signal
/// through `ExitStatusExt::signal()`.
#[cfg(unix)]
pub fn child_killed_by_sigterm() -> io::Result<Option<i32>> {
    use std::os::unix::process::ExitStatusExt;

    let status = Command::new("/bin/sh")
        .args(["-c", "kill -TERM $$"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;

    assert_eq!(status.code(), None);
    Ok(status.signal())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawns_rustc_and_reads_stdout() {
        let line = rustc_version_line().unwrap();
        assert!(line.starts_with("rustc "), "unexpected output: {line}");
    }

    #[cfg(unix)]
    #[test]
    fn pipes_bytes_and_reaps_child_cleanly() {
        let out = pipe_through_cat(b"hello through pipe\n").unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, b"hello through pipe\n");
    }

    #[cfg(unix)]
    #[test]
    fn detects_signal_terminated_child() {
        let sig = child_killed_by_sigterm().unwrap();
        assert_eq!(sig, Some(libc::SIGTERM));
    }
}
