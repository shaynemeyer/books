//! Scanner-to-TUI progress channel for Project C (`diskmap`).
//!
//! Spawns Chapter 20's parallel directory walker on a named background thread
//! and streams typed [`ScanEvent`] messages over a `std::sync::mpsc` channel
//! so the terminal UI stays responsive while scanning large trees.

#![forbid(unsafe_code)]

use crate::parallel::{DirSummary, ParallelWalkReport, walk_dir_parallel_with_hook};
use crate::walk::WalkReport;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};

/// Live progress and completion events emitted by a background `diskmap` scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanEvent {
    /// One directory finished scanning; `totals` is a running tree-wide snapshot.
    DirCompleted {
        path: PathBuf,
        summary: DirSummary,
        totals: WalkReport,
    },
    /// The entire tree finished scanning cleanly.
    Finished(ParallelWalkReport),
    /// The scan could not start (for example, missing or unreadable root path).
    Failed(String),
}

/// Owns the background scanner thread and ensures it is joined cleanly.
pub struct ScanHandle {
    join: Option<JoinHandle<()>>,
}

impl ScanHandle {
    /// Blocks until the background scanner thread exits.
    pub fn join(mut self) -> thread::Result<()> {
        if let Some(handle) = self.join.take() {
            handle.join()
        } else {
            Ok(())
        }
    }
}

impl Drop for ScanHandle {
    fn drop(&mut self) {
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

/// Launches a parallel scan of `root` on a named background thread and returns
/// the event receiver plus a [`ScanHandle`] for clean teardown.
///
/// The channel is bounded (`capacity = 256` by default via [`spawn_scan_bounded`])
/// so a slow terminal cannot accumulate unbounded events in memory.
pub fn spawn_scan(root: PathBuf, workers: usize) -> io::Result<(Receiver<ScanEvent>, ScanHandle)> {
    spawn_scan_bounded(root, workers, 256)
}

/// Launches a parallel scan with a custom bounded channel capacity.
pub fn spawn_scan_bounded(
    root: PathBuf,
    workers: usize,
    capacity: usize,
) -> io::Result<(Receiver<ScanEvent>, ScanHandle)> {
    let (tx, rx) = mpsc::sync_channel::<ScanEvent>(capacity.max(1));

    let handle = thread::Builder::new()
        .name("diskmap-scan".into())
        .spawn(move || {
            let result = walk_dir_parallel_with_hook(
                &root,
                workers,
                Some(
                    |path: &std::path::Path, summary: &DirSummary, totals: &WalkReport| {
                        // If the UI quit early and dropped `rx`, ignore `SendError` gracefully.
                        let _ = tx.send(ScanEvent::DirCompleted {
                            path: path.to_path_buf(),
                            summary: summary.clone(),
                            totals: totals.clone(),
                        });
                    },
                ),
            );

            match result {
                Ok(report) => {
                    let _ = tx.send(ScanEvent::Finished(report));
                }
                Err(err) => {
                    let _ = tx.send(ScanEvent::Failed(err.to_string()));
                }
            }
        })?;

    Ok((rx, ScanHandle { join: Some(handle) }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("diskmap-events-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn spawn_scan_streams_dir_events_then_finished() {
        let root = temp_dir("stream");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("alpha")).unwrap();
        fs::create_dir_all(root.join("beta")).unwrap();
        fs::write(root.join("alpha/a.bin"), vec![1_u8; 4_096]).unwrap();
        fs::write(root.join("beta/b.bin"), vec![2_u8; 8_192]).unwrap();

        let (rx, handle) = spawn_scan(root.clone(), 2).unwrap();
        let events: Vec<ScanEvent> = rx.iter().collect();
        handle.join().unwrap();

        let dir_events = events
            .iter()
            .filter(|e| matches!(e, ScanEvent::DirCompleted { .. }))
            .count();
        assert_eq!(dir_events, 3); // root + alpha + beta

        let finished = events.last().expect("at least one event");
        match finished {
            ScanEvent::Finished(report) => {
                assert_eq!(report.report.files, 2);
                assert_eq!(report.per_dir.len(), 3);
            }
            other => panic!("expected Finished, got {other:?}"),
        }

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn spawn_scan_emits_failed_for_missing_root() {
        let missing = temp_dir("missing");
        let (rx, handle) = spawn_scan(missing, 2).unwrap();
        let events: Vec<ScanEvent> = rx.iter().collect();
        handle.join().unwrap();

        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], ScanEvent::Failed(_)));
    }
}
