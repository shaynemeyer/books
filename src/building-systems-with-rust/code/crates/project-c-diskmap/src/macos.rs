//! macOS-specific metadata, APFS clone detection, and volume queries using
//! `std::os::macos` and `libc`.

use crate::{ApfsCloneInfo, BsdFlags, FileMetadata, VolumeInfo};
use std::ffi::{CStr, CString};
use std::fs;
use std::io;
use std::mem::MaybeUninit;
use std::os::macos::fs::MetadataExt;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

// From macOS `<sys/stat.h>` / `chflags(2)`.
const UF_IMMUTABLE: u32 = libc::UF_IMMUTABLE;
const UF_COMPRESSED: u32 = libc::UF_COMPRESSED;
const UF_HIDDEN: u32 = libc::UF_HIDDEN;
const SF_DATALESS: u32 = 0x4000_0000;

// From macOS `<sys/attr.h>` and `<sys/stat.h>` (`getattrlist(2)`).
const ATTR_BIT_MAP_COUNT: u16 = 5;
const ATTR_CMN_RETURNED_ATTRS: u32 = 0x8000_0000;
const ATTR_CMNEXT_CLONEID: u32 = 0x0000_0100;
const ATTR_CMNEXT_EXT_FLAGS: u32 = 0x0000_0200;
const ATTR_CMNEXT_CLONE_REFCNT: u32 = 0x0000_1000;

const FSOPT_NOFOLLOW: u32 = 0x0000_0001;
const FSOPT_PACK_INVAL_ATTRS: u32 = 0x0000_0008;
const FSOPT_ATTR_CMN_EXTENDED: u32 = 0x0000_0020;

const EF_MAY_SHARE_BLOCKS: u64 = 0x0000_0001;
const EF_IS_SPARSE: u64 = 0x0000_0010;
const EF_SHARES_ALL_BLOCKS: u64 = 0x0000_0040;

pub(crate) fn inspect_file(path: &Path) -> io::Result<FileMetadata> {
    let meta = fs::symlink_metadata(path)?;
    let raw_flags = meta.st_flags();
    let clone = if meta.is_file() {
        query_apfs_clone_info(path).unwrap_or_default()
    } else {
        ApfsCloneInfo::default()
    };

    Ok(FileMetadata {
        logical_bytes: meta.st_size(),
        // `st_blocks` is always measured in 512-byte blocks on Darwin/POSIX.
        physical_bytes: meta.st_blocks().saturating_mul(512),
        block_size: meta.st_blksize(),
        inode: Some(meta.st_ino()),
        device_id: Some(meta.st_dev()),
        hard_links: meta.st_nlink(),
        flags: BsdFlags {
            compressed: raw_flags & UF_COMPRESSED != 0,
            hidden: raw_flags & UF_HIDDEN != 0,
            immutable: raw_flags & UF_IMMUTABLE != 0,
            dataless: raw_flags & SF_DATALESS != 0,
        },
        clone,
    })
}

/// Queries APFS clone ID, extended sharing flags, and clone refcount via
/// `getattrlist(2)`.
///
/// Layout returned by `getattrlist(2)` when requesting `ATTR_CMN_RETURNED_ATTRS`
/// together with `ATTR_CMNEXT_{CLONEID, EXT_FLAGS, CLONE_REFCNT}` and
/// `FSOPT_NOFOLLOW | FSOPT_ATTR_CMN_EXTENDED | FSOPT_PACK_INVAL_ATTRS`
/// (every attribute is 4-byte aligned per `getattrlist(2)`):
/// - `0..4`:   `u32` total returned byte length (44 bytes)
/// - `4..24`:  `attribute_set_t` (`5 * u32`; `forkattr` bitmask is at `20..24`)
/// - `24..32`: `u64` `ATTR_CMNEXT_CLONEID`
/// - `32..40`: `u64` `ATTR_CMNEXT_EXT_FLAGS`
/// - `40..44`: `u32` `ATTR_CMNEXT_CLONE_REFCNT`
fn query_apfs_clone_info(path: &Path) -> io::Result<ApfsCloneInfo> {
    let c_path = CString::new(path.as_os_str().as_bytes())
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))?;

    let mut req = libc::attrlist {
        bitmapcount: ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: ATTR_CMN_RETURNED_ATTRS,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: ATTR_CMNEXT_CLONEID | ATTR_CMNEXT_EXT_FLAGS | ATTR_CMNEXT_CLONE_REFCNT,
    };

    // 4-byte aligned stack buffer large enough for the 44-byte packed reply.
    #[repr(C, align(4))]
    struct AttrBuf([u8; 64]);

    let mut buf = AttrBuf([0_u8; 64]);
    let options = FSOPT_NOFOLLOW | FSOPT_ATTR_CMN_EXTENDED | FSOPT_PACK_INVAL_ATTRS;

    // SAFETY: `c_path` is a valid NUL-terminated C string, `req` is an
    // initialized `libc::attrlist`, and `buf.0` is a 4-byte aligned 64-byte
    // writable buffer.
    let rc = unsafe {
        libc::getattrlist(
            c_path.as_ptr(),
            (&raw mut req).cast(),
            buf.0.as_mut_ptr().cast(),
            buf.0.len(),
            options,
        )
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }

    let bytes = &buf.0;
    let returned_len = u32::from_ne_bytes(bytes[0..4].try_into().unwrap()) as usize;
    if returned_len < 44 {
        return Ok(ApfsCloneInfo::default());
    }

    let returned_ext = u32::from_ne_bytes(bytes[20..24].try_into().unwrap());
    let clone_id = if returned_ext & ATTR_CMNEXT_CLONEID != 0 {
        Some(u64::from_ne_bytes(bytes[24..32].try_into().unwrap()))
    } else {
        None
    };
    let ext_flags = if returned_ext & ATTR_CMNEXT_EXT_FLAGS != 0 {
        u64::from_ne_bytes(bytes[32..40].try_into().unwrap())
    } else {
        0
    };
    let clone_refcount = if returned_ext & ATTR_CMNEXT_CLONE_REFCNT != 0 {
        Some(u32::from_ne_bytes(bytes[40..44].try_into().unwrap()))
    } else {
        None
    };

    Ok(ApfsCloneInfo {
        clone_id,
        may_share_blocks: ext_flags & EF_MAY_SHARE_BLOCKS != 0,
        shares_all_blocks: ext_flags & EF_SHARES_ALL_BLOCKS != 0,
        is_sparse_extent: ext_flags & EF_IS_SPARSE != 0,
        clone_refcount,
    })
}

pub(crate) fn inspect_volume(path: &Path) -> io::Result<VolumeInfo> {
    let c_path = CString::new(path.as_os_str().as_bytes())
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))?;

    let mut stat = MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `c_path` is a valid NUL-terminated C string and `stat.as_mut_ptr()`
    // points to writable storage for `libc::statfs`.
    let rc = unsafe { libc::statfs(c_path.as_ptr(), stat.as_mut_ptr()) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `statfs(2)` returned `0`, guaranteeing that `stat` is initialized.
    let stat = unsafe { stat.assume_init() };

    let block_size = u64::from(stat.f_bsize);
    let total_bytes = stat.f_blocks.saturating_mul(block_size);
    let available_bytes = stat.f_bavail.saturating_mul(block_size);

    // SAFETY: The kernel guarantees NUL-terminated ASCII/UTF-8 strings inside
    // `f_fstypename` and `f_mntonname`.
    let fs_type = unsafe { CStr::from_ptr(stat.f_fstypename.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    // SAFETY: `f_mntonname` is NUL-terminated by `statfs(2)`.
    let mount_point = unsafe { CStr::from_ptr(stat.f_mntonname.as_ptr()) }
        .to_string_lossy()
        .into_owned();

    Ok(VolumeInfo {
        fs_type,
        mount_point,
        block_size,
        total_bytes,
        available_bytes,
    })
}
