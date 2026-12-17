//! Section 28.5: Dependency supply chain auditing and policy enforcement.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

/// Metadata describing one resolved crate in a lockfile audit graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateMeta {
    pub name: String,
    pub version: String,
    pub license: String,
    pub source: String,
    pub has_build_script: bool,
    pub is_proc_macro: bool,
}

/// Known security advisory record (modeled on RustSec `RUSTSEC-YYYY-NNNN`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advisory {
    pub id: String,
    pub crate_name: String,
    pub affected_version: String,
}

/// Organization policy checked against a dependency graph (paralleling `cargo-deny`).
#[derive(Debug, Clone)]
pub struct AuditPolicy {
    pub allowed_licenses: BTreeSet<String>,
    pub allowed_sources: BTreeSet<String>,
    pub approved_build_exec_crates: BTreeSet<String>,
    pub advisories: Vec<Advisory>,
}

/// Actionable supply-chain policy violation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyFinding {
    KnownAdvisory {
        crate_name: String,
        version: String,
        advisory_id: String,
    },
    DisallowedLicense {
        crate_name: String,
        license: String,
    },
    UnapprovedSource {
        crate_name: String,
        source: String,
    },
    UnreviewedCompileTimeCode {
        crate_name: String,
        kind: &'static str,
    },
    DuplicateVersions {
        crate_name: String,
        versions: Vec<String>,
    },
}

/// Evaluates `crates` against `policy` and returns all findings.
pub fn audit_dependency_graph(crates: &[CrateMeta], policy: &AuditPolicy) -> Vec<PolicyFinding> {
    let mut findings = Vec::new();
    let mut versions_by_name: BTreeMap<&str, Vec<String>> = BTreeMap::new();

    for c in crates {
        versions_by_name
            .entry(c.name.as_str())
            .or_default()
            .push(c.version.clone());

        for adv in &policy.advisories {
            if adv.crate_name == c.name && adv.affected_version == c.version {
                findings.push(PolicyFinding::KnownAdvisory {
                    crate_name: c.name.clone(),
                    version: c.version.clone(),
                    advisory_id: adv.id.clone(),
                });
            }
        }

        if !policy.allowed_licenses.contains(&c.license) {
            findings.push(PolicyFinding::DisallowedLicense {
                crate_name: c.name.clone(),
                license: c.license.clone(),
            });
        }

        if !policy.allowed_sources.contains(&c.source) {
            findings.push(PolicyFinding::UnapprovedSource {
                crate_name: c.name.clone(),
                source: c.source.clone(),
            });
        }

        if (c.has_build_script || c.is_proc_macro)
            && !policy.approved_build_exec_crates.contains(&c.name)
        {
            let kind = if c.is_proc_macro {
                "proc-macro"
            } else {
                "build.rs"
            };
            findings.push(PolicyFinding::UnreviewedCompileTimeCode {
                crate_name: c.name.clone(),
                kind,
            });
        }
    }

    for (name, versions) in versions_by_name {
        if versions.len() > 1 {
            findings.push(PolicyFinding::DuplicateVersions {
                crate_name: name.to_owned(),
                versions,
            });
        }
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_audit_detects_advisories_licenses_sources_build_exec_and_duplicates() {
        let policy = AuditPolicy {
            allowed_licenses: ["MIT", "Apache-2.0", "MIT OR Apache-2.0"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            allowed_sources: ["registry+https://github.com/rust-lang/crates.io-index"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            approved_build_exec_crates: ["serde_derive"].into_iter().map(str::to_owned).collect(),
            advisories: vec![Advisory {
                id: "RUSTSEC-2026-0001".into(),
                crate_name: "legacy-parser".into(),
                affected_version: "0.4.1".into(),
            }],
        };

        let graph = vec![
            CrateMeta {
                name: "serde_derive".into(),
                version: "1.0.230".into(),
                license: "MIT OR Apache-2.0".into(),
                source: "registry+https://github.com/rust-lang/crates.io-index".into(),
                has_build_script: false,
                is_proc_macro: true,
            },
            CrateMeta {
                name: "legacy-parser".into(),
                version: "0.4.1".into(),
                license: "GPL-3.0-only".into(),
                source: "git+https://example.invalid/fork.git".into(),
                has_build_script: true,
                is_proc_macro: false,
            },
            CrateMeta {
                name: "legacy-parser".into(),
                version: "0.5.0".into(),
                license: "MIT".into(),
                source: "registry+https://github.com/rust-lang/crates.io-index".into(),
                has_build_script: false,
                is_proc_macro: false,
            },
        ];

        let findings = audit_dependency_graph(&graph, &policy);
        assert!(findings.contains(&PolicyFinding::KnownAdvisory {
            crate_name: "legacy-parser".into(),
            version: "0.4.1".into(),
            advisory_id: "RUSTSEC-2026-0001".into(),
        }));
        assert!(findings.contains(&PolicyFinding::DisallowedLicense {
            crate_name: "legacy-parser".into(),
            license: "GPL-3.0-only".into(),
        }));
        assert!(findings.contains(&PolicyFinding::UnapprovedSource {
            crate_name: "legacy-parser".into(),
            source: "git+https://example.invalid/fork.git".into(),
        }));
        assert!(
            findings.contains(&PolicyFinding::UnreviewedCompileTimeCode {
                crate_name: "legacy-parser".into(),
                kind: "build.rs",
            })
        );
        assert!(findings.contains(&PolicyFinding::DuplicateVersions {
            crate_name: "legacy-parser".into(),
            versions: vec!["0.4.1".into(), "0.5.0".into()],
        }));
    }
}
