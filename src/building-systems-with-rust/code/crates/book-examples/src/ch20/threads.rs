//! Section 20.1: Thread Creation and Lifetime Management.

use std::io;
use std::num::NonZeroUsize;
use std::thread;

/// Returns a sensible default worker count from `thread::available_parallelism`,
/// falling back to `1` if the OS query is unavailable.
pub fn default_worker_count() -> usize {
    thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(1)
}

/// Spawns a named OS thread with an explicit stack size and joins it.
pub fn spawn_named_worker(name: &str, stack_bytes: usize, input: Vec<u64>) -> io::Result<u64> {
    let handle = thread::Builder::new()
        .name(name.to_owned())
        .stack_size(stack_bytes)
        .spawn(move || input.into_iter().sum())?;

    Ok(handle.join().expect("worker should not panic"))
}

/// Joins a thread that panics and extracts its string message without crashing
/// the calling thread.
pub fn catch_thread_panic(message: &'static str) -> String {
    let handle = thread::spawn(move || -> u64 {
        panic!("{message}");
    });

    match handle.join() {
        Ok(_) => unreachable!("worker always panics"),
        Err(payload) => {
            if let Some(s) = payload.downcast_ref::<&str>() {
                (*s).to_owned()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                String::from("<non-string panic payload>")
            }
        }
    }
}

/// A `thread::spawn` closure that borrows a local without `move` fails to compile.
///
/// ```compile_fail,E0373
/// use std::thread;
///
/// let label = String::from("worker-1");
/// let handle = thread::spawn(|| {
///     println!("{label}");
/// });
/// handle.join().unwrap();
/// ```
pub fn _doc_spawn_without_move() {}

/// Even with `move`, capturing a non-`'static` reference fails `thread::spawn`'s
/// `F: 'static` bound.
///
/// ```compile_fail,E0597
/// use std::thread;
///
/// let label = String::from("worker-1");
/// let borrowed: &str = &label;
/// let handle = thread::spawn(move || {
///     println!("{borrowed}");
/// });
/// handle.join().unwrap();
/// ```
pub fn _doc_spawn_non_static_ref() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn available_parallelism_is_at_least_one() {
        assert!(default_worker_count() >= 1);
    }

    #[test]
    fn named_worker_computes_sum() {
        let sum = spawn_named_worker("ch20-sum", 512 * 1024, vec![10, 20, 30, 40]).unwrap();
        assert_eq!(sum, 100);
    }

    #[test]
    fn panicking_worker_is_contained_by_join() {
        let msg = catch_thread_panic("corrupt header at offset 64");
        assert_eq!(msg, "corrupt header at offset 64");
    }
}
