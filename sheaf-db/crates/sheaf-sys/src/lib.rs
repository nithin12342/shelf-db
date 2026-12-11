// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Working HEAD at write time: ea1148c99581582512ff7ecfa194dac799d972e2
//
// Rust mirror of csrc/include/sheaf_abi.h. Field order and alignment form the
// ABI contract. build.rs produces libsheaf_native.a and emits link flags.

use std::ffi::c_void;

/// Canonical descriptor size from the ABI contract.
pub const SHEAF_CELL_DESCRIPTOR_SIZE: usize = 64;
/// Canonical descriptor alignment from the ABI contract.
pub const SHEAF_CELL_DESCRIPTOR_ALIGN: usize = 64;

/// Success code returned by every native entry point.
pub const SHEAF_ABI_OK: i32 = 0;

pub const SHEAF_PULLBACK_BACKEND_SCALAR: i32 = 0;
pub const SHEAF_PULLBACK_BACKEND_AVX2: i32 = 1;
pub const SHEAF_PULLBACK_BACKEND_AVX512: i32 = 2;

/// Mirror of the 64-byte, 64-byte-aligned C CellDescriptor.
#[repr(C, align(64))]
pub struct CellDescriptor {
    pub incidence_mask: u64,
    pub fiber_offset: u64,
    pub fiber_len: u32,
    pub dimension: u16,
    pub epoch_id: u16,
    pub boundary_csr_offset: u32,
    pub coboundary_csr_offset: u32,
    pub boundary_count: u16,
    pub coboundary_count: u16,
    pub cell_id: u32,
    pub cayley_param: [f32; 4],
    pub reserved: [u8; 8],
}

/// Mirror of the 64-byte C FiberSlabHeader.
#[repr(C)]
pub struct FiberSlabHeader {
    pub magic: u32,
    pub version: u32,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub cell_count: u64,
    pub descriptor_offset: u64,
    pub data_offset: u64,
    pub reserved: [u64; 2],
}

/// Mirror of the 64-byte C PullbackBatch.
#[repr(C)]
pub struct PullbackBatch {
    pub incidence_mask: u64,
    pub left_bits: *const u64,
    pub right_bits: *const u64,
    pub mask_scratch: *mut u64,
    pub out_positions: *mut u32,
    pub word_count: u32,
    pub out_capacity: u32,
    pub out_count: u32,
    pub flags: u32,
    pub reserved: [u32; 2],
}

/// Zero-copy slice descriptor. The pointer aliases slab storage.
#[repr(C)]
pub struct SlabSlice {
    pub ptr: *mut c_void,
    pub len: usize,
    pub byte_offset: u64,
}

/// Opaque native slab handle.
#[repr(C)]
pub struct SheafSlab {
    _private: [u8; 0],
}

extern "C" {
    pub fn sheaf_slab_alloc(size_bytes: usize, alignment: usize, out: *mut *mut SheafSlab) -> i32;
    pub fn sheaf_slab_free(slab: *mut SheafSlab) -> i32;
    pub fn sheaf_slab_slice(
        slab: *const SheafSlab,
        byte_offset: u64,
        len: usize,
        out: *mut SlabSlice,
    ) -> i32;
    pub fn sheaf_slab_init_header(
        slab: *mut SheafSlab,
        cell_count: u64,
        descriptor_offset: u64,
        data_offset: u64,
    ) -> i32;
    pub fn sheaf_slab_error_string(code: i32) -> *const i8;

    pub fn sheaf_pullback_intersect(
        a: *const u64,
        b: *const u64,
        word_count: usize,
        out: *mut u64,
    ) -> i32;
    pub fn sheaf_pullback_extract(
        bits: *const u64,
        word_count: usize,
        out: *mut u32,
        capacity: usize,
    ) -> usize;
    pub fn sheaf_pullback_batch(batch: *mut PullbackBatch) -> i32;
    pub fn sheaf_pullback_backend_id() -> i32;
    pub fn sheaf_pullback_backend_name() -> *const i8;

    pub fn sheaf_cayley_so2(params: *const f32, out: *mut f32) -> i32;
    pub fn sheaf_cayley_so3(params: *const f32, out: *mut f32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, size_of};

    #[test]
    fn descriptor_layout_and_cayley_ffi() {
        assert_eq!(size_of::<CellDescriptor>(), SHEAF_CELL_DESCRIPTOR_SIZE);
        assert_eq!(align_of::<CellDescriptor>(), SHEAF_CELL_DESCRIPTOR_ALIGN);
        assert_eq!(size_of::<FiberSlabHeader>(), 64);
        assert_eq!(size_of::<PullbackBatch>(), 64);

        let params: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
        let mut matrix = [0.0f32; 9];
        let status = unsafe { sheaf_cayley_so3(params.as_ptr(), matrix.as_mut_ptr()) };
        assert_eq!(status, SHEAF_ABI_OK);

        let generator = f64::from(params[2]) * f64::from(params[3]);
        let generator_sq = generator * generator;
        let denominator = 1.0 + generator_sq;
        let expected_diagonal = (1.0 - generator_sq) / denominator;
        let expected_weight = 2.0 / denominator;
        let expected_axis = expected_diagonal + expected_weight * generator_sq;
        assert!((f64::from(matrix[0]) - expected_diagonal).abs() < 1e-6);
        assert!((f64::from(matrix[1]) - expected_weight * generator).abs() < 1e-6);
        assert!((f64::from(matrix[3]) + expected_weight * generator).abs() < 1e-6);
        assert!((f64::from(matrix[4]) - expected_diagonal).abs() < 1e-6);
        assert!((f64::from(matrix[8]) - expected_axis).abs() < 1e-6);
    }
}
