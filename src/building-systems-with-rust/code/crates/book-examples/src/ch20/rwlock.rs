//! Section 20.5: RwLock for Read-Mostly Data (plus OnceLock and LazyLock).

use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock, RwLock};

/// A read-mostly configuration cache backed by `RwLock<HashMap<..>>`.
#[derive(Debug, Default)]
pub struct ConfigCache {
    entries: RwLock<HashMap<String, String>>,
}

impl ConfigCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let guard = self.entries.read().expect("config rwlock poisoned");
        guard.get(key).cloned()
    }

    pub fn set(&self, key: impl Into<String>, value: impl Into<String>) {
        let mut guard = self.entries.write().expect("config rwlock poisoned");
        guard.insert(key.into(), value.into());
    }
}

/// Thread-safe one-time runtime configuration using `OnceLock`.
static RUNTIME_TAG: OnceLock<String> = OnceLock::new();

pub fn runtime_tag() -> &'static str {
    RUNTIME_TAG.get_or_init(|| String::from("diskmap-v1"))
}

/// Thread-safe lazy static initialized on first dereference using `LazyLock`.
pub static DEFAULT_IGNORE_DIRS: LazyLock<Vec<&'static str>> =
    LazyLock::new(|| vec![".git", "target", "node_modules"]);

/// Proves that panicking while holding an `RwLock` read guard does NOT poison
/// the lock, while panicking while holding a write guard DOES poison it.
pub fn rwlock_poison_rules() -> (bool, bool) {
    let lock = RwLock::new(10_u32);

    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _r = lock.read().unwrap();
        panic!("reader panic");
    }));
    let after_read_panic = lock.is_poisoned();

    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut w = lock.write().unwrap();
        *w = 20;
        panic!("writer panic");
    }));
    let after_write_panic = lock.is_poisoned();

    (after_read_panic, after_write_panic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn concurrent_readers_see_updated_config() {
        let cache = ConfigCache::new();
        cache.set("mode", "fast");

        let hits: usize = thread::scope(|s| {
            let handles: Vec<_> = (0..4)
                .map(|_| s.spawn(|| usize::from(cache.get("mode").as_deref() == Some("fast"))))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).sum()
        });

        assert_eq!(hits, 4);
    }

    #[test]
    fn only_write_panic_poisons_rwlock() {
        let (after_read, after_write) = rwlock_poison_rules();
        assert!(!after_read);
        assert!(after_write);
    }

    #[test]
    fn oncelock_and_lazylock_initialize_once() {
        assert_eq!(runtime_tag(), "diskmap-v1");
        assert!(DEFAULT_IGNORE_DIRS.contains(&"target"));
    }
}
