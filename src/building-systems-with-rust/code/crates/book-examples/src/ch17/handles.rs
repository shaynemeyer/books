//! Section 17.2: File handles, descriptors, positional I/O, and advisory locks.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// Demonstrates that `File::try_clone` duplicates the descriptor referring to
/// the *same* kernel open file description — so both handles share one cursor.
pub fn shared_cursor_demo(path: &Path) -> io::Result<(String, String)> {
    let mut f1 = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    f1.write_all(b"AABB")?;
    f1.seek(SeekFrom::Start(0))?;

    let mut f2 = f1.try_clone()?;

    let mut first = [0_u8; 2];
    let mut second = [0_u8; 2];
    f1.read_exact(&mut first)?;
    // `f2` advances from offset 2 because it shares the open file description!
    f2.read_exact(&mut second)?;

    Ok((
        String::from_utf8_lossy(&first).into_owned(),
        String::from_utf8_lossy(&second).into_owned(),
    ))
}

/// Reads `buf.len()` bytes starting at `offset` without moving the file cursor.
pub fn read_at_offset(file: &File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(buf, offset)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut filled = 0;
        while filled < buf.len() {
            let n = file.seek_read(&mut buf[filled..], offset + filled as u64)?;
            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "unexpected EOF in seek_read",
                ));
            }
            filled += n;
        }
        Ok(())
    }
}

/// Acquires an exclusive OS advisory lock (`File::try_lock`, stabilized in Rust
/// 1.89) on one handle and verifies a second handle observes `WouldBlock`.
pub fn advisory_lock_conflict(path: &Path) -> io::Result<bool> {
    let first = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    first.try_lock().map_err(|e| match e {
        TryLockError::Error(io_err) => io_err,
        TryLockError::WouldBlock => io::Error::new(io::ErrorKind::WouldBlock, "locked"),
    })?;

    let second = OpenOptions::new().read(true).write(true).open(path)?;
    let blocked = matches!(second.try_lock(), Err(TryLockError::WouldBlock));
    first.unlock()?;
    Ok(blocked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_path(label: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("ch17-handles-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn try_clone_shares_seek_offset_while_separate_open_does_not() {
        let path = temp_path("cursor");
        let (a, b) = shared_cursor_demo(&path).unwrap();
        assert_eq!(a, "AA");
        assert_eq!(b, "BB");

        // Independent `File::open` gets its own open file description at offset 0.
        let mut independent = File::open(&path).unwrap();
        let mut head = [0_u8; 2];
        independent.read_exact(&mut head).unwrap();
        assert_eq!(&head, b"AA");
        drop(independent);

        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn positional_read_at_does_not_move_cursor() {
        let path = temp_path("pread");
        fs::write(&path, b"0123456789").unwrap();

        let mut file = File::open(&path).unwrap();
        let mut slice = [0_u8; 4];
        read_at_offset(&file, 4, &mut slice).unwrap();
        assert_eq!(&slice, b"4567");

        // On Unix `pread` leaves the file cursor untouched at 0.
        if cfg!(unix) {
            assert_eq!(file.stream_position().unwrap(), 0);
        }
        drop(file);

        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn try_lock_rejects_second_exclusive_holder() {
        let path = temp_path("lock");
        assert!(advisory_lock_conflict(&path).unwrap());
        fs::remove_file(&path).unwrap();
    }
}
