//! Section 12.1: Stack allocation and call frames.

use std::hint::black_box;
use std::ptr;

/// The address of a value, as a number.
pub fn address<T>(value: &T) -> usize {
    ptr::from_ref(value).addr()
}

/// Returns the address of a local variable in this function's own frame.
#[inline(never)]
pub fn local_address() -> usize {
    let local = 0_u64;
    address(black_box(&local))
}

/// Calls itself `levels` more times, and returns the address of the deepest buffer.
pub fn descend(levels: u32) -> usize {
    let buffer = [0_u8; 1024];
    let here = address(&buffer);
    let deepest = if levels == 0 {
        here
    } else {
        descend(levels - 1)
    };
    black_box(&buffer);
    deepest
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn a_called_function_has_its_frame_below_its_caller() {
        let local = 0_u64;
        let here = address(black_box(&local));
        assert!(local_address() < here);
    }

    #[test]
    fn the_next_call_uses_the_same_place() {
        let first = local_address();
        let second = local_address();
        assert_eq!(first, second);
    }

    #[test]
    fn each_call_takes_at_least_its_buffer() {
        let per_call = (descend(0) - descend(100)) / 100;
        assert!(per_call >= 1024, "{per_call} bytes per call");
    }

    #[test]
    fn a_bigger_stack_fits_more_calls() {
        let worker = thread::Builder::new().stack_size(4 * 1024 * 1024);
        let deepest = worker.spawn(|| descend(2000)).unwrap().join().unwrap();
        assert!(deepest > 0);
    }
}
