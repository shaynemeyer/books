//! Section 29.6: Release profiles, LTO, codegen units, and PGO workflows.

/// Optimization goal for selecting Cargo `[profile.release]` flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptimizationGoal {
    /// Fast release CI builds with strong optimization (`opt-level = 3`, thin LTO).
    BalancedRelease,
    /// Maximum runtime throughput (`lto = "fat"`, `codegen-units = 1`, `panic = "abort"`).
    MaxThroughput,
    /// Minimum binary size for embedded / WASM / containers (`opt-level = "z"`).
    MinSize,
}

/// Concrete `[profile.release]` configuration values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReleaseProfile {
    pub opt_level: &'static str,
    pub lto: &'static str,
    pub codegen_units: u32,
    pub panic: &'static str,
    pub strip: &'static str,
}

/// Returns recommended `[profile.release]` settings for `goal`.
pub const fn recommend_profile(goal: OptimizationGoal) -> ReleaseProfile {
    match goal {
        OptimizationGoal::BalancedRelease => ReleaseProfile {
            opt_level: "3",
            lto: "\"thin\"",
            codegen_units: 16,
            panic: "\"unwind\"",
            strip: "\"none\"",
        },
        OptimizationGoal::MaxThroughput => ReleaseProfile {
            opt_level: "3",
            lto: "\"fat\"",
            codegen_units: 1,
            panic: "\"abort\"",
            strip: "\"symbols\"",
        },
        OptimizationGoal::MinSize => ReleaseProfile {
            opt_level: "\"z\"",
            lto: "\"fat\"",
            codegen_units: 1,
            panic: "\"abort\"",
            strip: "\"symbols\"",
        },
    }
}

/// Generates the three-step instrumentation PGO pipeline commands documented in
/// *The rustc Book* (`-Cprofile-generate` -> `llvm-profdata merge` -> `-Cprofile-use`).
pub fn pgo_workflow_commands(binary_name: &str, profile_dir: &str) -> [String; 3] {
    [
        format!(
            "RUSTFLAGS=\"-Cprofile-generate={profile_dir}\" cargo build --release --bin {binary_name}"
        ),
        format!("llvm-profdata merge -o {profile_dir}/merged.profdata {profile_dir}"),
        format!(
            "RUSTFLAGS=\"-Cprofile-use={profile_dir}/merged.profdata\" cargo build --release --bin {binary_name}"
        ),
    ]
}

/// Reports the active compilation target architecture and whether debug
/// assertions are enabled in the current binary.
pub const fn active_build_mode() -> (&'static str, bool) {
    (std::env::consts::ARCH, cfg!(debug_assertions))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_presets_and_pgo_commands_are_well_formed() {
        let max = recommend_profile(OptimizationGoal::MaxThroughput);
        assert_eq!(max.opt_level, "3");
        assert_eq!(max.lto, "\"fat\"");
        assert_eq!(max.codegen_units, 1);

        let min = recommend_profile(OptimizationGoal::MinSize);
        assert_eq!(min.opt_level, "\"z\"");

        let cmds = pgo_workflow_commands("mcp-server", "/tmp/pgo-data");
        assert!(cmds[0].contains("-Cprofile-generate=/tmp/pgo-data"));
        assert!(cmds[1].contains("llvm-profdata merge -o /tmp/pgo-data/merged.profdata"));
        assert!(cmds[2].contains("-Cprofile-use=/tmp/pgo-data/merged.profdata"));

        let (arch, _is_debug) = active_build_mode();
        assert!(!arch.is_empty());
    }
}
