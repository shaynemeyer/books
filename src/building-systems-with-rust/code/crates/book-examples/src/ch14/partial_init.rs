//! Section 14.3: Partial initialization and panic-safe cleanup.

#![warn(clippy::undocumented_unsafe_blocks)]

use std::mem::{self, MaybeUninit};

/// A small drop guard that cleans up the initialized prefix `0..initialized`
/// of a `[MaybeUninit<T>; N]` if initialization fails or unwinds.
struct InitGuard<'a, T, const N: usize> {
    slots: &'a mut [MaybeUninit<T>; N],
    initialized: usize,
}

impl<T, const N: usize> Drop for InitGuard<'_, T, N> {
    fn drop(&mut self) {
        // SAFETY: `self.initialized` only increments right after writing
        // `self.slots[self.initialized]`, so `0..self.initialized` are all
        // initialized and have not been dropped yet.
        unsafe {
            self.slots[..self.initialized].assume_init_drop();
        }
    }
}

/// Initializes an array `[T; N]` element by element, returning `Err` on the
/// first failure and dropping every already-initialized element on both `Err`
/// and panic unwinding.
pub fn try_init_array<T, E, const N: usize>(
    mut make: impl FnMut(usize) -> Result<T, E>,
) -> Result<[T; N], E> {
    let mut slots: [MaybeUninit<T>; N] = [const { MaybeUninit::uninit() }; N];
    let mut guard = InitGuard {
        slots: &mut slots,
        initialized: 0,
    };

    for i in 0..N {
        let value = make(i)?;
        guard.slots[i].write(value);
        guard.initialized += 1;
    }

    // Disarm the guard without running its `Drop`, since we are transferring
    // ownership of all `N` initialized elements to the caller.
    mem::forget(guard);

    // SAFETY: All `N` elements were initialized above, `slots` is no longer
    // borrowed by `guard`, and `[MaybeUninit<T>; N]` has the same layout as
    // `[T; N]`. `transmute_copy` works with a generic const `N` where
    // `mem::transmute` cannot prove the sizes match generically.
    let result = unsafe { mem::transmute_copy::<[MaybeUninit<T>; N], [T; N]>(&slots) };
    // `slots` is `[MaybeUninit<T>; N]`, whose drop is a no-op, so `result` now
    // owns the `N` values exclusively (no double drop).
    Ok(result)
}

/// A small struct initialized field by field with `&raw mut` and `ptr::write`.
#[derive(Debug, PartialEq, Eq)]
pub struct RecordMeta {
    pub name: String,
    pub tags: Vec<u8>,
}

/// Demonstrates field-by-field initialization of a struct inside `MaybeUninit`,
/// guarding the first field against a panic while initializing the second.
pub fn init_record_meta(name: &str, tags: &[u8]) -> RecordMeta {
    // Build the owned fields before committing them into uninit storage, or
    // guard partial fields explicitly if construction can panic.
    let mut slot = MaybeUninit::<RecordMeta>::uninit();
    let ptr = slot.as_mut_ptr();

    let owned_name = name.to_owned();
    let owned_tags = tags.to_vec();

    // SAFETY: `ptr` points to live, aligned storage for `RecordMeta`. Using
    // `&raw mut` creates field pointers without ever forming a reference to
    // uninitialized memory, and `ptr::write` overwrites without dropping old
    // garbage. Both fields are written before `assume_init`, and padding bytes
    // (if any) do not need initialization.
    unsafe {
        (&raw mut (*ptr).name).write(owned_name);
        (&raw mut (*ptr).tags).write(owned_tags);
        slot.assume_init()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::panic::{self, AssertUnwindSafe};
    use std::rc::Rc;

    struct DropProbe {
        id: usize,
        drops: Rc<Cell<usize>>,
    }

    impl Drop for DropProbe {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }

    #[test]
    fn try_init_array_succeeds_and_drops_all_at_end() {
        let drops = Rc::new(Cell::new(0));
        {
            let arr: [DropProbe; 4] = try_init_array(|i| {
                Ok::<_, &str>(DropProbe {
                    id: i,
                    drops: Rc::clone(&drops),
                })
            })
            .unwrap();
            assert_eq!(arr.iter().map(|p| p.id).collect::<Vec<_>>(), [0, 1, 2, 3]);
            assert_eq!(drops.get(), 0);
        }
        assert_eq!(drops.get(), 4);
    }

    #[test]
    fn try_init_array_drops_initialized_prefix_on_error() {
        let drops = Rc::new(Cell::new(0));
        let res: Result<[DropProbe; 4], &str> = try_init_array(|i| {
            if i == 2 {
                Err("failed on element 2")
            } else {
                Ok(DropProbe {
                    id: i,
                    drops: Rc::clone(&drops),
                })
            }
        });
        assert!(res.is_err());
        assert_eq!(drops.get(), 2);
    }

    #[test]
    fn try_init_array_drops_initialized_prefix_on_panic() {
        let drops = Rc::new(Cell::new(0));
        let caught = panic::catch_unwind(AssertUnwindSafe(|| {
            let _: Result<[DropProbe; 4], ()> = try_init_array(|i| {
                assert!(i != 2, "simulated panic on element 2");
                Ok(DropProbe {
                    id: i,
                    drops: Rc::clone(&drops),
                })
            });
        }));
        assert!(caught.is_err());
        assert_eq!(drops.get(), 2);
    }

    #[test]
    fn field_by_field_struct_init() {
        let meta = init_record_meta("wal-0001", &[1, 2, 3]);
        assert_eq!(
            meta,
            RecordMeta {
                name: "wal-0001".to_owned(),
                tags: vec![1, 2, 3],
            }
        );
    }
}
