//! Platform-specific code from section 3.6, with one file for each platform.

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::null_device;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::null_device;

#[cfg(not(any(unix, windows)))]
compile_error!("this example supports only Unix and Windows");

/// The characters that usually end a line in a text file.
pub const LINE_ENDING: &str = cfg_select! {
    windows => "\r\n",
    _ => "\n",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_ending_matches_the_platform() {
        let expected = if cfg!(windows) { "\r\n" } else { "\n" };
        assert_eq!(LINE_ENDING, expected);
    }

    #[test]
    fn null_device_matches_the_platform() {
        let expected = if cfg!(windows) { "NUL" } else { "/dev/null" };
        assert_eq!(null_device(), expected);
    }
}
