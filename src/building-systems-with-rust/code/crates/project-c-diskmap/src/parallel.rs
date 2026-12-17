//! Parallel directory walker for Project C (`diskmap`), built with
//! `std::thread::scope`, `Mutex`, `RwLock`, and `Condvar`.
//!
//! Workers pull directories from a shared queue, run all filesystem syscalls
//! (`read_dir` and `inspect_file`) outside every lock, merge per-directory
//! batches under short critical sections (never holding two locks at once),
//! and terminate cleanly once `pending.is_empty() && active_workers == 0`.

#![forbid(unsafe_code)]

use crate::progress::ScanControl;
use crate::walk::WalkReport;
use crate::{FileMetadata, inspect_file};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, RwLock};
use std::thread;
use std::time::Duration;

/// Direct (non-recursive) space accounting for a single traversed directory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirSummary {
    /// Direct regular files inside this directory.
    pub files: u64,
    /// Direct subdirectories discovered inside this directory.
    pub subdirs: u64,
    /// Direct symbolic links inside this directory.
    pub symlinks: u64,
    /// Errors encountered while reading entries inside this directory.
    pub errors: u64,
    /// Sum of logical sizes of direct regular files.
    pub logical_bytes: u64,
    /// Sum of apparent physical allocations of direct regular files.
    pub apparent_physical_bytes: u64,
    /// Unique on-disk bytes attributed to direct regular files after
    /// cross-tree hard-link and APFS-clone deduplication.
    pub deduplicated_physical_bytes: u64,
}

/// Complete output of a parallel directory walk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParallelWalkReport {
    /// Aggregated tree-wide totals (matches single-threaded [`crate::walk_dir`]).
    pub report: WalkReport,
    /// Shared per-directory results map, ordered deterministically by path.
    pub per_dir: BTreeMap<PathBuf, DirSummary>,
    /// Number of worker threads actually used for the scan.
    pub workers_used: usize,
    /// `true` if cooperative cancellation stopped the walk early.
    pub cancelled: bool,
}

/// Thread-safe read-mostly snapshot map backed by [`RwLock`].
///
/// Workers insert completed directory summaries with `write()`, while external
/// observers (such as Chapter 21's TUI) can query completed directories
/// concurrently with `read()`.
#[derive(Debug, Default)]
pub struct SharedDirMap {
    inner: RwLock<BTreeMap<PathBuf, DirSummary>>,
}

impl SharedDirMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, dir: PathBuf, summary: DirSummary) {
        let mut map = self.inner.write().expect("dir results rwlock poisoned");
        map.insert(dir, summary);
    }

    pub fn get(&self, dir: &Path) -> Option<DirSummary> {
        let map = self.inner.read().expect("dir results rwlock poisoned");
        map.get(dir).cloned()
    }

    pub fn len(&self) -> usize {
        let map = self.inner.read().expect("dir results rwlock poisoned");
        map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn into_inner(self) -> BTreeMap<PathBuf, DirSummary> {
        self.inner
            .into_inner()
            .expect("dir results rwlock poisoned")
    }
}

struct WorkQueueState {
    pending: VecDeque<PathBuf>,
    active_workers: usize,
}

struct WorkQueue {
    state: Mutex<WorkQueueState>,
    available: Condvar,
}

impl WorkQueue {
    fn new(root: PathBuf) -> Self {
        let mut pending = VecDeque::new();
        pending.push_back(root);
        Self {
            state: Mutex::new(WorkQueueState {
                pending,
                active_workers: 0,
            }),
            available: Condvar::new(),
        }
    }

    /// Pops the next directory to scan, blocking at 0% CPU while other workers
    /// are still active and might enqueue subdirectories. Returns `None` once
    /// the entire tree is complete (`pending.is_empty() && active_workers == 0`)
    /// or `control` requests cooperative cancellation.
    fn pop(&self, control: Option<&ScanControl>) -> Option<PathBuf> {
        let mut guard = self.state.lock().expect("work queue mutex poisoned");
        loop {
            if control.is_some_and(ScanControl::is_cancelled) {
                return None;
            }
            if let Some(dir) = guard.pending.pop_front() {
                guard.active_workers += 1;
                return Some(dir);
            }
            if guard.active_workers == 0 {
                return None;
            }
            if control.is_some() {
                let (next_guard, _) = self
                    .available
                    .wait_timeout(guard, Duration::from_millis(5))
                    .expect("work queue mutex poisoned");
                guard = next_guard;
            } else {
                guard = self
                    .available
                    .wait_while(guard, |s| s.pending.is_empty() && s.active_workers > 0)
                    .expect("work queue mutex poisoned");
            }
        }
    }

    /// Marks the current worker's directory complete, enqueues any discovered
    /// subdirectories (unless cancelled), and notifies sleeping peers.
    fn finish_dir(&self, mut subdirs: Vec<PathBuf>, cancelled: bool) {
        if cancelled {
            subdirs.clear();
        } else {
            subdirs.sort();
        }
        let added = subdirs.len();
        let mut guard = self.state.lock().expect("work queue mutex poisoned");
        guard.pending.extend(subdirs);
        guard.active_workers -= 1;
        let done = cancelled || (guard.pending.is_empty() && guard.active_workers == 0);
        drop(guard);

        if done || added > 1 {
            self.available.notify_all();
        } else if added == 1 {
            self.available.notify_one();
        }
    }
}

#[derive(Default)]
struct SharedAccounting {
    report: WalkReport,
    seen_inodes: HashSet<(u64, u64)>,
    seen_clones: HashSet<(u64, u64)>,
}

struct LocalDirScan {
    subdirs: Vec<PathBuf>,
    files: Vec<FileMetadata>,
    symlinks: u64,
    errors: u64,
}

/// Performs all blocking filesystem syscalls for one directory with zero locks held,
/// updating lock-free atomic telemetry and aborting promptly on cancellation.
fn scan_one_dir(dir: &Path, control: Option<&ScanControl>) -> LocalDirScan {
    let mut local = LocalDirScan {
        subdirs: Vec::new(),
        files: Vec::new(),
        symlinks: 0,
        errors: 0,
    };

    if control.is_some_and(ScanControl::is_cancelled) {
        return local;
    }

    let entries = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => {
            local.errors += 1;
            if let Some(ctrl) = control {
                ctrl.record_error();
            }
            return local;
        }
    };

    for entry_res in entries {
        if control.is_some_and(ScanControl::is_cancelled) {
            return local;
        }
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => {
                local.errors += 1;
                if let Some(ctrl) = control {
                    ctrl.record_error();
                }
                continue;
            }
        };
        let ft = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => {
                local.errors += 1;
                if let Some(ctrl) = control {
                    ctrl.record_error();
                }
                continue;
            }
        };

        let path = entry.path();
        if ft.is_symlink() {
            local.symlinks += 1;
        } else if ft.is_dir() {
            local.subdirs.push(path);
        } else if ft.is_file() {
            match inspect_file(&path) {
                Ok(meta) => {
                    if let Some(ctrl) = control {
                        ctrl.record_file(meta.logical_bytes);
                    }
                    local.files.push(meta);
                }
                Err(_) => {
                    local.errors += 1;
                    if let Some(ctrl) = control {
                        ctrl.record_error();
                    }
                }
            }
        }
    }

    if let Some(ctrl) = control {
        ctrl.record_dir();
    }

    local
}

/// Returns the default number of worker threads for [`walk_dir_parallel`].
pub fn default_workers() -> usize {
    thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(1)
}

/// Walks `root` in parallel using `workers` scoped worker threads (clamped to
/// at least `1`) without following symbolic links.
///
/// Produces exact tree-wide totals matching [`crate::walk_dir`] plus a
/// per-directory [`BTreeMap`] of direct space usage.
pub fn walk_dir_parallel(root: impl AsRef<Path>, workers: usize) -> io::Result<ParallelWalkReport> {
    walk_dir_parallel_with_hook(
        root.as_ref(),
        workers,
        None,
        None::<fn(&Path, &DirSummary, &WalkReport)>,
    )
}

/// Walks `root` in parallel while updating lock-free [`ScanControl`] progress
/// counters and stopping promptly when [`ScanControl::cancel`] is called.
pub fn walk_dir_parallel_cancellable(
    root: impl AsRef<Path>,
    workers: usize,
    control: &ScanControl,
) -> io::Result<ParallelWalkReport> {
    walk_dir_parallel_with_hook(
        root.as_ref(),
        workers,
        Some(control),
        None::<fn(&Path, &DirSummary, &WalkReport)>,
    )
}

/// Internal parallel engine shared by [`walk_dir_parallel`],
/// [`walk_dir_parallel_cancellable`], and [`crate::events::spawn_scan_with_control`].
pub(crate) fn walk_dir_parallel_with_hook<F>(
    root: &Path,
    workers: usize,
    control: Option<&ScanControl>,
    on_dir: Option<F>,
) -> io::Result<ParallelWalkReport>
where
    F: Fn(&Path, &DirSummary, &WalkReport) + Sync,
{
    // Validate root readability up front so a missing or non-directory root
    // fails immediately with the same `io::Error` as single-threaded `walk_dir`.
    let _ = fs::read_dir(root)?;

    let workers = workers.max(1);
    let queue = WorkQueue::new(root.to_path_buf());
    let accounting = Mutex::new(SharedAccounting::default());
    let dir_map = SharedDirMap::new();
    let on_dir_ref = on_dir.as_ref();

    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(dir) = queue.pop(control) {
                    // 1. Run all blocking syscalls outside every lock.
                    let local = scan_one_dir(&dir, control);
                    let cancelled_now = control.is_some_and(ScanControl::is_cancelled);

                    // 2. Merge this directory's batch under one short Mutex lock.
                    let (summary, totals_snapshot) = {
                        let mut acc = accounting.lock().expect("accounting mutex poisoned");
                        let mut dir_summary = DirSummary {
                            subdirs: local.subdirs.len() as u64,
                            symlinks: local.symlinks,
                            errors: local.errors,
                            ..DirSummary::default()
                        };

                        acc.report.dirs += local.subdirs.len() as u64;
                        acc.report.symlinks += local.symlinks;
                        acc.report.errors += local.errors;

                        for meta in &local.files {
                            acc.report.files += 1;
                            acc.report.logical_bytes =
                                acc.report.logical_bytes.saturating_add(meta.logical_bytes);
                            acc.report.apparent_physical_bytes = acc
                                .report
                                .apparent_physical_bytes
                                .saturating_add(meta.physical_bytes);

                            dir_summary.files += 1;
                            dir_summary.logical_bytes =
                                dir_summary.logical_bytes.saturating_add(meta.logical_bytes);
                            dir_summary.apparent_physical_bytes = dir_summary
                                .apparent_physical_bytes
                                .saturating_add(meta.physical_bytes);

                            if meta.uses_less_than_logical() || meta.clone.is_sparse_extent {
                                acc.report.sparse_or_compressed_files += 1;
                            }

                            // 1. Deduplicate hard links by `(device_id, inode)`.
                            if meta.is_hard_linked()
                                && let (Some(dev), Some(ino)) = (meta.device_id, meta.inode)
                                && !acc.seen_inodes.insert((dev, ino))
                            {
                                acc.report.hard_linked_duplicates += 1;
                                continue;
                            }

                            // 2. Deduplicate pure APFS clones by `(device_id, clone_id)`.
                            if let (Some(dev), Some(cid)) = (meta.device_id, meta.clone.clone_id)
                                && !acc.seen_clones.insert((dev, cid))
                            {
                                acc.report.cloned_files += 1;
                                continue;
                            }

                            acc.report.deduplicated_physical_bytes = acc
                                .report
                                .deduplicated_physical_bytes
                                .saturating_add(meta.physical_bytes);
                            dir_summary.deduplicated_physical_bytes = dir_summary
                                .deduplicated_physical_bytes
                                .saturating_add(meta.physical_bytes);
                        }

                        let snapshot = on_dir_ref.map(|_| acc.report.clone());
                        (dir_summary, snapshot)
                    }; // `accounting` Mutex drops here — never held alongside `dir_map` or `queue`.

                    // 3. Notify live channel observer outside every lock.
                    if let (Some(hook), Some(totals)) = (on_dir_ref, totals_snapshot) {
                        hook(&dir, &summary, &totals);
                    }

                    // 4. Publish per-directory summary to the shared RwLock map.
                    dir_map.insert(dir, summary);

                    // 5. Push newly discovered subdirectories and mark this dir done.
                    queue.finish_dir(local.subdirs, cancelled_now);
                }
            });
        }
    });

    // Zero-lock extraction now that all scoped threads have joined.
    let report = accounting
        .into_inner()
        .expect("accounting mutex poisoned")
        .report;
    let per_dir = dir_map.into_inner();
    let cancelled = control.is_some_and(ScanControl::is_cancelled);

    Ok(ParallelWalkReport {
        report,
        per_dir,
        workers_used: workers,
        cancelled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk_dir;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "diskmap-parallel-{label}-{}-{n}",
            std::process::id()
        ))
    }

    #[test]
    fn parallel_walk_matches_single_threaded_report_across_nested_tree() {
        let root = temp_dir("nested");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let original = root.join("root-origin.bin");
        fs::write(&original, vec![0xAB_u8; 16_384]).unwrap();

        for i in 0..8 {
            let sub = root.join(format!("dir-{i}/sub-{i}"));
            fs::create_dir_all(&sub).unwrap();
            for j in 0..5 {
                let p = sub.join(format!("file-{j}.bin"));
                fs::write(&p, vec![i as u8; 4_096 * (j + 1)]).unwrap();
            }
            // Hard link back to the root file inside every top-level directory.
            fs::hard_link(&original, root.join(format!("dir-{i}/link-{i}.bin"))).unwrap();
        }

        #[cfg(unix)]
        std::os::unix::fs::symlink(&root, root.join("dir-0/cycle-link")).unwrap();

        let single = walk_dir(&root).unwrap();
        let par = walk_dir_parallel(&root, 4).unwrap();

        assert_eq!(par.workers_used, 4);
        assert_eq!(par.report, single);
        // Root + 8 `dir-i` + 8 `sub-i` = 17 directories in the shared map.
        assert_eq!(par.per_dir.len(), 17);
        assert_eq!(par.per_dir[&root].files, 1);
        assert_eq!(par.per_dir[&root].subdirs, 8);

        let sum_dir_files: u64 = par.per_dir.values().map(|d| d.files).sum();
        assert_eq!(sum_dir_files, par.report.files);

        let sum_dir_dedup: u64 = par
            .per_dir
            .values()
            .map(|d| d.deduplicated_physical_bytes)
            .sum();
        assert_eq!(sum_dir_dedup, par.report.deduplicated_physical_bytes);

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn parallel_walk_propagates_missing_root_error() {
        let missing = temp_dir("does-not-exist");
        let err = walk_dir_parallel(&missing, 2).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn shared_dir_map_supports_concurrent_reads_and_writes() {
        let map = SharedDirMap::new();
        map.insert(
            PathBuf::from("/a"),
            DirSummary {
                files: 3,
                ..DirSummary::default()
            },
        );
        assert_eq!(map.len(), 1);
        assert!(!map.is_empty());
        assert_eq!(map.get(Path::new("/a")).unwrap().files, 3);
        assert!(map.get(Path::new("/missing")).is_none());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn parallel_walk_deduplicates_real_apfs_clones_identically_to_single_threaded() {
        let root = temp_dir("apfs-par");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("a")).unwrap();
        fs::create_dir_all(root.join("b")).unwrap();

        let src = root.join("a/orig.bin");
        let dst = root.join("b/clone.bin");
        fs::write(&src, vec![0x77_u8; 65_536]).unwrap();

        // Using `/bin/cp -c` keeps this module `#![forbid(unsafe_code)]` while
        // creating a genuine APFS copy-on-write clone on macOS.
        let status = std::process::Command::new("/bin/cp")
            .args(["-c", src.to_str().unwrap(), dst.to_str().unwrap()])
            .status()
            .unwrap();
        if !status.success() {
            fs::remove_dir_all(&root).unwrap();
            return;
        }

        let single = walk_dir(&root).unwrap();
        let par = walk_dir_parallel(&root, 4).unwrap();
        assert_eq!(par.report, single);
        assert_eq!(par.report.cloned_files, 1);

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn parallel_walk_cancellable_tracks_atomic_progress_and_stops_on_cancel() {
        let root = temp_dir("cancel-progress");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("sub")).unwrap();
        fs::write(root.join("a.bin"), vec![1_u8; 2_048]).unwrap();
        fs::write(root.join("sub/b.bin"), vec![2_u8; 4_096]).unwrap();

        let control = ScanControl::new();
        let report = walk_dir_parallel_cancellable(&root, 2, &control).unwrap();
        assert!(!report.cancelled);
        let snap = control.snapshot();
        assert_eq!(snap.files_scanned, 2);
        assert_eq!(snap.dirs_scanned, 2);
        assert_eq!(snap.bytes_scanned, 6_144);
        assert!(!snap.cancelled);

        // Pre-cancelled control returns immediately with zero files scanned.
        let cancelled = ScanControl::new();
        cancelled.cancel();
        let early = walk_dir_parallel_cancellable(&root, 2, &cancelled).unwrap();
        assert!(early.cancelled);
        assert_eq!(early.report.files, 0);

        fs::remove_dir_all(&root).unwrap();
    }
}
