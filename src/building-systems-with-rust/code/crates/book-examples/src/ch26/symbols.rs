//! Section 26.4: Symbol visibility, export names, and Link-Time Optimization (LTO).

/// Cargo `[profile.release]` LTO modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LtoMode {
    /// `lto = "off"` — no cross-CGU optimization.
    Off,
    /// `lto = false` (Cargo default) — thin LTO within the local crate only.
    ThinLocal,
    /// `lto = "thin"` — parallel whole-graph LTO (near-fat speed, much faster links).
    Thin,
    /// `lto = "fat"` (or `true`) — monolithic whole-graph LTO across every crate.
    Fat,
}

impl LtoMode {
    pub const fn optimizes_across_crates(self) -> bool {
        matches!(self, Self::Thin | Self::Fat)
    }
}

/// Example of renaming an exported C symbol with `#[unsafe(export_name = "...")]`
/// while keeping an idiomatic Rust function name internally.
// SAFETY: Symbol name `book_ch26_exported_version` is unique across this workspace.
#[unsafe(export_name = "book_ch26_exported_version")]
pub extern "C" fn exported_abi_version() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lto_modes_and_export_name_work() {
        assert!(!LtoMode::Off.optimizes_across_crates());
        assert!(!LtoMode::ThinLocal.optimizes_across_crates());
        assert!(LtoMode::Thin.optimizes_across_crates());
        assert!(LtoMode::Fat.optimizes_across_crates());
        assert_eq!(exported_abi_version(), 1);
    }
}
