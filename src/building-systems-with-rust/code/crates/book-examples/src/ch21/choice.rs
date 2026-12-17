//! Section 21.6: Choosing between messages and shared state — combining both cleanly.

use std::collections::HashMap;
use std::sync::{RwLock, mpsc};
use std::thread;

/// Hybrid pattern: readers query a read-mostly `RwLock<HashMap>` directly (zero channel hop),
/// while writes funnel through a single owner via a bounded channel so updates apply in order.
pub fn hybrid_read_map_and_write_channel(
    updates: Vec<(String, u64)>,
    queries: &[&str],
) -> Vec<Option<u64>> {
    let table = RwLock::new(HashMap::<String, u64>::new());
    let (tx, rx) = mpsc::sync_channel::<(String, u64)>(8);

    thread::scope(|s| {
        let writer = s.spawn(|| {
            for (k, v) in rx {
                let mut map = table.write().expect("table poisoned");
                map.insert(k, v);
            }
        });

        for pair in updates {
            tx.send(pair).expect("writer alive");
        }
        drop(tx);
        writer.join().expect("writer panicked");

        // Concurrent readers inspect the table directly with zero message round-trips.
        let mut handles = Vec::with_capacity(queries.len());
        for &key in queries {
            handles.push(s.spawn(|| {
                let map = table.read().expect("table poisoned");
                map.get(key).copied()
            }));
        }

        handles
            .into_iter()
            .map(|h| h.join().expect("reader panicked"))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hybrid_updates_and_concurrent_reads_agree() {
        let updates = vec![
            ("alpha".into(), 10),
            ("beta".into(), 20),
            ("alpha".into(), 99),
        ];
        let results = hybrid_read_map_and_write_channel(updates, &["alpha", "beta", "gamma"]);
        assert_eq!(results, vec![Some(99), Some(20), None]);
    }
}
