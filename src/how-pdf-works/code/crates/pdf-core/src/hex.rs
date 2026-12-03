//! A canonical hex dump: offset, sixteen bytes in hex, then the same bytes as
//! printable ASCII. Same output on every operating system.

/// Format `bytes`, labelling the first byte with `base_offset`.
pub fn dump(bytes: &[u8], base_offset: u64) -> String {
    let mut out = String::new();
    for (row, chunk) in bytes.chunks(16).enumerate() {
        let offset = base_offset + (row * 16) as u64;
        out.push_str(&format!("{offset:08x}  "));
        for i in 0..16 {
            match chunk.get(i) {
                Some(b) => out.push_str(&format!("{b:02x} ")),
                None => out.push_str("   "),
            }
            if i == 7 {
                out.push(' ');
            }
        }
        out.push_str(" |");
        for &b in chunk {
            out.push(if (0x20..0x7f).contains(&b) { b as char } else { '.' });
        }
        out.push_str("|\n");
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_short_row() {
        assert_eq!(
            super::dump(b"%PDF-2.0\r", 0),
            "00000000  25 50 44 46 2d 32 2e 30  0d                       |%PDF-2.0.|\n"
        );
    }
}
