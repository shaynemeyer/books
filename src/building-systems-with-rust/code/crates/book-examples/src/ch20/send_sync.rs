//! Section 20.3: Send and Sync Traits.

use std::marker::PhantomData;

/// Compile-time check that `T` is `Send`.
pub const fn assert_send<T: Send>() {}

/// Compile-time check that `T` is `Sync`.
pub const fn assert_sync<T: Sync>() {}

/// A token intentionally bound to its creating thread using `PhantomData<*const ()>`
/// (neither `Send` nor `Sync` without needing unstable negative trait impls).
#[derive(Debug)]
pub struct ThreadBoundToken {
    id: u64,
    _not_send_or_sync: PhantomData<*const ()>,
}

impl ThreadBoundToken {
    pub const fn new(id: u64) -> Self {
        Self {
            id,
            _not_send_or_sync: PhantomData,
        }
    }

    pub const fn id(&self) -> u64 {
        self.id
    }
}

/// An immutable raw-pointer handle to `'static` read-only bytes.
///
/// Raw pointers opt out of `Send` and `Sync` by default; here we uphold the
/// safety contract because the backing data is `'static` and never mutated.
#[derive(Debug, Clone, Copy)]
pub struct StaticReadOnlyView {
    ptr: *const u8,
    len: usize,
}

impl StaticReadOnlyView {
    pub const fn from_static(bytes: &'static [u8]) -> Self {
        Self {
            ptr: bytes.as_ptr(),
            len: bytes.len(),
        }
    }

    pub fn as_slice(&self) -> &'static [u8] {
        // SAFETY: `ptr` and `len` were constructed exclusively from a valid
        // `&'static [u8]`, so the memory remains valid and immutable forever.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

// SAFETY: `StaticReadOnlyView` points only to immutable `'static` bytes and
// exposes no mutation, so transferring it to another thread is sound.
unsafe impl Send for StaticReadOnlyView {}

// SAFETY: Sharing `&StaticReadOnlyView` across threads only allows concurrent
// immutable reads of `'static` bytes, which cannot data-race.
unsafe impl Sync for StaticReadOnlyView {}

/// `Rc<T>` is neither `Send` nor `Sync` because its reference count is non-atomic.
///
/// ```compile_fail,E0277
/// use std::rc::Rc;
/// use std::thread;
///
/// let shared = Rc::new(String::from("nope"));
/// thread::spawn(move || {
///     println!("{shared}");
/// });
/// ```
pub fn _doc_rc_is_not_send() {}

/// `RefCell<T>` is `Send` (when `T: Send`) but `!Sync` because its borrow counter
/// is non-atomic.
///
/// ```compile_fail,E0277
/// use std::cell::RefCell;
/// use std::thread;
///
/// let cell = RefCell::new(vec![1_u32, 2, 3]);
/// thread::scope(|s| {
///     s.spawn(|| {
///         println!("{:?}", cell.borrow());
///     });
/// });
/// ```
pub fn _doc_refcell_is_not_sync() {}

/// `Arc<T>` requires `T: Send + Sync` to be `Send`, so `Arc<Cell<u32>>` cannot
/// cross thread boundaries.
///
/// ```compile_fail,E0277
/// use std::cell::Cell;
/// use std::sync::Arc;
/// use std::thread;
///
/// let counter = Arc::new(Cell::new(0_u32));
/// thread::spawn(move || {
///     counter.set(1);
/// });
/// ```
pub fn _doc_arc_cell_is_not_send() {}

/// `MutexGuard<'_, T>` is explicitly `!Send` because OS mutexes must be unlocked
/// by the same thread that locked them.
///
/// ```compile_fail,E0277
/// use std::sync::Mutex;
/// use std::thread;
///
/// let lock = Mutex::new(42_u32);
/// let guard = lock.lock().unwrap();
/// thread::scope(|s| {
///     s.spawn(move || {
///         println!("{}", *guard);
///     });
/// });
/// ```
pub fn _doc_mutex_guard_is_not_send() {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::{Arc, Mutex, RwLock};
    use std::thread;

    #[test]
    fn send_and_sync_compile_time_matrix() {
        assert_send::<String>();
        assert_sync::<String>();
        assert_send::<Cell<u32>>();
        // Mutex<T> is Sync whenever T: Send, even if T is !Sync (like Cell<u32>)!
        assert_sync::<Mutex<Cell<u32>>>();
        assert_send::<Arc<Mutex<Cell<u32>>>>();
        assert_sync::<RwLock<Vec<u8>>>();
        assert_send::<StaticReadOnlyView>();
        assert_sync::<StaticReadOnlyView>();
    }

    #[test]
    fn static_view_crosses_threads_safely() {
        let view = StaticReadOnlyView::from_static(b"diskmap");
        let len = thread::spawn(move || view.as_slice().len()).join().unwrap();
        assert_eq!(len, 7);
    }

    #[test]
    fn thread_bound_token_works_on_creating_thread() {
        let token = ThreadBoundToken::new(7);
        assert_eq!(token.id(), 7);
    }
}
