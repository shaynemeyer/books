//! Section 12.2: Heap allocation and the global allocator.

use std::collections::TryReserveError;

/// Makes a 16 MiB buffer on the heap without building it on the stack first.
pub fn large_buffer() -> Box<[u8]> {
    vec![0_u8; 16 * 1024 * 1024].into_boxed_slice()
}

/// Asks for room for `additional` more bytes, and reports failure as a value.
pub fn reserve(additional: usize) -> Result<Vec<u8>, TryReserveError> {
    let mut buffer = Vec::new();
    buffer.try_reserve(additional)?;
    Ok(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_buffer_fits_on_a_small_stack() {
        let buffer = std::thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(large_buffer)
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(buffer.len(), 16 * 1024 * 1024);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn too_much_memory_is_an_error() {
        let error = reserve(1 << 62).unwrap_err();
        assert!(format!("{error:?}").contains("AllocError"), "{error:?}");
    }

    #[test]
    fn an_impossible_size_is_an_error() {
        let error = reserve(usize::MAX).unwrap_err();
        assert!(
            format!("{error:?}").contains("CapacityOverflow"),
            "{error:?}"
        );
    }

    #[test]
    #[should_panic(expected = "capacity overflow")]
    fn an_impossible_capacity_panics() {
        let _sizes: Vec<u64> = Vec::with_capacity(usize::MAX / 4);
    }
}
