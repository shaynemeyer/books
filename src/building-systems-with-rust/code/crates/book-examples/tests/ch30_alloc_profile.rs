//! Chapter 30.3 integration test: installs a real `#[global_allocator]`
//! wrapper around `std::alloc::System` to count exact heap allocations,
//! deallocations, bytes allocated, and peak live bytes for:
//! 1. Project B (`kvstore`) naive `get` vs `KvEngine::get` vs `KvEngine::get_into`
//! 2. Project D (`etl`) AoS `MetricRow` / `ColumnarBatch` hot scan (0 allocations!)
//! 3. Chapter 29 `format!` vs reused scratch `String`

use book_examples::ch29::allocation::{format_lines_naive, format_lines_reused};
use book_examples::ch30::memory_profiling::{
    AllocSnapshot, HeapProfileDiagnosis, diagnose_heap_delta,
};
use etl::{ColumnarBatch, MetricRow, sum_latency_aos};
use kvstore::{HEADER_SIZE, Header, KvEngine, RecordKind, SyncMode, decode_record};
use std::alloc::{GlobalAlloc, Layout, System};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

struct TrackingAllocator {
    alloc_calls: AtomicU64,
    dealloc_calls: AtomicU64,
    realloc_calls: AtomicU64,
    bytes_allocated: AtomicU64,
    bytes_deallocated: AtomicU64,
    live_bytes: AtomicU64,
    peak_live_bytes: AtomicU64,
}

impl TrackingAllocator {
    const fn new() -> Self {
        Self {
            alloc_calls: AtomicU64::new(0),
            dealloc_calls: AtomicU64::new(0),
            realloc_calls: AtomicU64::new(0),
            bytes_allocated: AtomicU64::new(0),
            bytes_deallocated: AtomicU64::new(0),
            live_bytes: AtomicU64::new(0),
            peak_live_bytes: AtomicU64::new(0),
        }
    }

    fn record_live(&self, added: u64) {
        let now = self.live_bytes.fetch_add(added, Ordering::Relaxed) + added;
        let _ = self.peak_live_bytes.fetch_max(now, Ordering::Relaxed);
    }

    fn snapshot(&self) -> AllocSnapshot {
        AllocSnapshot {
            alloc_calls: self.alloc_calls.load(Ordering::Relaxed),
            dealloc_calls: self.dealloc_calls.load(Ordering::Relaxed),
            realloc_calls: self.realloc_calls.load(Ordering::Relaxed),
            bytes_allocated: self.bytes_allocated.load(Ordering::Relaxed),
            bytes_deallocated: self.bytes_deallocated.load(Ordering::Relaxed),
            peak_live_bytes: self.peak_live_bytes.load(Ordering::Relaxed),
        }
    }
}

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let size = layout.size() as u64;
            self.alloc_calls.fetch_add(1, Ordering::Relaxed);
            self.bytes_allocated.fetch_add(size, Ordering::Relaxed);
            self.record_live(size);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let size = layout.size() as u64;
        self.dealloc_calls.fetch_add(1, Ordering::Relaxed);
        self.bytes_deallocated.fetch_add(size, Ordering::Relaxed);
        self.live_bytes.fetch_sub(size, Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            let old_sz = layout.size() as u64;
            let new_sz = new_size as u64;
            self.realloc_calls.fetch_add(1, Ordering::Relaxed);
            if new_sz >= old_sz {
                let diff = new_sz - old_sz;
                self.bytes_allocated.fetch_add(diff, Ordering::Relaxed);
                self.record_live(diff);
            } else {
                let diff = old_sz - new_sz;
                self.bytes_deallocated.fetch_add(diff, Ordering::Relaxed);
                self.live_bytes.fetch_sub(diff, Ordering::Relaxed);
            }
        }
        new_ptr
    }
}

#[global_allocator]
static ALLOC: TrackingAllocator = TrackingAllocator::new();

fn naive_get(path: &Path, offset: u64, key: &[u8]) -> Option<Vec<u8>> {
    let mut file = File::open(path).ok()?;
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut hdr_buf = [0_u8; HEADER_SIZE];
    file.read_exact(&mut hdr_buf).ok()?;
    let header = Header::decode(&hdr_buf).ok()?;
    let total = header.record_size()?;
    let mut raw = vec![0_u8; total];
    raw[..HEADER_SIZE].copy_from_slice(&hdr_buf);
    file.read_exact(&mut raw[HEADER_SIZE..]).ok()?;
    let (record, _) = decode_record(&raw).ok()?;
    if record.header.kind != RecordKind::Put || record.key != key {
        return None;
    }
    Some(record.value.to_vec())
}

#[test]
fn global_allocator_profiles_projects_b_and_d() {
    // 1. Project B: verify exact allocation counts per point read (2 -> 1 -> 0).
    let dir = std::env::temp_dir().join(format!("ch30-alloc-profile-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);

    let mut engine = KvEngine::open(&dir, SyncMode::Full).unwrap();
    let key = b"tenant:prod:session:000042";
    let value = [b'V'; 96];
    let offset = engine.put(key, &value).unwrap();
    let data_path = engine.data_path().to_path_buf();

    let n_reads = 200_u64;

    let before_naive = ALLOC.snapshot();
    for _ in 0..n_reads {
        let v = naive_get(&data_path, offset, key).unwrap();
        assert_eq!(v.len(), 96);
    }
    let naive_delta = ALLOC.snapshot().delta_since(before_naive);
    // Each naive_get allocates `raw` (146 B) + `value.to_vec()` (96 B) = 2 allocs/read.
    assert!(naive_delta.alloc_calls >= n_reads * 2);
    assert_eq!(
        diagnose_heap_delta(naive_delta),
        HeapProfileDiagnosis::HighChurnShortLived
    );

    let before_get = ALLOC.snapshot();
    for _ in 0..n_reads {
        let v = engine.get(key).unwrap().unwrap();
        assert_eq!(v.len(), 96);
    }
    let get_delta = ALLOC.snapshot().delta_since(before_get);
    // Chapter 29 `KvEngine::get` uses the 512 B stack buffer -> 1 alloc/read (returned Vec).
    assert_eq!(get_delta.alloc_calls, n_reads);
    assert_eq!(get_delta.total_bytes_allocated, n_reads * 96);

    let mut scratch = Vec::with_capacity(256);
    let before_get_into = ALLOC.snapshot();
    for _ in 0..n_reads {
        assert!(engine.get_into(key, &mut scratch).unwrap());
        assert_eq!(scratch.len(), 96);
    }
    let get_into_delta = ALLOC.snapshot().delta_since(before_get_into);
    // Chapter 29 `KvEngine::get_into` performs ZERO heap allocations!
    assert_eq!(get_into_delta.alloc_calls, 0);
    assert_eq!(get_into_delta.realloc_calls, 0);
    assert_eq!(get_into_delta.total_bytes_allocated, 0);
    assert_eq!(
        diagnose_heap_delta(get_into_delta),
        HeapProfileDiagnosis::ZeroChurn
    );

    engine.close().unwrap();
    fs::remove_dir_all(&dir).unwrap();

    // 2. Project D: ColumnarBatch hot scan performs ZERO heap allocations.
    let rows: Vec<MetricRow> = (0..1_000).map(MetricRow::sample).collect();
    let batch = ColumnarBatch::from_metric_rows(&rows);

    let before_scan = ALLOC.snapshot();
    let aos_sum = sum_latency_aos(&rows, 500);
    let soa_sum = batch.sum_latency_for_status_ge(500);
    let scan_delta = ALLOC.snapshot().delta_since(before_scan);
    assert_eq!(aos_sum, soa_sum);
    assert_eq!(scan_delta.alloc_calls, 0);
    assert_eq!(scan_delta.total_bytes_allocated, 0);

    // 3. Chapter 29 formatting: 500 allocations vs 1 allocation.
    let nums: Vec<u64> = (0..500).collect();
    let before_fmt = ALLOC.snapshot();
    let len_alloc = format_lines_naive(&nums);
    let fmt_alloc_delta = ALLOC.snapshot().delta_since(before_fmt);

    let before_reused = ALLOC.snapshot();
    let len_reused = format_lines_reused(&nums);
    let fmt_reused_delta = ALLOC.snapshot().delta_since(before_reused);

    assert_eq!(len_alloc, len_reused);
    assert!(fmt_alloc_delta.alloc_calls >= 500);
    assert_eq!(fmt_reused_delta.alloc_calls, 1);
}
