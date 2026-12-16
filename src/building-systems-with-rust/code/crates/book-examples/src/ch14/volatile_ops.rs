//! Sections 14.4 & 14.5: Volatile operations and why volatile is not atomic.

#![warn(clippy::undocumented_unsafe_blocks)]

use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

/// A simulated memory-mapped device register block.
///
/// On real embedded hardware (Chapter 27), the pointer to a register block is
/// constructed at a fixed hardware address with `ptr::without_provenance_mut`.
/// Here it lives in ordinary memory so the example runs portably on macOS,
/// Linux, and Windows.
#[repr(C)]
pub struct MockRegisterBlock {
    pub status: u32,
    pub data: u32,
}

/// Reads the `status` register using a volatile load so the compiler cannot
/// cache or elide repeated reads.
///
/// # Safety
///
/// `regs` must be aligned and valid for a volatile read of `status` (either
/// pointing to a live `MockRegisterBlock` allocation or, on embedded hardware,
/// to a valid memory-mapped device register).
pub unsafe fn read_status(regs: *const MockRegisterBlock) -> u32 {
    // SAFETY: The caller guarantees `regs` is aligned and valid for a volatile
    // read of `status`.
    unsafe { ptr::read_volatile(&raw const (*regs).status) }
}

/// Writes the `data` register using a volatile store so the compiler cannot
/// drop or coalesce consecutive writes to a hardware FIFO.
///
/// # Safety
///
/// `regs` must be aligned and valid for a volatile write of `data` (either
/// pointing to a live `MockRegisterBlock` allocation or, on embedded hardware,
/// to a valid memory-mapped device register).
pub unsafe fn write_data(regs: *mut MockRegisterBlock, word: u32) {
    // SAFETY: The caller guarantees `regs` is aligned and valid for a volatile
    // write of `data`.
    unsafe { ptr::write_volatile(&raw mut (*regs).data, word) }
}

/// Overwrites every byte of `secret` with zero using `write_volatile` so the
/// compiler does not eliminate the final wipe as a dead store right before the
/// buffer is dropped.
pub fn scrub_secret(secret: &mut [u8]) {
    for byte in secret.iter_mut() {
        // SAFETY: `byte` is a valid, aligned `&mut u8` inside `secret`.
        unsafe { ptr::write_volatile(byte, 0) };
    }
}

/// Section 14.5 preview: for a cross-thread stop flag, use an atomic type from
/// `std::sync::atomic` (covered in full in Chapter 22) — never `volatile`.
pub fn signal_stop_with_atomic() -> bool {
    let stop = AtomicBool::new(false);
    thread::scope(|s| {
        s.spawn(|| {
            stop.store(true, Ordering::Release);
        });
    });
    stop.load(Ordering::Acquire)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volatile_register_reads_and_writes() {
        let mut regs = MockRegisterBlock { status: 1, data: 0 };
        let regs_ptr = ptr::from_mut(&mut regs);

        // SAFETY: `regs_ptr` points to the live, aligned `regs` struct above.
        assert_eq!(unsafe { read_status(regs_ptr) }, 1);
        // SAFETY: `regs_ptr` points to the live, aligned `regs` struct above.
        unsafe { write_data(regs_ptr, 0xCAFE_BABE) };
        assert_eq!(regs.data, 0xCAFE_BABE);
    }

    #[test]
    fn scrub_secret_zeroes_buffer() {
        let mut key = *b"top-secret-key!!";
        scrub_secret(&mut key);
        assert_eq!(key, [0_u8; 16]);
    }

    #[test]
    fn volatile_on_zst_is_a_noop() {
        let mut unit = ();
        // SAFETY: `()` is zero-sized and `&mut unit` is non-null and aligned.
        unsafe {
            ptr::write_volatile(&mut unit, ());
            let () = ptr::read_volatile(&unit);
        }
    }

    #[test]
    fn atomic_flag_communicates_across_threads_soundly() {
        assert!(signal_stop_with_atomic());
    }
}
