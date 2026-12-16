//! Benchmark comparing JSON (`serde_json`), `postcard` (varint + ZigZag), and
//! manual fixed-header binary encoding/decoding on 10,000 `TelemetryEvent`s.
//!
//! Run in release mode:
//!     cargo run --release -p book-examples --example format_compare

use book_examples::ch18::compact::TelemetryEvent;
use std::hint::black_box;
use std::time::Instant;

fn make_events(count: usize) -> Vec<TelemetryEvent> {
    (0..count)
        .map(|i| TelemetryEvent {
            timestamp_ms: 1_700_000_000_000 + (i as u64) * 5,
            node_id: (i % 64) as u32,
            latency_delta_us: ((i as i64) % 41) - 20,
            ok: i % 10 != 0,
            path: match i % 4 {
                0 => "/v1/kv/get".into(),
                1 => "/v1/kv/put".into(),
                2 => "/v1/kv/del".into(),
                _ => "/v1/health".into(),
            },
        })
        .collect()
}

fn median_us<F: FnMut() -> usize>(runs: usize, mut f: F) -> (f64, usize) {
    let mut times = Vec::with_capacity(runs);
    let mut last_size = 0;
    // Warm up once.
    black_box(f());
    for _ in 0..runs {
        let start = Instant::now();
        last_size = black_box(f());
        times.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    times.sort_by(f64::total_cmp);
    (times[runs / 2], last_size)
}

fn main() {
    let events = make_events(10_000);
    let runs = 15;

    let (json_enc_us, json_bytes) = median_us(runs, || {
        let mut total = 0;
        for ev in &events {
            total += black_box(ev.to_json()).len();
        }
        total
    });
    let json_encoded: Vec<Vec<u8>> = events.iter().map(TelemetryEvent::to_json).collect();
    let (json_dec_us, _) = median_us(runs, || {
        let mut sum = 0;
        for raw in &json_encoded {
            let ev: TelemetryEvent = serde_json::from_slice(raw).unwrap();
            sum += black_box(ev.node_id) as usize;
        }
        sum
    });

    let (pc_enc_us, pc_bytes) = median_us(runs, || {
        let mut total = 0;
        for ev in &events {
            total += black_box(ev.to_postcard()).len();
        }
        total
    });
    let pc_encoded: Vec<Vec<u8>> = events.iter().map(TelemetryEvent::to_postcard).collect();
    let (pc_dec_us, _) = median_us(runs, || {
        let mut sum = 0;
        for raw in &pc_encoded {
            let ev: TelemetryEvent = postcard::from_bytes(raw).unwrap();
            sum += black_box(ev.node_id) as usize;
        }
        sum
    });

    let (man_enc_us, man_bytes) = median_us(runs, || {
        let mut total = 0;
        for ev in &events {
            total += black_box(ev.to_manual_binary()).len();
        }
        total
    });
    let man_encoded: Vec<Vec<u8>> = events
        .iter()
        .map(TelemetryEvent::to_manual_binary)
        .collect();
    let (man_dec_us, _) = median_us(runs, || {
        let mut sum = 0;
        for raw in &man_encoded {
            let ev = TelemetryEvent::from_manual_binary(raw).unwrap();
            sum += black_box(ev.node_id) as usize;
        }
        sum
    });

    println!("format,total_bytes,bytes_per_record,encode_us,decode_us");
    println!(
        "json,{json_bytes},{:.1},{json_enc_us:.1},{json_dec_us:.1}",
        json_bytes as f64 / events.len() as f64
    );
    println!(
        "postcard,{pc_bytes},{:.1},{pc_enc_us:.1},{pc_dec_us:.1}",
        pc_bytes as f64 / events.len() as f64
    );
    println!(
        "manual,{man_bytes},{:.1},{man_enc_us:.1},{man_dec_us:.1}",
        man_bytes as f64 / events.len() as f64
    );
}
