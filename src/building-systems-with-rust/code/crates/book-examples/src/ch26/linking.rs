//! Section 26.2: Linking models, `crt-static`, and Cargo `build.rs` directives.

/// Native linking strategy for a C dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeLinkKind {
    Static,
    Dylib,
    Framework,
}

/// Formats a modern Cargo (`cargo::`) build-script link instruction.
pub fn format_link_directive(kind: NativeLinkKind, lib_name: &str) -> String {
    let kind_str = match kind {
        NativeLinkKind::Static => "static",
        NativeLinkKind::Dylib => "dylib",
        NativeLinkKind::Framework => "framework",
    };
    format!("cargo::rustc-link-lib={kind_str}={lib_name}")
}

/// Reports whether the current binary was compiled with `-C target-feature=+crt-static`.
pub const fn is_crt_static() -> bool {
    cfg!(target_feature = "crt-static")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_modern_cargo_build_script_directives() {
        assert_eq!(
            format_link_directive(NativeLinkKind::Static, "zstd"),
            "cargo::rustc-link-lib=static=zstd"
        );
        assert_eq!(
            format_link_directive(NativeLinkKind::Dylib, "zstd"),
            "cargo::rustc-link-lib=dylib=zstd"
        );
        assert_eq!(
            format_link_directive(NativeLinkKind::Framework, "Security"),
            "cargo::rustc-link-lib=framework=Security"
        );
        // Compiles cleanly on all three platforms (default dynamic CRT on macOS/glibc/MSVC).
        let _ = is_crt_static();
    }
}
