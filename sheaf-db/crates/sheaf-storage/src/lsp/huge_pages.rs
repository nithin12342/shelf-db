// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/huge_pages.rs - huge-page prefault helper with a real platform result (F20).
//
// Reduces TLB misses on large arenas. The platform adapter reports the real
// operating system result. An unavailable privilege is an explicit error, not
// a silent no-op.

use std::fmt;

#[cfg(windows)]
#[path = "huge_pages_windows.rs"]
mod huge_pages_windows;
#[cfg(target_os = "linux")]
#[path = "huge_pages_linux.rs"]
mod huge_pages_linux;

/// Why a huge-page prefault did not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HugePageError {
    Unsupported { reason: String },
    InvalidArgument(&'static str),
}

impl fmt::Display for HugePageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported { reason } => write!(f, "huge pages unsupported: {reason}"),
            Self::InvalidArgument(detail) => write!(f, "invalid argument: {detail}"),
        }
    }
}

impl std::error::Error for HugePageError {}

/// Result of one successful prefault.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HugePageOutcome {
    pub bytes: usize,
}

/// Try to prefault the arena region with huge pages.
pub fn try_prefault_arena(ptr: *mut u8, len: usize) -> Result<HugePageOutcome, HugePageError> {
    #[cfg(windows)]
    {
        let bytes = huge_pages_windows::prefault(ptr, len)?;
        Ok(HugePageOutcome { bytes })
    }
    #[cfg(target_os = "linux")]
    {
        let bytes = huge_pages_linux::prefault(ptr, len)?;
        Ok(HugePageOutcome { bytes })
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (ptr, len);
        Err(HugePageError::Unsupported {
            reason: format!("huge pages are not supported on {}", std::env::consts::OS),
        })
    }
}

/// Compatibility wrapper. The result is ignored here, and callers that must
/// observe the platform cause call `try_prefault_arena`.
pub fn prefault_arena(ptr: *mut u8, len: usize) {
    let _ = try_prefault_arena(ptr, len);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_small_requests_are_explicit() {
        let error = try_prefault_arena(std::ptr::null_mut(), 0).expect_err("empty length");
        assert!(matches!(error, HugePageError::InvalidArgument(_)));
        #[cfg(windows)]
        {
            let mut buffer = vec![0u8; 1024];
            let error = try_prefault_arena(buffer.as_mut_ptr(), buffer.len()).expect_err("too small");
            assert!(matches!(error, HugePageError::Unsupported { .. }));
        }
    }
}
