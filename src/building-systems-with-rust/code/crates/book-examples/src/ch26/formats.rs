//! Section 26.3: Executable and shared library formats (ELF, Mach-O, PE).

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Container binary format identified by its leading magic bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryFormat {
    Elf64,
    Elf32,
    MachO64,
    MachOFat,
    PeCoff,
    Unknown,
}

/// Identifies ELF, Mach-O (64-bit or universal fat), or PE/COFF from a file header slice.
pub fn detect_binary_format(header: &[u8]) -> BinaryFormat {
    if header.len() >= 5 && &header[0..4] == b"\x7fELF" {
        return match header[4] {
            2 => BinaryFormat::Elf64,
            1 => BinaryFormat::Elf32,
            _ => BinaryFormat::Unknown,
        };
    }

    if header.len() >= 4 {
        let magic_be = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);
        let magic_le = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
        // MH_MAGIC_64 (0xfeedfacf) or MH_CIGAM_64 (0xcffaedfe)
        if magic_le == 0xfeed_facf || magic_be == 0xfeed_facf {
            return BinaryFormat::MachO64;
        }
        // FAT_MAGIC (0xcafebabe) or FAT_MAGIC_64 (0xcafebabf) for universal macOS binaries
        if magic_be == 0xcafe_babe || magic_be == 0xcafe_babf {
            return BinaryFormat::MachOFat;
        }
    }

    if header.len() >= 2 && &header[0..2] == b"MZ" {
        return BinaryFormat::PeCoff;
    }

    BinaryFormat::Unknown
}

/// Reads the first 64 bytes of a binary on disk and classifies its container format.
pub fn inspect_binary_file(path: &Path) -> io::Result<BinaryFormat> {
    let mut file = File::open(path)?;
    let mut buf = [0u8; 64];
    let n = file.read(&mut buf)?;
    Ok(detect_binary_format(&buf[..n]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_elf_macho_and_pe_headers() {
        assert_eq!(
            detect_binary_format(b"\x7fELF\x02\x01\x01\x00"),
            BinaryFormat::Elf64
        );
        assert_eq!(
            detect_binary_format(b"\x7fELF\x01\x01\x01\x00"),
            BinaryFormat::Elf32
        );
        assert_eq!(
            detect_binary_format(&0xfeed_facf_u32.to_le_bytes()),
            BinaryFormat::MachO64
        );
        assert_eq!(
            detect_binary_format(&0xcafe_babe_u32.to_be_bytes()),
            BinaryFormat::MachOFat
        );
        assert_eq!(detect_binary_format(b"MZ\x90\x00"), BinaryFormat::PeCoff);
        assert_eq!(detect_binary_format(b"hello"), BinaryFormat::Unknown);
    }

    #[test]
    fn current_test_executable_matches_host_os_format() {
        let exe = std::env::current_exe().expect("current_exe available");
        let fmt = inspect_binary_file(&exe).expect("readable test binary");

        #[cfg(target_os = "macos")]
        assert!(matches!(
            fmt,
            BinaryFormat::MachO64 | BinaryFormat::MachOFat
        ));

        #[cfg(target_os = "linux")]
        assert!(matches!(fmt, BinaryFormat::Elf64 | BinaryFormat::Elf32));

        #[cfg(target_os = "windows")]
        assert_eq!(fmt, BinaryFormat::PeCoff);
    }
}
