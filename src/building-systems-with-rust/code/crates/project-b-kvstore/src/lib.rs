//! Project B: an embedded key-value storage engine.
//!
//! Chapter 12 defines the on-disk record layout. Chapter 13 adds a safe
//! raw-pointer view (`BufferView`) for reading record headers and payloads
//! from a byte region. Later chapters in Part II add uninitialized read
//! buffers, file guards, disk I/O, checksums, compaction and a TCP server.

pub mod record;
pub mod view;

pub use record::{
    HEADER_SIZE, Header, LayoutError, Record, RecordKind, decode_record, encode_record,
};
pub use view::{BufferView, RecordIter};
