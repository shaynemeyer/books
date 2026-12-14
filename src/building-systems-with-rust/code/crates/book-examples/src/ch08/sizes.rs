//! Section 8.6: const generics.
//!
//! The length is part of the type:
//!
//! ```compile_fail,E0308
//! use book_examples::ch08::sizes::Recent;
//! let mut recent = Recent::<3>::empty();
//! recent = Recent::<4>::empty();
//! ```
//!
//! It has to be known when the program is compiled:
//!
//! ```compile_fail,E0435
//! use book_examples::ch08::sizes::Recent;
//! let size = 3;
//! let recent = Recent::<size>::empty();
//! ```
//!
//! Sometimes nothing says which length is meant:
//!
//! ```compile_fail,E0284
//! use book_examples::ch08::sizes::Recent;
//! let recent = Recent::empty();
//! ```
//!
//! A calculation needs braces:
//!
//! ```compile_fail
//! use book_examples::ch08::sizes::field;
//! const LEN: usize = 2;
//! let found = field::<LEN + 1>(b"ERROR", 0);
//! ```
//!
//! A parameter can't be part of a calculation in a type:
//!
//! ```compile_fail
//! fn longer<const N: usize>(bytes: [u8; N]) -> [u8; N + 1] { todo!() }
//! ```
//!
//! Without `const`, `N` is a type parameter:
//!
//! ```compile_fail,E0404
//! struct Recent<N: usize> { added: N }
//! ```
//!
//! Text isn't allowed:
//!
//! ```compile_fail
//! struct Named<const NAME: &'static str>;
//! ```
//!
//! An empty `Recent` is refused when the program is built:
//!
//! ```compile_fail,E0080
//! use book_examples::ch08::sizes::Recent;
//! let recent = Recent::<0>::empty();
//! ```

/// Copies `N` bytes, beginning at `start`, or returns `None` if there are too few.
pub fn field<const N: usize>(bytes: &[u8], start: usize) -> Option<[u8; N]> {
    bytes.get(start..)?.first_chunk().copied()
}

/// Reads the version and the number of entries from the start of a file.
pub fn read_header(bytes: &[u8]) -> Option<(u16, u32)> {
    let version = u16::from_le_bytes(field(bytes, 0)?);
    let entries = u32::from_le_bytes(field(bytes, 2)?);
    Some((version, entries))
}

/// The last `N` response times, in milliseconds.
pub struct Recent<const N: usize> {
    times: [u32; N],
    added: usize,
}

impl<const N: usize> Recent<N> {
    /// Makes one that holds no times yet.
    pub fn empty() -> Recent<N> {
        const { assert!(N > 0, "Recent needs room for a time") };
        Recent {
            times: [0; N],
            added: 0,
        }
    }

    /// Adds a time, in place of the oldest one if all `N` places are taken.
    pub fn add(&mut self, time: u32) {
        self.times[self.added % N] = time;
        self.added += 1;
    }

    /// Returns the times, in no particular order.
    pub fn times(&self) -> &[u32] {
        &self.times[..self.added.min(N)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_length_comes_from_the_context() {
        assert_eq!(read_header(&[1, 0, 44, 1, 0, 0]), Some((1, 300)));
        assert_eq!(read_header(&[1, 0, 44]), None);
        assert_eq!(read_header(&[]), None);
    }

    #[test]
    fn the_length_can_be_written_in_the_call() {
        const LEN: usize = 2;
        assert_eq!(field::<3>(b"ERROR", 0), Some(*b"ERR"));
        assert_eq!(field::<LEN>(b"ERROR", 0), Some(*b"ER"));
        assert_eq!(field::<{ LEN + 1 }>(b"ERROR", 0), Some(*b"ERR"));
    }

    #[test]
    fn the_oldest_time_is_replaced() {
        let mut recent = Recent::<3>::empty();
        assert!(recent.times().is_empty());
        recent.add(120);
        assert_eq!(recent.times(), [120]);
        for time in [85, 430, 97] {
            recent.add(time);
        }
        assert_eq!(recent.times(), [97, 85, 430]);
    }

    #[test]
    fn everything_is_stored_in_place() {
        assert_eq!(size_of::<Recent<100>>(), 400 + size_of::<usize>());
    }
}
