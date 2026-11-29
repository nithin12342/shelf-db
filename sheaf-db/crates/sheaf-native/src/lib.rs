//! sheaf-native - the boundary between Rust orchestration and the native tiers.
//!
//! Architecture (dependency inversion):
//!
//! ```text
//! engine / query code
//!        |  depends on the trait only
//!        v
//! kernel::KernelBackend  (port)
//!        |---------------------------|
//!        v                           v
//! kernel::native::NativeKernel   kernel::fallback::FallbackKernel
//! (C++23 library via C ABI)      (pure Rust, always available)
//! ```
//!
//! build.rs activates the native adapter when it finds zig, clang++, or g++.
//! Without a toolchain the fallback keeps the whole workspace buildable and
//! testable. Both adapters implement identical mathematics, and the parity
//! tests in tests/ compare them against an independent naive reference.

pub mod kernel;
pub mod codec;
pub mod math;
pub mod ebpf;
pub mod storage;
pub mod wal;
pub mod backends;
pub mod hypercell;
pub mod committed_records;

/// Expected ABI version for every native tier. Must match SHEAF_ABI_VERSION
/// in native/include/sheaf_kernel.h, sheaf_storage.h, and sheaf_wal.h.
pub const ABI_VERSION: u32 = 1;

/// Canonical source label for a backend name. Every port uses this so the
/// query output reports one of four stable values.
pub fn source_label(name: &'static str) -> &'static str {
    match name {
        "cpp23-native" => "cpp23",
        "zig-native" => "zig",
        "c11-native" => "c11",
        _ => "rust-fallback",
    }
}

#[cfg(sheaf_native_kernel)]
pub mod abi;

/// True when this build links the compiled C++23 kernel library.
pub const fn native_kernel_linked() -> bool {
    cfg!(sheaf_native_kernel)
}

/// True when this build links the compiled Zig storage library.
pub const fn native_storage_linked() -> bool {
    cfg!(sheaf_native_storage)
}

/// True when this build links the compiled C11 WAL library.
pub const fn native_wal_linked() -> bool {
    cfg!(sheaf_native_wal)
}