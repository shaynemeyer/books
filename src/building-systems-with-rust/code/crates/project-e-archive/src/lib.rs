//! Project E (`archive`): safe Rust FFI wrapper around Zstandard (`zstd-sys`).
//!
//! Wraps libzstd's opaque `ZSTD_CCtx` and `ZSTD_DCtx` handles with RAII `Drop`,
//! `Send` + `!Sync` concurrency invariants, automatic post-error session reset,
//! frame header sizing (`ZSTD_getFrameContentSize`), streaming `Read`/`Write`
//! adapters, and panic-safe C-ABI callback trampolines.

pub mod c_api;
pub mod callback;
pub mod error;
pub mod frame;
pub mod stream;

pub use c_api::{LinkMode, archive_c_frame_content_size, archive_c_version_number, link_mode};
pub use callback::{
    ReadCallback, WriteCallback, decompress_via_callbacks, decompress_with_closures,
};
pub use error::ArchiveError;
pub use frame::{
    ContentSize, FrameInfo, compress_bytes, decompress_bytes, inspect_frame, inspect_frame_header,
    zstd_version, zstd_version_number,
};
pub use stream::{Compressor, Decoder, Decompressor, Encoder, EndDirective, StreamProgress};

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read, Write};

    use super::*;

    #[test]
    fn reports_linked_zstd_version_and_round_trips_bytes() {
        if link_mode() == LinkMode::BundledStatic {
            assert_eq!(zstd_version(), "1.5.7");
            assert_eq!(zstd_version_number(), 10_507);
        }

        let payload = b"systems programming with rust and zstd\n".repeat(128);
        let compressed = compress_bytes(&payload, 3).unwrap();
        assert!(compressed.len() < payload.len() / 5);

        let info = inspect_frame(&compressed).unwrap();
        assert_eq!(info.compressed_size, compressed.len());
        assert_eq!(info.content_size, ContentSize::Known(payload.len() as u64));

        let restored = decompress_bytes(&compressed).unwrap();
        assert_eq!(restored, payload);
    }

    #[test]
    fn streaming_encoder_and_decoder_work_over_arbitrary_chunks() {
        let original: Vec<u8> = (0..50_000u32)
            .flat_map(|i| format!("row,{i},ok\n").into_bytes())
            .collect();

        let mut encoder = Encoder::new(Vec::new(), 3).unwrap();
        for chunk in original.chunks(137) {
            encoder.write_all(chunk).unwrap();
        }
        let compressed = encoder.finish().unwrap();

        let info = inspect_frame(&compressed).unwrap();
        assert_eq!(info.compressed_size, compressed.len());
        assert_eq!(info.content_size, ContentSize::Unknown);

        let mut decoder = Decoder::new(Cursor::new(compressed)).unwrap();
        let mut decoded = Vec::new();
        let mut small = [0u8; 97];
        loop {
            let n = decoder.read(&mut small).unwrap();
            if n == 0 {
                break;
            }
            decoded.extend_from_slice(&small[..n]);
        }
        assert_eq!(decoded, original);
    }

    #[test]
    fn decompressor_recovers_cleanly_after_corrupt_frame() {
        let mut dctx = Decompressor::new().unwrap();
        let mut out = [0u8; 64];

        let err = dctx
            .decompress_chunk(b"definitely not zstd", &mut out)
            .unwrap_err();
        assert!(matches!(err, ArchiveError::Zstd { .. }));

        // Session was reset automatically on error; reusing `dctx` for valid data is sound.
        let valid = compress_bytes(b"recovered cleanly", 1).unwrap();
        let progress = dctx.decompress_chunk(&valid, &mut out).unwrap();
        assert_eq!(progress.remaining, 0);
        assert_eq!(&out[..progress.written], b"recovered cleanly");
    }

    #[test]
    fn callback_trampoline_streams_and_catches_rust_panics() {
        let payload = b"callback line\n".repeat(400);
        let compressed = compress_bytes(&payload, 3).unwrap();

        let mut cursor = Cursor::new(compressed.as_slice());
        let mut out = Vec::new();
        let written = decompress_with_closures(
            |buf| {
                let max = buf.len().min(64);
                cursor.read(&mut buf[..max])
            },
            |chunk| {
                out.extend_from_slice(chunk);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(written as usize, payload.len());
        assert_eq!(out, payload);

        let mut cursor2 = Cursor::new(compressed.as_slice());
        let panic_err = decompress_with_closures(
            |buf| {
                let max = buf.len().min(64);
                cursor2.read(&mut buf[..max])
            },
            |_chunk| -> Result<(), std::io::Error> { panic!("sink blew up") },
        )
        .unwrap_err();
        assert!(matches!(
            panic_err,
            ArchiveError::CallbackPanicked(ref msg) if msg == "sink blew up"
        ));
    }

    #[test]
    fn handles_are_send_across_threads() {
        let payload = b"moved compressor and decompressor".repeat(64);
        let compressed = std::thread::spawn(move || {
            let mut c = Compressor::new(3).unwrap();
            let mut out = vec![0u8; 4096];
            let p = c
                .compress_chunk(&payload, &mut out, EndDirective::End)
                .unwrap();
            out.truncate(p.written);
            out
        })
        .join()
        .unwrap();

        let restored = std::thread::spawn(move || decompress_bytes(&compressed).unwrap())
            .join()
            .unwrap();
        assert_eq!(restored, b"moved compressor and decompressor".repeat(64));
    }

    #[test]
    fn rejects_corrupt_header_and_truncated_stream() {
        assert!(matches!(
            inspect_frame(b"bad"),
            Err(ArchiveError::InvalidFrameHeader)
        ));

        let compressed = compress_bytes(b"hello world".repeat(50).as_slice(), 3).unwrap();
        let truncated = &compressed[..compressed.len() / 2];
        assert!(matches!(
            decompress_bytes(truncated),
            Err(ArchiveError::TruncatedFrame)
        ));
    }

    #[test]
    fn reports_link_mode_and_exposes_c_abi_header_inspection() {
        let expected = if cfg!(feature = "system-zstd") {
            LinkMode::System
        } else {
            LinkMode::BundledStatic
        };
        assert_eq!(link_mode(), expected);
        assert_eq!(archive_c_version_number(), zstd_version_number());

        let payload = b"header sizing payload\n".repeat(100);
        let compressed = compress_bytes(&payload, 3).unwrap();
        // Only the first 18 bytes are needed to inspect the frame header.
        let header_slice = &compressed[..compressed.len().min(18)];
        assert_eq!(
            inspect_frame_header(header_slice).unwrap(),
            ContentSize::Known(payload.len() as u64)
        );

        let mut out_size = 0u64;
        let rc = unsafe {
            archive_c_frame_content_size(
                header_slice.as_ptr(),
                header_slice.len(),
                &raw mut out_size,
            )
        };
        assert_eq!(rc, 0);
        assert_eq!(out_size, payload.len() as u64);
        assert_eq!(
            unsafe { archive_c_frame_content_size(core::ptr::null(), 0, &raw mut out_size) },
            -1
        );
    }

    #[test]
    fn miri_safe_c_api_null_guards_and_error_paths() {
        // Exercises the pure-Rust FFI boundary guards and error types without
        // invoking compiled C libzstd symbols, so Miri can verify them directly.
        let mut out_size = 0xDEAD_BEEF_u64;
        assert_eq!(
            unsafe { archive_c_frame_content_size(core::ptr::null(), 18, &raw mut out_size) },
            -1
        );
        assert_eq!(
            unsafe { archive_c_frame_content_size(b"abc".as_ptr(), 3, core::ptr::null_mut()) },
            -1
        );
        assert_eq!(
            unsafe { archive_c_frame_content_size(b"abc".as_ptr(), 0, &raw mut out_size) },
            -1
        );
        // Unchanged out-parameter proves no stray write occurred on error.
        assert_eq!(out_size, 0xDEAD_BEEF_u64);
        assert!(
            ArchiveError::TruncatedFrame
                .to_string()
                .contains("before frame completion")
        );
    }
}
