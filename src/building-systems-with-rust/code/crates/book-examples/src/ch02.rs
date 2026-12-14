//! Chapter 2: The Rust Toolchain and Build System.
//!
//! The type checker rejects text where a number is expected:
//!
//! ```compile_fail,E0308
//! let count: u32 = "three";
//! ```
//!
//! The borrow checker rejects using a value after it has moved:
//!
//! ```compile_fail,E0382
//! let name = String::from("log");
//! let moved = name;
//! println!("{name} {moved}");
//! ```

/// Doubles a number. Small enough to follow through every stage of the compiler.
#[inline(never)]
pub fn double(n: u32) -> u32 {
    n * 2
}

/// Names the environment variable that holds the user's home folder.
#[cfg(unix)]
pub fn home_variable() -> &'static str {
    "HOME"
}

/// Names the environment variable that holds the user's home folder.
#[cfg(windows)]
pub fn home_variable() -> &'static str {
    "USERPROFILE"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles() {
        assert_eq!(double(21), 42);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "attempt to multiply with overflow")]
    fn overflow_panics_in_a_dev_build() {
        double(u32::MAX);
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn overflow_wraps_in_a_release_build() {
        assert_eq!(double(u32::MAX), u32::MAX - 1);
    }

    #[test]
    fn home_variable_is_set() {
        assert!(std::env::var_os(home_variable()).is_some());
    }
}
