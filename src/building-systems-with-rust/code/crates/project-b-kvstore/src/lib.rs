//! Project B: an embedded key-value storage engine.
//!
//! Chapter 12 defines the on-disk record layout. Chapter 13 adds a safe
//! raw-pointer view (`BufferView`) for reading record headers and payloads
//! from a byte region. Chapter 14 adds `ReadBuffer`, a reusable uninitialized
//! heap buffer for the I/O path. Chapter 15 adds RAII file-handle and
//! lock-file guards (`DataFileGuard` and `LockFile`) with explicit
//! error-returning `close()` / `release()`. Later chapters in Part II add
//! disk I/O, checksums, compaction and a TCP server.

pub mod buffer;
pub mod guard;
pub mod record;
pub mod view;

pub use buffer::ReadBuffer;
pub use guard::{DataFileGuard, LockFile};
pub use record::{
    HEADER_SIZE, Header, LayoutError, Record, RecordKind, decode_record, encode_record,
};
pub use view::{BufferView, RecordIter};
