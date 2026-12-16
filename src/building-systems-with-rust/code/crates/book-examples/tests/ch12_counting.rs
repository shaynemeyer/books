//! Section 12.2: a global allocator that counts the requests of the current thread.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::rc::Rc;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    static GROWTHS: Cell<usize> = const { Cell::new(0) };
}

fn add_one(counter: &'static std::thread::LocalKey<Cell<usize>>) {
    let _ = counter.try_with(|n| n.set(n.get() + 1));
}

/// Passes every request on to the system allocator, and counts them.
struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        add_one(&ALLOCATIONS);
        unsafe { System.alloc(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        add_one(&GROWTHS);
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Runs `work`, and returns how many allocations and growths it asked for.
fn count(work: impl FnOnce()) -> (usize, usize) {
    let allocations = ALLOCATIONS.with(Cell::get);
    let growths = GROWTHS.with(Cell::get);
    work();
    (
        ALLOCATIONS.with(Cell::get) - allocations,
        GROWTHS.with(Cell::get) - growths,
    )
}

fn push_all(mut sizes: Vec<u32>) {
    for n in 0..1000 {
        sizes.push(n);
    }
}

#[test]
fn a_box_and_a_string_allocate_once() {
    assert_eq!(count(|| drop(Box::new(4096_u64))), (1, 0));
    assert_eq!(count(|| drop(String::from("error: disk full"))), (1, 0));
}

#[test]
fn pushing_grows_the_list_and_reserving_does_not() {
    assert_eq!(count(|| push_all(Vec::new())), (1, 8));
    assert_eq!(count(|| push_all(Vec::with_capacity(1000))), (1, 0));
}

#[test]
fn a_number_does_not_allocate() {
    assert_eq!(
        count(|| {
            std::hint::black_box(4096_u64);
        }),
        (0, 0)
    );
}

#[test]
fn rc_str_uses_one_allocation_while_rc_string_uses_two() {
    assert_eq!(
        count(|| {
            let shared: Rc<String> = Rc::new(String::from("hello"));
            std::hint::black_box(&shared);
        }),
        (2, 0)
    );
    assert_eq!(
        count(|| {
            let shared: Rc<str> = Rc::from("hello");
            std::hint::black_box(&shared);
        }),
        (1, 0)
    );
}
