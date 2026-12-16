//! Project B: an embedded key-value storage engine.
//!
//! Chapter 12 defines the on-disk record layout. Later chapters in Part II add
//! raw-pointer header views, uninitialized read buffers, file guards, disk I/O,
//! checksums, compaction and a TCP server.

pub mod record;

pub use record::{
    HEADER_SIZE, Header, LayoutError, Record, RecordKind, decode_record, encode_record,
};
