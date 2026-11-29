//! backends - adapter selection and the native ABI version gate.
//!
//! No adapter is handed to an application until the linked native tiers
//! report the ABI version that this crate expects. A mismatch is a named
//! result, never a silent fallback.

use crate::storage::StorageBackend;

/// Outcome of the ABI version gate. Every variant is explicit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiStatus {
    /// At least one native tier linked and every linked tier matched.
    Verified {
        kernel: Option<u32>,
        storage: Option<u32>,
        wal: Option<u32>,
    },
    /// No native tier linked. The pure Rust fallbacks are in use.
    Fallback { tier: &'static str },
    /// A linked tier reported another version. Do not use that adapter.
    Mismatch {
        tier: &'static str,
        expected: u32,
        observed: u32,
    },
}

impl AbiStatus {
    /// True when no linked tier reported a version mismatch.
    pub fn is_usable(self) -> bool {
        !matches!(self, AbiStatus::Mismatch { .. })
    }
}

/// Read the ABI version of each linked tier.
///
/// The version calls are safe to make once at adapter setup. They read a
/// constant from the native library and take no pointers.
pub fn verify_abi() -> AbiStatus {
    let expected = crate::ABI_VERSION;

    let kernel: Option<u32> = {
        #[cfg(sheaf_native_kernel)]
        {
            Some(unsafe { crate::abi::sheaf_kernel_abi_version() })
        }
        #[cfg(not(sheaf_native_kernel))]
        {
            None
        }
    };
    let storage: Option<u32> = {
        #[cfg(sheaf_native_storage)]
        {
            Some(unsafe { crate::storage::ffi::sheaf_storage_abi_version() })
        }
        #[cfg(not(sheaf_native_storage))]
        {
            None
        }
    };
    let wal: Option<u32> = {
        #[cfg(sheaf_native_wal)]
        {
            Some(unsafe { crate::wal::ffi::sheaf_wal_abi_version() })
        }
        #[cfg(not(sheaf_native_wal))]
        {
            None
        }
    };

    for (tier, observed) in [
        ("kernel", kernel),
        ("storage", storage),
        ("wal", wal),
    ] {
        if let Some(observed) = observed {
            if observed != expected {
                return AbiStatus::Mismatch {
                    tier,
                    expected,
                    observed,
                };
            }
        }
    }

    if kernel.is_none() && storage.is_none() && wal.is_none() {
        return AbiStatus::Fallback { tier: "all" };
    }

    AbiStatus::Verified {
        kernel,
        storage,
        wal,
    }
}

/// Return an error when the ABI gate fails. Call this before `storage()`.
pub fn require_abi() -> Result<(), AbiStatus> {
    let status = verify_abi();
    if status.is_usable() {
        Ok(())
    } else {
        Err(status)
    }
}

/// Select the storage adapter for this build.
///
/// Production callers must call `require_abi()` first. This selector keeps
/// its original signature so existing callers are unchanged.
pub fn storage() -> Box<dyn StorageBackend> {
    #[cfg(sheaf_native_storage)]
    {
        Box::new(crate::storage::NativeStorage)
    }
    #[cfg(not(sheaf_native_storage))]
    {
        Box::new(crate::storage::FallbackStorage)
    }
}

/// Select the storage adapter only after the ABI gate passes.
pub fn checked_storage() -> Result<Box<dyn StorageBackend>, AbiStatus> {
    require_abi()?;
    Ok(storage())
}
