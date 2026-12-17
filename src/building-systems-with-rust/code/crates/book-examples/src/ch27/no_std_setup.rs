//! Section 27.2: Setting up dual-mode (`no_std` + optional `std`/`alloc`)
//! libraries using fixed-capacity buffers and `core`-only logic.

/// A fixed-capacity ring buffer that keeps the most recent `N` samples with
/// zero heap allocation, suitable for `#![no_std]` sensor firmware or host
/// libraries alike.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleRing<T: Copy, const N: usize> {
    slots: [Option<T>; N],
    head: usize,
    len: usize,
}

impl<T: Copy, const N: usize> SampleRing<T, N> {
    /// Creates an empty ring buffer.
    pub const fn new() -> Self {
        Self {
            slots: [None; N],
            head: 0,
            len: 0,
        }
    }

    /// Pushes one sample, overwriting the oldest entry once `N` items are stored.
    pub fn push(&mut self, value: T) {
        if N == 0 {
            return;
        }
        let write_idx = (self.head + self.len) % N;
        self.slots[write_idx] = Some(value);
        if self.len < N {
            self.len += 1;
        } else {
            self.head = (self.head + 1) % N;
        }
    }

    /// Pops the oldest sample in FIFO order.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 || N == 0 {
            return None;
        }
        let item = self.slots[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        item
    }

    /// Returns the number of stored samples.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the ring contains no samples.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T: Copy, const N: usize> Default for SampleRing<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Encodes a compact 6-byte big-endian telemetry packet into a caller-provided
/// slice, returning the number of bytes written (`core`-only, zero allocation).
pub fn encode_telemetry_into(sensor_id: u16, reading_mv: u32, dst: &mut [u8]) -> Option<usize> {
    if dst.len() < 6 {
        return None;
    }
    dst[0..2].copy_from_slice(&sensor_id.to_be_bytes());
    dst[2..6].copy_from_slice(&reading_mv.to_be_bytes());
    Some(6)
}

/// Decodes a 6-byte big-endian telemetry packet without allocating.
pub fn decode_telemetry(src: &[u8]) -> Option<(u16, u32)> {
    let header: [u8; 2] = src.get(0..2)?.try_into().ok()?;
    let payload: [u8; 4] = src.get(2..6)?.try_into().ok()?;
    Some((u16::from_be_bytes(header), u32::from_be_bytes(payload)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_ring_overwrites_oldest_without_allocating() {
        let mut ring = SampleRing::<u16, 3>::new();
        assert!(ring.is_empty());
        ring.push(10);
        ring.push(20);
        ring.push(30);
        ring.push(40); // overwrites 10
        assert_eq!(ring.len(), 3);
        assert_eq!(ring.pop(), Some(20));
        assert_eq!(ring.pop(), Some(30));
        assert_eq!(ring.pop(), Some(40));
        assert_eq!(ring.pop(), None);
    }

    #[test]
    fn slice_codec_round_trips_in_core_only_buffer() {
        let mut wire = [0_u8; 8];
        let written = encode_telemetry_into(0x0104, 3_305, &mut wire).unwrap();
        assert_eq!(written, 6);
        assert_eq!(decode_telemetry(&wire[..written]), Some((0x0104, 3_305)));
        assert_eq!(encode_telemetry_into(1, 2, &mut [0_u8; 4]), None);
    }
}
