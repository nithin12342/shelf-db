// Timestamp: 2026-12-20_20-19-53 +05:30
// lsp/huge_pages_linux.rs - madvise(MADV_HUGEPAGE) prefault adapter (F20).

use super::HugePageError;
use std::ffi::c_void;

const MADV_HUGEPAGE: i32 = 14;

extern "C" {
    fn madvise(addr: *mut c_void, length: usize, advice: i32) -> i32;
}

/// Ask the Linux kernel to use transparent huge pages for the arena region.
pub(super) fn prefault(ptr: *mut u8, len: usize) -> Result<usize, HugePageError> {
    if len == 0 {
        return Err(HugePageError::InvalidArgument("prefault length must be above zero"));
    }
    if ptr.is_null() {
        return Err(HugePageError::InvalidArgument("prefault pointer must not be null"));
    }
    let code = unsafe { madvise(ptr.cast(), len, MADV_HUGEPAGE) };
    if code == 0 {
        Ok(len)
    } else {
        Err(HugePageError::Unsupported {
            reason: format!("madvise(MADV_HUGEPAGE) failed with errno {code}"),
        })
    }
}
