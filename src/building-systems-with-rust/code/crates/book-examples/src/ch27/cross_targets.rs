//! Section 27.6: Bare-metal cross-compilation target metadata and linker-script
//! Flash/RAM budget checks.

/// Describes a target memory region declared in an embedded `memory.x` script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryRegion {
    pub name: &'static str,
    pub origin: u32,
    pub length: u32,
}

/// Measured section sizes from an embedded ELF binary (matching `cargo size`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirmwareSections {
    pub vector_table: u32,
    pub text: u32,
    pub rodata: u32,
    pub data: u32,
    pub bss: u32,
    pub min_stack: u32,
}

/// Result of checking firmware sections against Flash and SRAM regions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryBudget {
    pub flash_used: u32,
    pub flash_free: u32,
    pub ram_used: u32,
    pub ram_free: u32,
}

/// Checks whether `sections` fit in `flash` and `ram`.
///
/// Remember that initialized globals (`.data`) occupy **both** Flash (their
/// Load Memory Address copied during boot) and SRAM (their Virtual Memory
/// Address at runtime).
pub const fn check_memory_budget(
    flash: MemoryRegion,
    ram: MemoryRegion,
    sections: FirmwareSections,
) -> Option<MemoryBudget> {
    let flash_used = sections.vector_table + sections.text + sections.rodata + sections.data;
    let ram_used = sections.data + sections.bss + sections.min_stack;
    if flash_used > flash.length || ram_used > ram.length {
        return None;
    }
    Some(MemoryBudget {
        flash_used,
        flash_free: flash.length - flash_used,
        ram_used,
        ram_free: ram.length - ram_used,
    })
}

/// Returns `true` if a Rust target triple names a bare-metal OS (`none`) or
/// standalone WebAssembly target (`unknown-unknown`).
pub fn is_bare_target(triple: &str) -> bool {
    let mut parts = triple.split('-');
    let _arch = parts.next();
    let second = parts.next();
    let third = parts.next();
    matches!(
        (second, third),
        (Some("none"), _) | (_, Some("none")) | (Some("unknown"), Some("unknown"))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_budget_counts_data_in_both_flash_and_ram() {
        let flash = MemoryRegion {
            name: "FLASH",
            origin: 0x0800_0000,
            length: 256 * 1024,
        };
        let ram = MemoryRegion {
            name: "RAM",
            origin: 0x2000_0000,
            length: 64 * 1024,
        };
        let fw = FirmwareSections {
            vector_table: 256,
            text: 18_432,
            rodata: 2_048,
            data: 512,
            bss: 4_096,
            min_stack: 8_192,
        };

        let budget = check_memory_budget(flash, ram, fw).unwrap();
        assert_eq!(budget.flash_used, 256 + 18_432 + 2_048 + 512);
        assert_eq!(budget.ram_used, 512 + 4_096 + 8_192);
        assert_eq!(budget.flash_free, flash.length - budget.flash_used);
        assert_eq!(budget.ram_free, ram.length - budget.ram_used);

        // Overflowing SRAM returns None.
        let too_much_bss = FirmwareSections {
            bss: 60 * 1024,
            ..fw
        };
        assert_eq!(check_memory_budget(flash, ram, too_much_bss), None);
    }

    #[test]
    fn recognizes_bare_metal_and_hosted_target_triples() {
        assert!(is_bare_target("thumbv7em-none-eabihf"));
        assert!(is_bare_target("thumbv6m-none-eabi"));
        assert!(is_bare_target("riscv32imac-unknown-none-elf"));
        assert!(is_bare_target("aarch64-unknown-none"));
        assert!(is_bare_target("wasm32-unknown-unknown"));
        assert!(!is_bare_target("aarch64-apple-darwin"));
        assert!(!is_bare_target("x86_64-unknown-linux-gnu"));
        assert!(!is_bare_target("x86_64-pc-windows-msvc"));
    }
}
