//! ABI version gate verification.
//!
//! The gate must report a usable status on this build and must reject a
//! mismatch. Every ShelfDB path that starts an adapter calls this first.

use sheaf_native::backends::{verify_abi, AbiStatus};

#[test]
fn abi_gate_reports_this_build() {
    let status = verify_abi();
    assert!(status.is_usable(), "ABI gate rejected this build: {status:?}");

    #[cfg(any(sheaf_native_kernel, sheaf_native_storage, sheaf_native_wal))]
    assert!(
        matches!(status, AbiStatus::Verified { .. }),
        "a linked native tier must report Verified: {status:?}"
    );

    #[cfg(not(any(sheaf_native_kernel, sheaf_native_storage, sheaf_native_wal)))]
    assert!(
        matches!(status, AbiStatus::Fallback { tier: "all" }),
        "a pure Rust build must report an explicit fallback: {status:?}"
    );
}

#[test]
fn abi_gate_rejects_mismatch() {
    let mismatch = AbiStatus::Mismatch {
        tier: "kernel",
        expected: sheaf_native::ABI_VERSION,
        observed: sheaf_native::ABI_VERSION + 1,
    };
    assert!(!mismatch.is_usable());
}

#[test]
fn abi_gate_accepts_matching_versions() {
    let verified = AbiStatus::Verified {
        kernel: Some(sheaf_native::ABI_VERSION),
        storage: Some(sheaf_native::ABI_VERSION),
        wal: Some(sheaf_native::ABI_VERSION),
    };
    assert!(verified.is_usable());
}
