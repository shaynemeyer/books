//! Project B: an embedded key-value storage engine.
//!
//! Chapter 12 defines the on-disk record layout. Chapter 13 adds a safe
//! raw-pointer view (`BufferView`) for reading record headers and payloads
//! from a byte region. Chapter 14 adds `ReadBuffer`, a reusable uninitialized
//! heap buffer for the I/O path. Chapter 15 adds RAII file-handle and
//! lock-file guards (`DataFileGuard` and `LockFile`) with explicit
//! error-returning `close()` / `release()`. Chapter 16 adds platform-aware
//! `fsync` semantics (`SyncMode`, `sync_file`, `sync_parent_dir`) and
//! signal-safe cooperative shutdown (`ShutdownSignal`,
//! `install_signal_handlers`). Chapter 17 adds the append-only data log and
//! write-ahead log (`AppendLog`, `WriteAheadLog`) plus the zero-copy
//! memory-mapped reader (`MappedLog`) applying `BufferView`. Chapter 18
//! completes the storage engine core milestone with pure-Rust IEEE CRC32
//! checksums (`crc32`, `Crc32`), untrusted-input field bounds, crash recovery
//! over torn/corrupted tails and WAL replay, and atomic log compaction
//! (`KvEngine`, `RecoveryReport`, `CompactionReport`). Chapter 19 finishes
//! Project B and Part II by adding the shared sans-I/O mini-Redis wire
//! protocol (`protocol`), a blocking TCP server and client (`BlockingServer`,
//! `KvClient`), and a single-threaded nonblocking `mio` server (`MioServer`).
//! Chapter 27 adds opt-in `#![no_std]` support (`--no-default-features` for
//! pure `core` CRC32, record encoding/decoding, and `BufferView`; `--features
//! alloc` for `Vec`-returning `encode_record`).

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "std")]
pub mod buffer;
pub mod crc;
#[cfg(feature = "std")]
pub mod engine;
#[cfg(feature = "std")]
pub mod guard;
#[cfg(feature = "std")]
pub mod mio_server;
#[cfg(feature = "std")]
pub mod mmap;
#[cfg(feature = "std")]
pub mod protocol;
pub mod record;
#[cfg(feature = "std")]
pub mod security;
#[cfg(feature = "std")]
pub mod server;
#[cfg(feature = "std")]
pub mod shutdown;
#[cfg(feature = "std")]
pub mod sync;
pub mod view;
#[cfg(feature = "std")]
pub mod wal;

#[cfg(feature = "std")]
pub use buffer::ReadBuffer;
pub use crc::{Crc32, crc32};
#[cfg(feature = "std")]
pub use engine::{CompactionReport, KvEngine, RecoveryReport};
#[cfg(feature = "std")]
pub use guard::{DataFileGuard, LockFile};
#[cfg(feature = "std")]
pub use mio_server::MioServer;
#[cfg(feature = "std")]
pub use mmap::MappedLog;
#[cfg(feature = "std")]
pub use protocol::{
    Command, MAX_COMMAND_BUF, ProtocolError, Response, encode_command, encode_response,
    execute_command, try_decode_command,
};
#[cfg(feature = "alloc")]
pub use record::encode_record;
pub use record::{
    HEADER_SIZE, Header, LayoutError, MAX_KEY_LEN, MAX_VALUE_LEN, Record, RecordKind,
    decode_record, encode_record_into,
};
#[cfg(feature = "std")]
pub use security::{
    AuditError, AuditReport, DEFAULT_MAX_LOG_BYTES, DEFAULT_MAX_RECORDS, OpenLimits, audit_log_file,
};
#[cfg(feature = "std")]
pub use server::{BlockingServer, KvClient};
#[cfg(feature = "std")]
pub use shutdown::{ShutdownSignal, install_signal_handlers};
#[cfg(feature = "std")]
pub use sync::{SyncMode, sync_file, sync_parent_dir};
pub use view::{BufferView, RecordIter};
#[cfg(feature = "std")]
pub use wal::{AppendLog, LogError, WriteAheadLog};
