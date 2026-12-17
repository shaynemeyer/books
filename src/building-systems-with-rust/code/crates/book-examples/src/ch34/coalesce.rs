//! Section 34.4: when many callers want the same row, load it once.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};
use tokio::sync::OnceCell;

type Row = Arc<str>;

/// Loads that are running now, by key. This is not a cache.
#[derive(Default)]
pub struct Coalescer(Mutex<HashMap<u64, Weak<OnceCell<Row>>>>);

impl Coalescer {
    /// Returns the row. `load` runs only if no other caller is loading the same key.
    pub async fn get(&self, key: u64, load: impl Future<Output = Row>) -> Row {
        let cell = self.join(key);
        Arc::clone(cell.get_or_init(|| load).await)
    }

    /// Finds the cell that the current callers share, or makes a new one.
    fn join(&self, key: u64) -> Arc<OnceCell<Row>> {
        let mut running = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(cell) = running.get(&key).and_then(Weak::upgrade) {
            return cell;
        }
        running.retain(|_, cell| cell.strong_count() > 0);
        let cell = Arc::new(OnceCell::new());
        running.insert(key, Arc::downgrade(&cell));
        cell
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::time::Duration;
    use tokio::task::JoinSet;

    async fn slow_row(loads: &AtomicUsize) -> Row {
        loads.fetch_add(1, Relaxed);
        tokio::time::sleep(Duration::from_millis(50)).await;
        "hello".into()
    }

    #[tokio::test]
    async fn a_thousand_callers_share_one_load() {
        let rows = Arc::new(Coalescer::default());
        let loads = Arc::new(AtomicUsize::new(0));
        let mut callers = JoinSet::new();
        for _ in 0..1_000 {
            let (rows, loads) = (Arc::clone(&rows), Arc::clone(&loads));
            callers.spawn(async move { rows.get(7, slow_row(&loads)).await });
        }
        assert!(callers.join_all().await.iter().all(|row| &**row == "hello"));
        assert_eq!(loads.load(Relaxed), 1);
    }

    #[tokio::test]
    async fn a_later_caller_loads_again() {
        let (rows, loads) = (Coalescer::default(), AtomicUsize::new(0));
        rows.get(7, slow_row(&loads)).await;
        rows.get(7, slow_row(&loads)).await;
        assert_eq!(loads.load(Relaxed), 2);
    }

    #[tokio::test]
    async fn another_caller_takes_over_when_the_first_one_gives_up() {
        let (rows, loads) = (Coalescer::default(), AtomicUsize::new(0));
        let first = tokio::time::timeout(Duration::from_millis(10), rows.get(7, slow_row(&loads)));
        let (first, second) = tokio::join!(biased; first, rows.get(7, slow_row(&loads)));
        assert!(first.is_err());
        assert_eq!(&*second, "hello");
        assert_eq!(loads.load(Relaxed), 2);
    }
}
