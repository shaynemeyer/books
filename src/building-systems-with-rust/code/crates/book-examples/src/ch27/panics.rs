//! Section 27.4: Panic strategies in `no_std` — avoiding panic branches and
//! persisting panic diagnostics in a fixed RAM slot.
//!
//! A `#[panic_handler]` function must diverge (`-> !`); returning `()` fails to
//! compile:
//!
//! ```compile_fail,E0308
//! #![no_std]
//! use core::panic::PanicInfo;
//!
//! #[panic_handler]
//! fn bad_panic(_info: &PanicInfo) {}
//! ```

use core::fmt::{self, Write as _};

/// Sums up to `count` leading bytes without any panic-capable indexing branch.
///
/// Using `.iter().take(count)` lets LLVM omit bounds-check panics completely.
pub fn sum_prefix_panic_free(bytes: &[u8], count: usize) -> u32 {
    let mut total = 0_u32;
    for &b in bytes.iter().take(count) {
        total = total.wrapping_add(u32::from(b));
    }
    total
}

/// Reads a big-endian `u16` at byte offset `offset` without panicking.
pub fn read_be_u16_checked(bytes: &[u8], offset: usize) -> Option<u16> {
    let hi = *bytes.get(offset)?;
    let lo = *bytes.get(offset.checked_add(1)?)?;
    Some(u16::from_be_bytes([hi, lo]))
}

const MAGIC_VALID: u32 = 0x5041_4E49; // "PANI"

/// A fixed-size diagnostic slot modeled on `panic-persist`: a `#[panic_handler]`
/// writes the panic location and message into retained RAM with zero allocation,
/// then triggers a soft reset so the bootloader can report it after reboot.
#[repr(C)]
pub struct PanicSlot<const N: usize> {
    magic: u32,
    len: u16,
    message: [u8; N],
}

impl<const N: usize> PanicSlot<N> {
    /// Creates an empty panic slot (valid in `.uninit` or `.bss`).
    pub const fn new() -> Self {
        Self {
            magic: 0,
            len: 0,
            message: [0; N],
        }
    }

    /// Records a formatted panic message, truncating cleanly if it exceeds `N`
    /// bytes rather than failing or panicking recursively.
    pub fn record(&mut self, args: fmt::Arguments<'_>) {
        self.magic = 0;
        self.len = 0;
        let _ = self.write_fmt(args);
        self.magic = MAGIC_VALID;
    }

    /// Reads back the persisted message after reboot, if the magic tag is valid.
    pub fn take_message(&mut self) -> Option<&str> {
        if self.magic != MAGIC_VALID {
            return None;
        }
        self.magic = 0;
        let used = usize::from(self.len).min(N);
        core::str::from_utf8(&self.message[..used]).ok()
    }
}

impl<const N: usize> Default for PanicSlot<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> fmt::Write for PanicSlot<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut cursor = usize::from(self.len);
        for ch in s.chars() {
            let mut tmp = [0_u8; 4];
            let encoded = ch.encode_utf8(&mut tmp).as_bytes();
            if cursor + encoded.len() > N {
                break;
            }
            self.message[cursor..cursor + encoded.len()].copy_from_slice(encoded);
            cursor += encoded.len();
        }
        self.len = cursor as u16;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_free_helpers_handle_out_of_bounds_without_panicking() {
        let data = [10_u8, 20, 30];
        assert_eq!(sum_prefix_panic_free(&data, 2), 30);
        assert_eq!(sum_prefix_panic_free(&data, 100), 60);
        assert_eq!(read_be_u16_checked(&data, 0), Some(0x0A14));
        assert_eq!(read_be_u16_checked(&data, 2), None);
        assert_eq!(read_be_u16_checked(&data, usize::MAX), None);
    }

    #[test]
    fn panic_slot_persists_and_truncates_utf8_cleanly() {
        let mut slot = PanicSlot::<24>::new();
        assert_eq!(slot.take_message(), None);

        slot.record(format_args!("uart.rs:42: tx overflow {}", 99));
        let recovered = slot.take_message().unwrap();
        assert_eq!(recovered, "uart.rs:42: tx overflow ");
        // Second read after clearing magic returns None.
        assert_eq!(slot.take_message(), None);
    }
}
