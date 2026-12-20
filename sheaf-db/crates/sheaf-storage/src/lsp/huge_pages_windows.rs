// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/huge_pages_windows.rs - real large-page probe and prefault attempt (F20).

use super::HugePageError;

const MEM_RESERVE: u32 = 0x2000;
const MEM_COMMIT: u32 = 0x1000;
const MEM_LARGE_PAGES: u32 = 0x2000_0000;
const PAGE_READWRITE: u32 = 0x04;
const LARGE_PAGE_BYTES: usize = 2 * 1024 * 1024;

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(address: *mut core::ffi::c_void, size: usize, kind: u32, protect: u32) -> *mut core::ffi::c_void;
    fn VirtualFree(address: *mut core::ffi::c_void, size: usize, kind: u32) -> i32;
    fn GetLastError() -> u32;
}

/// Prefault a page-aligned arena with Windows large pages. The requested
/// region must be able to accept a large-page commit. When the privilege is
/// absent the OS error is returned unchanged.
pub(super) fn prefault(ptr: *mut u8, len: usize) -> Result<usize, HugePageError> {
    if len == 0 {
        return Err(HugePageError::InvalidArgument("prefault length must be above zero"));
    }
    if len < LARGE_PAGE_BYTES {
        return Err(HugePageError::Unsupported {
            reason: format!("region of {len} bytes is smaller than one 2 MiB large page"),
        });
    }
    let pointer = if ptr.is_null() {
        unsafe {
            VirtualAlloc(
                std::ptr::null_mut(),
                LARGE_PAGE_BYTES,
                MEM_RESERVE | MEM_COMMIT | MEM_LARGE_PAGES,
                PAGE_READWRITE,
            )
        }
    } else {
        unsafe { VirtualAlloc(ptr.cast(), LARGE_PAGE_BYTES, MEM_COMMIT | MEM_LARGE_PAGES, PAGE_READWRITE) }
    };
    if pointer.is_null() {
        let code = unsafe { GetLastError() };
        return Err(HugePageError::Unsupported {
            reason: format!("large-page allocation failed with Windows error {code}"),
        });
    }
    if ptr.is_null() {
        unsafe {
            VirtualFree(pointer, 0, 0x8000);
        }
        Ok(LARGE_PAGE_BYTES)
    } else {
        Ok(LARGE_PAGE_BYTES)
    }
}
