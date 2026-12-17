//! Section 28.1: Rust's safety guarantees (and their limits).
//!
//! `#![forbid(unsafe_code)]` cannot be overridden by `#[allow(unsafe_code)]`
//! anywhere in the crate:
//!
//! ```compile_fail,E0453
//! #![forbid(unsafe_code)]
//!
//! #[allow(unsafe_code)]
//! fn bypass() -> u8 {
//!     let x = 7_u8;
//!     unsafe { *(&raw const x) }
//! }
//! ```

#![forbid(unsafe_code)]

use std::collections::HashMap;

/// Demonstrates that memory safety does not prevent authorization logic bugs:
/// a caller who forgets to verify `is_admin` still compiles cleanly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub user: String,
    pub is_admin: bool,
}

/// Capability token that can only be minted after an explicit authorization check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdminCapability(());

impl Session {
    /// Mints an [`AdminCapability`] only if the session belongs to an administrator.
    pub fn authorize_admin(&self) -> Option<AdminCapability> {
        self.is_admin.then_some(AdminCapability(()))
    }
}

/// Privileged operation requiring a compile-time proof of authorization.
pub fn delete_tenant(_cap: AdminCapability, tenant_id: &str) -> String {
    format!("deleted tenant `{tenant_id}`")
}

/// Error returned when untrusted nested input exceeds the configured depth cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NestingError {
    TooDeep { max_depth: usize },
    Unbalanced,
}

/// Validates bracket nesting iteratively with a hard `max_depth` limit,
/// preventing stack-exhaustion DoS without recursion.
pub fn check_nesting_depth(input: &str, max_depth: usize) -> Result<usize, NestingError> {
    let mut depth: usize = 0;
    let mut peak: usize = 0;

    for byte in input.bytes() {
        match byte {
            b'{' | b'[' => {
                depth = depth
                    .checked_add(1)
                    .ok_or(NestingError::TooDeep { max_depth })?;
                if depth > max_depth {
                    return Err(NestingError::TooDeep { max_depth });
                }
                peak = peak.max(depth);
            }
            b'}' | b']' => {
                depth = depth.checked_sub(1).ok_or(NestingError::Unbalanced)?;
            }
            _ => {}
        }
    }

    if depth != 0 {
        return Err(NestingError::Unbalanced);
    }
    Ok(peak)
}

/// Builds a `HashMap` using `std`'s default `RandomState` (SipHash 1-3)
/// so untrusted keys cannot easily trigger O(n^2) HashDoS bucket collisions.
pub fn count_untrusted_keys<'a>(
    keys: impl IntoIterator<Item = &'a str>,
) -> HashMap<&'a str, usize> {
    let mut counts = HashMap::new();
    for key in keys {
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_token_enforces_authorization_at_type_level() {
        let guest = Session {
            user: "bob".into(),
            is_admin: false,
        };
        let admin = Session {
            user: "alice".into(),
            is_admin: true,
        };

        assert!(guest.authorize_admin().is_none());
        let cap = admin.authorize_admin().expect("admin authorized");
        assert_eq!(delete_tenant(cap, "acme"), "deleted tenant `acme`");
    }

    #[test]
    fn iterative_nesting_check_blocks_deep_dos_payloads() {
        assert_eq!(check_nesting_depth("{\"a\":[1,[2]]}", 4), Ok(3));
        assert_eq!(
            check_nesting_depth(&"[".repeat(1_000), 32),
            Err(NestingError::TooDeep { max_depth: 32 })
        );
        assert_eq!(check_nesting_depth("[]]", 4), Err(NestingError::Unbalanced));
        assert_eq!(check_nesting_depth("[[", 4), Err(NestingError::Unbalanced));
    }

    #[test]
    fn standard_hashmap_counts_keys_with_random_state() {
        let counts = count_untrusted_keys(["alpha", "beta", "alpha", "gamma"]);
        assert_eq!(counts.get("alpha"), Some(&2));
        assert_eq!(counts.get("beta"), Some(&1));
    }
}
