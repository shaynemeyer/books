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

pub mod buffer;
pub mod crc;
pub mod engine;
pub mod guard;
pub mod mio_server;
pub mod mmap;
pub mod protocol;
pub mod record;
pub mod server;
pub mod shutdown;
pub mod sync;
pub mod view;
pub mod wal;

pub use buffer::ReadBuffer;
pub use crc::{Crc32, crc32};
pub use engine::{CompactionReport, KvEngine, RecoveryReport};
pub use guard::{DataFileGuard, LockFile};
pub use mio_server::MioServer;
pub use mmap::MappedLog;
pub use protocol::{
    Command, MAX_COMMAND_BUF, ProtocolError, Response, encode_command, encode_response,
    execute_command, try_decode_command,
};
pub use record::{
    HEADER_SIZE, Header, LayoutError, MAX_KEY_LEN, MAX_VALUE_LEN, Record, RecordKind,
    decode_record, encode_record,
};
pub use server::{BlockingServer, KvClient};
pub use shutdown::{ShutdownSignal, install_signal_handlers};
pub use sync::{SyncMode, sync_file, sync_parent_dir};
pub use view::{BufferView, RecordIter};
pub use wal::{AppendLog, LogError, WriteAheadLog};
