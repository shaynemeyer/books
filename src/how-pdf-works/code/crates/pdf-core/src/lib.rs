//! pdf-core: the PDF library built chapter by chapter in *How PDF Works*.
//!
//! Chapter 2: byte sources, the header and `startxref` finders, a hex dumper.
//! Chapter 3: the lexer. Chapter 4: objects and the parser.
//! Chapter 5: indirect objects and streams.
//! Chapters 6 to 8: cross-reference data, documents and repair.
//! Chapters 9 to 11: filters, image codecs and encryption.
//! Chapters 12 to 16: the document level.
//! Chapters 17 to 20: content streams, colour, images, fonts and text.
//! Chapters 21 to 23: annotations, actions, forms and signatures.
//! Chapters 24 to 26: hardening, performance and conformance checks.
//! Chapters 27 to 29: serialising, incremental saves and page operations.
//! Chapters 30 to 33: fonts for writing, annotations, forms, appearances, signing and redaction.

pub mod actions;
pub mod annot_write;
pub mod annots;
pub mod appearance;
pub mod cmap;
pub mod cms;
pub mod colour;
pub mod conformance;
pub mod content;
pub mod encodings;
pub mod exercise;
pub mod docinfo;
pub mod document;
pub mod extract;
pub mod filters;
pub mod font_write;
pub mod fonts;
pub mod form_write;
pub mod forms;
pub mod functions;
pub mod hex;
pub mod crypt;
pub mod der;
pub mod images;
pub mod indirect;
pub mod interp;
pub mod layout;
pub mod lexer;
pub mod limits;
pub mod object;
mod objstm;
pub mod nav;
pub mod page_ops;
pub mod pages;
pub mod paint;
pub mod parser;
pub mod pubkey;
pub mod raster;
pub mod redact;
pub mod repair;
pub mod sign;
pub mod sigs;
pub mod source;
mod std14;
pub mod text;
pub mod trees;
pub mod writer;
pub mod xmp;
pub mod xref;

pub use indirect::{read_indirect_at, IndirectObject, ReadError};
pub use layout::{find_header, find_startxref, Header, LayoutError};
pub use object::{Dictionary, LengthSource, Name, ObjRef, Object, PdfString, Stream, StringFormat};
pub use parser::{parse, ParseError, Parser};
pub use source::{ByteSource, Counters, CountingSource, FileSource, MemSource};
pub use document::{DocError, Document};
pub use page_ops::PageOpError;
pub use repair::RepairReport;
pub use writer::{IncrementalOptions, WriteError, WriteOptions, WriteReport};
pub use xref::{SectionKind, XrefEntry, XrefSection, XrefTable};
