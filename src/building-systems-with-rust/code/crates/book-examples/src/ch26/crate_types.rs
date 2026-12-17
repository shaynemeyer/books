//! Section 26.1: Library and crate types (`bin`, `rlib`, `dylib`, `cdylib`, `staticlib`, `proc-macro`).

/// Rust crate output kinds recognized by `rustc --crate-type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrateType {
    Bin,
    Rlib,
    Dylib,
    Cdylib,
    Staticlib,
    ProcMacro,
}

/// Target OS family used to predict artifact filename conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetOs {
    Linux,
    MacOs,
    WindowsMsvc,
}

impl CrateType {
    /// Returns whether this artifact is meant to be loaded by non-Rust (C/C++/Python) code.
    pub const fn has_c_abi_surface(self) -> bool {
        matches!(self, Self::Cdylib | Self::Staticlib)
    }

    /// Returns whether this artifact carries `rustc` metadata for downstream Rust crates.
    pub const fn embeds_rust_metadata(self) -> bool {
        matches!(self, Self::Rlib | Self::Dylib | Self::ProcMacro)
    }

    /// Typical output filename for a crate named `name` on the given OS.
    pub fn artifact_name(self, name: &str, os: TargetOs) -> String {
        match (self, os) {
            (Self::Bin, TargetOs::WindowsMsvc) => format!("{name}.exe"),
            (Self::Bin, _) => name.to_owned(),
            (Self::Rlib, _) => format!("lib{name}.rlib"),
            (Self::Dylib | Self::Cdylib | Self::ProcMacro, TargetOs::Linux) => {
                format!("lib{name}.so")
            }
            (Self::Dylib | Self::Cdylib | Self::ProcMacro, TargetOs::MacOs) => {
                format!("lib{name}.dylib")
            }
            (Self::Dylib | Self::Cdylib | Self::ProcMacro, TargetOs::WindowsMsvc) => {
                format!("{name}.dll")
            }
            (Self::Staticlib, TargetOs::WindowsMsvc) => format!("{name}.lib"),
            (Self::Staticlib, _) => format!("lib{name}.a"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predicts_platform_filenames_and_abi_surfaces() {
        assert_eq!(
            CrateType::Cdylib.artifact_name("archive", TargetOs::Linux),
            "libarchive.so"
        );
        assert_eq!(
            CrateType::Cdylib.artifact_name("archive", TargetOs::MacOs),
            "libarchive.dylib"
        );
        assert_eq!(
            CrateType::Cdylib.artifact_name("archive", TargetOs::WindowsMsvc),
            "archive.dll"
        );
        assert_eq!(
            CrateType::Staticlib.artifact_name("archive", TargetOs::WindowsMsvc),
            "archive.lib"
        );
        assert!(CrateType::Cdylib.has_c_abi_surface());
        assert!(!CrateType::Rlib.has_c_abi_surface());
        assert!(CrateType::ProcMacro.embeds_rust_metadata());
    }
}
