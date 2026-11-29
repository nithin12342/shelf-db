//! Backend source reporting gate.
//!
//! Every adapter must report one of four canonical source labels. The label
//! appears in query diagnostics and in benchmark evidence.

use sheaf_native::kernel::{fallback::FallbackKernel, KernelBackend};
use sheaf_native::storage::{FallbackStorage, StorageBackend};
use sheaf_native::source_label;
use sheaf_native::wal::{FallbackWal, WalBackend};

#[test]
fn source_labels_are_canonical() {
    assert_eq!(source_label("cpp23-native"), "cpp23");
    assert_eq!(source_label("zig-native"), "zig");
    assert_eq!(source_label("c11-native"), "c11");
    assert_eq!(source_label("rust-fallback"), "rust-fallback");
    assert_eq!(source_label("unknown-adapter"), "rust-fallback");
}

#[test]
fn fallback_adapters_report_a_source() {
    let kernel = FallbackKernel;
    let storage = FallbackStorage;
    let dir = std::env::temp_dir();
    let tag = format!("sheaf_source_test_{}", std::process::id());
    let wal = FallbackWal::open(&dir.join(format!("{tag}.log")), &dir.join(format!("{tag}.hdr")))
        .expect("open fallback wal");

    assert_eq!(kernel.source(), "rust-fallback");
    assert_eq!(storage.source(), "rust-fallback");
    assert_eq!(wal.source(), "rust-fallback");
}
