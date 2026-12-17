//! Multi-stage bounded-channel ETL runner for Project D (`etl`).
//!
//! Connects three dedicated scoped threads across two bounded
//! `crossbeam_channel::bounded(cap)` queues:
//!
//!   Extract (Source) --[cap]--> Transform (Vec<Box<dyn Transform>>) --[cap]--> Load (Sink)
//!
//! Because every channel is bounded, a slow downstream sink automatically
//! applies backpressure all the way back to the source, keeping peak memory
//! strictly O(channel_capacity). If any stage fails, dropping its receiver
//! unblocks upstream senders immediately with zero deadlock.

use crate::error::EtlError;
use crate::record::Record;
use crate::stage::{Sink, Source, Transform};
use crossbeam_channel::bounded;
use std::thread;

/// Configuration for [`run_pipeline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PipelineConfig {
    /// Maximum buffered records per inter-stage channel (`0` = rendezvous handoff).
    pub channel_capacity: usize,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            channel_capacity: 64,
        }
    }
}

/// Summary statistics returned when [`run_pipeline`] finishes cleanly.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PipelineStats {
    pub extracted: u64,
    pub transformed: u64,
    pub filtered_out: u64,
    pub loaded: u64,
    /// Peak observed occupancy of the Extract -> Transform channel.
    pub peak_extract_queue: usize,
    /// Peak observed occupancy of the Transform -> Load channel.
    pub peak_load_queue: usize,
}

/// Runs an Extract -> Transform -> Load pipeline across three scoped threads
/// connected by bounded channels.
pub fn run_pipeline<S, K>(
    mut source: S,
    mut transforms: Vec<Box<dyn Transform>>,
    mut sink: K,
    config: PipelineConfig,
) -> Result<(PipelineStats, K), EtlError>
where
    S: Source,
    K: Sink,
{
    let cap = config.channel_capacity;
    let (extract_tx, extract_rx) = bounded::<Record>(cap);
    let (load_tx, load_rx) = bounded::<Record>(cap);

    thread::scope(|scope| {
        // Stage 1: Extract
        let extract_handle = scope.spawn(move || -> Result<(u64, usize), EtlError> {
            let mut extracted = 0_u64;
            let mut peak = 0_usize;

            while let Some(item) = source.next_record() {
                let record = item?;
                extracted += 1;
                if extract_tx.send(record).is_err() {
                    // Downstream stopped early (likely due to an error); exit cleanly.
                    break;
                }
                peak = peak.max(extract_tx.len());
            }
            // `extract_tx` drops here, signaling EOF to Stage 2.
            Ok((extracted, peak))
        });

        // Stage 2: Transform
        let transform_handle = scope.spawn(move || -> Result<(u64, u64, usize), EtlError> {
            let mut transformed = 0_u64;
            let mut filtered_out = 0_u64;
            let mut peak = 0_usize;

            for record in extract_rx {
                let mut current = Some(record);
                for stage in &mut transforms {
                    let Some(rec) = current else {
                        break;
                    };
                    current = stage.apply(rec)?;
                }

                let Some(record) = current else {
                    filtered_out += 1;
                    continue;
                };

                transformed += 1;
                if load_tx.send(record).is_err() {
                    // Load stage stopped early; dropping `extract_rx` on return
                    // unblocks Stage 1 immediately with zero deadlock.
                    break;
                }
                peak = peak.max(load_tx.len());
            }
            // `load_tx` drops here, signaling EOF to Stage 3.
            Ok((transformed, filtered_out, peak))
        });

        // Stage 3: Load (runs on the calling thread while Stages 1 and 2 run concurrently)
        let load_res: Result<(u64, K), EtlError> = (|| {
            let mut loaded = 0_u64;
            for record in load_rx {
                sink.write(record)?;
                loaded += 1;
            }
            sink.flush()?;
            Ok((loaded, sink))
        })();

        // Ensure Stages 1 and 2 are joined before returning.
        let extract_res = extract_handle.join().expect("extract stage panicked");
        let transform_res = transform_handle.join().expect("transform stage panicked");

        // Propagate any real stage error (Load -> Transform -> Extract).
        let (loaded, sink) = load_res?;
        let (transformed, filtered_out, peak_load_queue) = transform_res?;
        let (extracted, peak_extract_queue) = extract_res?;

        Ok((
            PipelineStats {
                extracted,
                transformed,
                filtered_out,
                loaded,
                peak_extract_queue,
                peak_load_queue,
            },
            sink,
        ))
    })
}

/// High-throughput batched variant of [`run_pipeline`] that moves `Vec<Record>`
/// chunks of up to `batch_size` records per bounded-channel message.
///
/// Batching amortizes cross-thread atomic operations and cache-line transfers
/// by `batch_size` while preserving strict O(`channel_capacity * batch_size`)
/// backpressure and zero-deadlock error teardown.
pub fn run_pipeline_batched<S, K>(
    mut source: S,
    mut transforms: Vec<Box<dyn Transform>>,
    mut sink: K,
    config: PipelineConfig,
    batch_size: usize,
) -> Result<(PipelineStats, K), EtlError>
where
    S: Source,
    K: Sink,
{
    let batch_size = batch_size.max(1);
    let cap = config.channel_capacity;
    let (extract_tx, extract_rx) = bounded::<Vec<Record>>(cap);
    let (load_tx, load_rx) = bounded::<Vec<Record>>(cap);

    thread::scope(|scope| {
        // Stage 1: Extract into fixed-size batches
        let extract_handle = scope.spawn(move || -> Result<(u64, usize), EtlError> {
            let mut extracted = 0_u64;
            let mut peak = 0_usize;
            let mut batch = Vec::with_capacity(batch_size);

            while let Some(item) = source.next_record() {
                let record = item?;
                extracted += 1;
                batch.push(record);
                if batch.len() >= batch_size {
                    let to_send = std::mem::replace(&mut batch, Vec::with_capacity(batch_size));
                    if extract_tx.send(to_send).is_err() {
                        return Ok((extracted, peak));
                    }
                    peak = peak.max(extract_tx.len());
                }
            }
            if !batch.is_empty() && extract_tx.send(batch).is_ok() {
                peak = peak.max(extract_tx.len());
            }
            Ok((extracted, peak))
        });

        // Stage 2: Transform whole batches in tight cache-local loops
        let transform_handle = scope.spawn(move || -> Result<(u64, u64, usize), EtlError> {
            let mut transformed = 0_u64;
            let mut filtered_out = 0_u64;
            let mut peak = 0_usize;

            for in_batch in extract_rx {
                let mut out_batch = Vec::with_capacity(in_batch.len());
                for record in in_batch {
                    let mut current = Some(record);
                    for stage in &mut transforms {
                        let Some(rec) = current else {
                            break;
                        };
                        current = stage.apply(rec)?;
                    }
                    if let Some(record) = current {
                        transformed += 1;
                        out_batch.push(record);
                    } else {
                        filtered_out += 1;
                    }
                }
                if !out_batch.is_empty() {
                    if load_tx.send(out_batch).is_err() {
                        break;
                    }
                    peak = peak.max(load_tx.len());
                }
            }
            Ok((transformed, filtered_out, peak))
        });

        // Stage 3: Load batches sequentially on the calling thread
        let load_res: Result<(u64, K), EtlError> = (|| {
            let mut loaded = 0_u64;
            for batch in load_rx {
                for record in batch {
                    sink.write(record)?;
                    loaded += 1;
                }
            }
            sink.flush()?;
            Ok((loaded, sink))
        })();

        let extract_res = extract_handle.join().expect("extract stage panicked");
        let transform_res = transform_handle.join().expect("transform stage panicked");

        let (loaded, sink) = load_res?;
        let (transformed, filtered_out, peak_load_queue) = transform_res?;
        let (extracted, peak_extract_queue) = extract_res?;

        Ok((
            PipelineStats {
                extracted,
                transformed,
                filtered_out,
                loaded,
                peak_extract_queue,
                peak_load_queue,
            },
            sink,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Value;
    use crate::stage::{
        CountingSink, CsvLinesSource, FilterTransform, MapTransform, MemorySink, VecSource,
    };
    use std::io::Cursor;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[test]
    fn csv_filter_map_memory_sink_round_trip() {
        let csv = "\
service,status,latency_ms
auth,200,12
billing,503,410
search,200,18
billing,500,295
";
        let source = CsvLinesSource::new(Cursor::new(csv.as_bytes()));
        let transforms: Vec<Box<dyn Transform>> = vec![
            Box::new(FilterTransform::new(|r| {
                r.get_int("status").unwrap_or(0) >= 500
            })),
            Box::new(MapTransform::new(|mut r| {
                if let Some(svc) = r.get_str("service") {
                    let upper = svc.to_ascii_uppercase();
                    r.insert("service", Value::Text(upper));
                }
                Ok(r)
            })),
        ];

        let (stats, sink) = run_pipeline(
            source,
            transforms,
            MemorySink::new(),
            PipelineConfig {
                channel_capacity: 4,
            },
        )
        .unwrap();

        assert_eq!(stats.extracted, 4);
        assert_eq!(stats.filtered_out, 2);
        assert_eq!(stats.transformed, 2);
        assert_eq!(stats.loaded, 2);
        assert!(sink.is_flushed());
        assert_eq!(sink.records().len(), 2);
        assert_eq!(sink.records()[0].get_str("service"), Some("BILLING"));
        assert_eq!(sink.records()[0].get_int("latency_ms"), Some(410));
        assert_eq!(sink.records()[1].get_int("latency_ms"), Some(295));
    }

    #[test]
    fn bounded_channels_enforce_strict_backpressure_against_slow_sink() {
        struct TrackedSource {
            remaining: usize,
            in_flight: Arc<AtomicUsize>,
            peak_in_flight: Arc<AtomicUsize>,
        }

        impl Source for TrackedSource {
            fn next_record(&mut self) -> Option<Result<Record, EtlError>> {
                if self.remaining == 0 {
                    return None;
                }
                self.remaining -= 1;
                let cur = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
                self.peak_in_flight.fetch_max(cur, Ordering::SeqCst);
                Some(Ok(Record::new().with_int("seq", self.remaining as i64)))
            }
        }

        struct SlowSink {
            in_flight: Arc<AtomicUsize>,
            count: u64,
        }

        impl Sink for SlowSink {
            fn write(&mut self, _record: Record) -> Result<(), EtlError> {
                thread::sleep(Duration::from_millis(1));
                self.in_flight.fetch_sub(1, Ordering::SeqCst);
                self.count += 1;
                Ok(())
            }
        }

        let in_flight = Arc::new(AtomicUsize::new(0));
        let peak_in_flight = Arc::new(AtomicUsize::new(0));
        let source = TrackedSource {
            remaining: 40,
            in_flight: Arc::clone(&in_flight),
            peak_in_flight: Arc::clone(&peak_in_flight),
        };
        let sink = SlowSink {
            in_flight: Arc::clone(&in_flight),
            count: 0,
        };

        let (stats, sink) = run_pipeline(
            source,
            Vec::new(),
            sink,
            PipelineConfig {
                channel_capacity: 2,
            },
        )
        .unwrap();

        assert_eq!(stats.loaded, 40);
        assert_eq!(sink.count, 40);
        assert_eq!(in_flight.load(Ordering::SeqCst), 0);
        assert!(stats.peak_extract_queue <= 2);
        assert!(stats.peak_load_queue <= 2);
        // Maximum possible in-flight records across 2 bounded(2) queues + 3 active thread slots = 7
        // (tiny constant compared to 40 — or 40,000,000 — total records!).
        assert!(
            peak_in_flight.load(Ordering::SeqCst) <= 7,
            "peak in-flight exceeded constant bound: {}",
            peak_in_flight.load(Ordering::SeqCst)
        );
    }

    #[test]
    fn rendezvous_zero_capacity_pipeline_runs_cleanly() {
        let records: Vec<Record> = (0..25).map(|i| Record::new().with_int("id", i)).collect();
        let (stats, sink) = run_pipeline(
            VecSource::new(records),
            Vec::new(),
            CountingSink::default(),
            PipelineConfig {
                channel_capacity: 0,
            },
        )
        .unwrap();

        assert_eq!(stats.extracted, 25);
        assert_eq!(stats.loaded, 25);
        assert_eq!(sink.count, 25);
        assert!(sink.flushed);
    }

    #[test]
    fn downstream_sink_error_unblocks_upstream_without_deadlock() {
        struct FailingSink {
            fail_after: usize,
            seen: usize,
        }

        impl Sink for FailingSink {
            fn write(&mut self, _record: Record) -> Result<(), EtlError> {
                self.seen += 1;
                if self.seen > self.fail_after {
                    return Err(EtlError::Load("disk full".into()));
                }
                Ok(())
            }
        }

        // 500 records into capacity-2 channels guarantees upstream is blocked when Sink fails.
        let records: Vec<Record> = (0..500).map(|i| Record::new().with_int("id", i)).collect();
        let err = run_pipeline(
            VecSource::new(records),
            Vec::new(),
            FailingSink {
                fail_after: 5,
                seen: 0,
            },
            PipelineConfig {
                channel_capacity: 2,
            },
        )
        .err()
        .expect("expected Load error");

        assert!(matches!(err, EtlError::Load(msg) if msg == "disk full"));
    }

    #[test]
    fn upstream_parse_error_propagates_cleanly() {
        let bad_csv = "a,b\n1,2\nonly_one_column\n3,4\n";
        let err = run_pipeline(
            CsvLinesSource::new(Cursor::new(bad_csv.as_bytes())),
            Vec::new(),
            CountingSink::default(),
            PipelineConfig {
                channel_capacity: 2,
            },
        )
        .err()
        .expect("expected Parse error");

        assert!(matches!(err, EtlError::Parse { row: 3, .. }));
    }
}
