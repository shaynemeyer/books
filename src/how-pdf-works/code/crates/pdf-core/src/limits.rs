//! Chapter 24: every resource limit in pdf-core, in one place.
//!
//! None of these numbers comes from ISO 32000. The standard describes valid
//! files; it does not say how deep a hostile file may nest or how much it
//! may make a reader allocate. Each value is this library's own choice,
//! picked to be far above what real documents need and low enough that a
//! malicious file fails quickly. Modules refer to these constants instead
//! of keeping their own, so the whole policy can be read (and tuned) here,
//! and `pdfx limits` prints it.

/// Arrays and dictionaries nested inside each other (parser).
pub const OBJECT_NESTING: usize = 256;
/// Bytes one filter chain may produce (filters).
pub const DECODED_BYTES: u64 = 256 * 1024 * 1024;
/// Indirect /Length values being resolved at once (document).
pub const MAX_LENGTH_CHAIN: usize = 16;
/// Levels of /Kids in the page tree (pages).
pub const PAGE_TREE_DEPTH: usize = 64;
/// Levels in a name or number tree (trees).
pub const TREE_DEPTH: usize = 64;
/// Levels of outline items (nav).
pub const OUTLINE_DEPTH: usize = 64;
/// Levels of the structure tree (docinfo).
pub const STRUCTURE_DEPTH: usize = 256;
/// Levels of XML elements in an XMP packet (xmp).
pub const XMP_DEPTH: usize = 64;
/// XML nodes in one XMP packet (xmp).
pub const XMP_NODES: usize = 100_000;
/// Levels of the form field tree (forms).
pub const FIELD_DEPTH: usize = 32;
/// Actions reached through /Next chains from one starting point (actions).
pub const ACTIONS: usize = 1000;
/// Colour spaces nested in each other: Indexed over ICCBased over ... (colour).
pub const COLOUR_SPACE_DEPTH: usize = 6;
/// Functions nested in stitching and array functions (functions).
pub const FUNCTION_DEPTH: usize = 8;
/// q without Q (interp).
pub const SAVE_DEPTH: usize = 256;
/// Form XObjects, patterns and Type 3 glyphs drawn inside each other (interp).
pub const CONTENT_NESTING: usize = 32;
/// Operators run for one page, including everything it draws (interp).
pub const OPERATORS: usize = 10_000_000;
/// Bytes of decoded forms and Type 3 glyph procedures kept per document (document).
pub const CONTENT_CACHE_BYTES: usize = 64 * 1024 * 1024;

pub struct Limit {
    pub name: &'static str,
    pub value: u64,
    pub module: &'static str,
    pub what: &'static str,
}

/// The table `pdfx limits` prints.
pub const ALL: &[Limit] = &[
    Limit { name: "OBJECT_NESTING", value: OBJECT_NESTING as u64, module: "parser", what: "arrays and dictionaries inside each other" },
    Limit { name: "DECODED_BYTES", value: DECODED_BYTES, module: "filters", what: "bytes one filter chain may produce" },
    Limit { name: "MAX_LENGTH_CHAIN", value: MAX_LENGTH_CHAIN as u64, module: "document", what: "indirect /Length values resolved at once" },
    Limit { name: "PAGE_TREE_DEPTH", value: PAGE_TREE_DEPTH as u64, module: "pages", what: "levels of /Kids in the page tree" },
    Limit { name: "TREE_DEPTH", value: TREE_DEPTH as u64, module: "trees", what: "levels in a name or number tree" },
    Limit { name: "OUTLINE_DEPTH", value: OUTLINE_DEPTH as u64, module: "nav", what: "levels of outline items" },
    Limit { name: "STRUCTURE_DEPTH", value: STRUCTURE_DEPTH as u64, module: "docinfo", what: "levels of the structure tree" },
    Limit { name: "XMP_DEPTH", value: XMP_DEPTH as u64, module: "xmp", what: "levels of XML elements in XMP" },
    Limit { name: "XMP_NODES", value: XMP_NODES as u64, module: "xmp", what: "XML nodes in one XMP packet" },
    Limit { name: "FIELD_DEPTH", value: FIELD_DEPTH as u64, module: "forms", what: "levels of the field tree" },
    Limit { name: "ACTIONS", value: ACTIONS as u64, module: "actions", what: "actions reached from one starting point" },
    Limit { name: "COLOUR_SPACE_DEPTH", value: COLOUR_SPACE_DEPTH as u64, module: "colour", what: "colour spaces nested in each other" },
    Limit { name: "FUNCTION_DEPTH", value: FUNCTION_DEPTH as u64, module: "functions", what: "functions nested in each other" },
    Limit { name: "SAVE_DEPTH", value: SAVE_DEPTH as u64, module: "interp", what: "q without a matching Q" },
    Limit { name: "CONTENT_NESTING", value: CONTENT_NESTING as u64, module: "interp", what: "forms, patterns and glyph procedures inside each other" },
    Limit { name: "OPERATORS", value: OPERATORS as u64, module: "interp", what: "operators run for one page" },
    Limit { name: "CONTENT_CACHE_BYTES", value: CONTENT_CACHE_BYTES as u64, module: "document", what: "decoded forms and glyph procedures kept per document" },
];
