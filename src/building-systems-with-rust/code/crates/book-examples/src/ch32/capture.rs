//! Runs a closure and returns the log it wrote, so tests can check it.

use std::io::{self, Write};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tracing::subscriber::with_default;
use tracing_subscriber::{EnvFilter, fmt::MakeWriter};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Makes captures take turns.
///
/// A subscriber can belong to one thread, but `tracing` caches which events are wanted for
/// the whole process. Parallel tests with different filters lost events until they took turns.
pub fn take_turn() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone, Default)]
pub struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Buffer {
    pub fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).expect("logs are UTF-8")
    }
}

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Buffer {
    type Writer = Buffer;

    fn make_writer(&'a self) -> Buffer {
        self.clone()
    }
}

/// Captures text logs. `filter` uses the same syntax as `RUST_LOG`.
pub fn text_log(filter: &str, work: impl FnOnce()) -> String {
    let _turn = take_turn();
    let buffer = Buffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(filter))
        .with_writer(buffer.clone())
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .finish();
    with_default(subscriber, work);
    buffer.text()
}

/// Captures JSON logs, one object per line.
pub fn json_log(filter: &str, work: impl FnOnce()) -> Vec<serde_json::Value> {
    let _turn = take_turn();
    let buffer = Buffer::default();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::new(filter))
        .with_writer(buffer.clone())
        .finish();
    with_default(subscriber, work);
    buffer
        .text()
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect()
}
