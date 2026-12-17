//! Section 21.5: Work distribution with channels — fan-out worker pools,
//! fan-in aggregation, and multi-stage bounded pipelines.

use crossbeam_channel::bounded;
use std::thread;

/// A three-stage bounded pipeline:
///   Stage 1 (parse lines) -> [cap] -> Stage 2 (N parallel workers) -> [cap] -> Stage 3 (aggregate)
///
/// Dropping each stage's `Sender` cascades EOF cleanly through the entire pipeline.
pub fn run_three_stage_pipeline(
    lines: &[&str],
    transform_workers: usize,
    channel_cap: usize,
) -> (usize, i64) {
    let cap = channel_cap.max(1);
    let workers = transform_workers.max(1);

    let (parsed_tx, parsed_rx) = bounded::<i64>(cap);
    let (scored_tx, scored_rx) = bounded::<i64>(cap);

    thread::scope(|s| {
        // Stage 1: parse valid integers from input lines.
        let stage1 = s.spawn(move || {
            for line in lines {
                if let Ok(n) = line.trim().parse::<i64>() {
                    parsed_tx.send(n).expect("stage 2 alive");
                }
            }
            // `parsed_tx` drops here, signaling EOF to all Stage 2 workers.
        });

        // Stage 2: MPMC fan-out across `workers` threads, fan-in to `scored_tx`.
        let mut stage2_handles = Vec::with_capacity(workers);
        for _ in 0..workers {
            let rx = parsed_rx.clone();
            let tx = scored_tx.clone();
            stage2_handles.push(s.spawn(move || {
                for n in rx {
                    if n >= 0 {
                        tx.send(n * n).expect("stage 3 alive");
                    }
                }
            }));
        }
        // Drop the main thread's copies so EOF cascades once all Stage 2 workers exit.
        drop(parsed_rx);
        drop(scored_tx);

        // Stage 3: aggregate on the calling thread.
        let mut count = 0_usize;
        let mut sum = 0_i64;
        for score in scored_rx {
            count += 1;
            sum += score;
        }

        stage1.join().expect("stage 1 panicked");
        for h in stage2_handles {
            h.join().expect("stage 2 worker panicked");
        }
        (count, sum)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_stage_pipeline_filters_transforms_and_drains_cleanly() {
        let input = ["1", "-5", "bad", "2", "3", "4", " 5 "];
        // Non-negative valid values: 1, 2, 3, 4, 5 -> squares sum to 1+4+9+16+25 = 55.
        let (count, sum) = run_three_stage_pipeline(&input, 3, 2);
        assert_eq!(count, 5);
        assert_eq!(sum, 55);
    }
}
