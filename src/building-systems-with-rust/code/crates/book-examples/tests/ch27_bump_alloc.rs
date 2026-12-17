//! Section 27.3: installing our `no_std`-compatible `BumpArena` as the
//! process-wide `#[global_allocator]` and exercising `alloc` collections on it.

use std::collections::BTreeMap;

use book_examples::ch27::allocator::BumpArena;

// 4 MiB static `.bss` arena — zero bytes on disk, plenty for the test harness
// plus our `Box`, `Vec`, `String`, and `BTreeMap` checks.
#[global_allocator]
static GLOBAL_ARENA: BumpArena<{ 4 * 1024 * 1024 }> = BumpArena::new();

#[test]
fn alloc_collections_run_on_top_of_bump_arena() {
    let before = GLOBAL_ARENA.used();

    let boxed = Box::new([0x5A_u8; 64]);
    assert_eq!(boxed[0], 0x5A);

    let mut items = Vec::with_capacity(16);
    for i in 0_u32..16 {
        items.push(i * i);
    }
    assert_eq!(items[15], 225);

    let mut table = BTreeMap::new();
    table.insert(String::from("uart0"), 0x4000_C000_u32);
    table.insert(String::from("gpioa"), 0x4002_0000_u32);
    assert_eq!(table.get("uart0"), Some(&0x4000_C000));

    let after = GLOBAL_ARENA.used();
    assert!(
        after > before,
        "BumpArena cursor must advance for Box/Vec/BTreeMap allocations"
    );
}
