// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D2. Rust mirror of the canonical systems ABI.
//
// Contract source: csrc/include/sheaf_abi.h. That file is read only for this
// task. Its `CellDescriptor` is 64 bytes, 64-byte aligned, with this exact
// field order. A change here must keep size, alignment, and every offset.
//
// Traceability: REQ-D2 -> SPEC-D2 -> FILE-D2 -> CELL_DESCRIPTOR -> VERIFY-D2.

/// ABI size of one cell descriptor, in bytes.
pub const ABI_SIZE: usize = 64usize;
/// ABI alignment of one cell descriptor, in bytes.
pub const ABI_ALIGN: usize = 64usize;
/// ABI version this struct mirrors.
pub const ABI_VERSION: u32 = 1u32;

/// Canonical cell descriptor shared with the native tier.
///
/// Field order, types, and padding match `CellDescriptor` in the C header.
/// Use `to_bytes` only for diagnostics. The hot path reads fields in place.
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellDescriptor {
    /// One u64 incidence word, bit per adjacent cell.
    pub incidence_mask: u64,
    /// Byte offset of this cell's fiber in the slab data area.
    pub fiber_offset: u64,
    /// Number of bytes in this cell's fiber.
    pub fiber_len: u32,
    /// Cell dimension. Zero is a face, one is a one-cell.
    pub dimension: u16,
    /// Epoch that published this descriptor.
    pub epoch_id: u16,
    /// Start of this cell's boundary ids in the boundary CSR array.
    pub boundary_csr_offset: u32,
    /// Start of this cell's coboundary ids in the coboundary CSR array.
    pub coboundary_csr_offset: u32,
    /// Number of boundary ids.
    pub boundary_count: u16,
    /// Number of coboundary ids.
    pub coboundary_count: u16,
    /// Stable cell identifier.
    pub cell_id: u32,
    /// Closed-form Cayley parameters from the native tier.
    pub cayley_param: [f32; 4],
    /// Reserved ABI bytes. They stay zero at this version.
    pub reserved: [u8; 8],
}

impl CellDescriptor {
    /// Build a zeroed descriptor with the given identity.
    pub const fn new(cell_id: u32, dimension: u16, incidence_mask: u64) -> Self {
        Self {
            incidence_mask,
            fiber_offset: 0u64,
            fiber_len: 0u32,
            dimension,
            epoch_id: 0u16,
            boundary_csr_offset: 0u32,
            coboundary_csr_offset: 0u32,
            boundary_count: 0u16,
            coboundary_count: 0u16,
            cell_id,
            cayley_param: [0.0f32; 4],
            reserved: [0u8; 8],
        }
    }

    /// True when this descriptor is a zero-cell face.
    pub const fn is_face(&self) -> bool {
        self.dimension == 0u16
    }

    /// True when this descriptor is a one-cell slab.
    pub const fn is_one_cell(&self) -> bool {
        self.dimension == 1u16
    }

    /// True when incidence bit `index` is set.
    pub const fn has_incidence(&self, index: u32) -> bool {
        index < 64u32 && ((self.incidence_mask >> index) & 1u64) == 1u64
    }

    /// Set the four closed-form Cayley parameters.
    pub fn set_cayley_param(&mut self, params: [f32; 4]) {
        self.cayley_param = params;
    }

    /// Write the 64 ABI bytes field by field for diagnostics.
    ///
    /// This is a diagnostic copy. Scans read the descriptor in place. Writing
    /// each field avoids reading uninitialised padding through a raw pointer.
    pub fn to_bytes(&self) -> [u8; ABI_SIZE] {
        let mut out = [0u8; ABI_SIZE];
        out[0..8].copy_from_slice(&self.incidence_mask.to_le_bytes());
        out[8..16].copy_from_slice(&self.fiber_offset.to_le_bytes());
        out[16..20].copy_from_slice(&self.fiber_len.to_le_bytes());
        out[20..22].copy_from_slice(&self.dimension.to_le_bytes());
        out[22..24].copy_from_slice(&self.epoch_id.to_le_bytes());
        out[24..28].copy_from_slice(&self.boundary_csr_offset.to_le_bytes());
        out[28..32].copy_from_slice(&self.coboundary_csr_offset.to_le_bytes());
        out[32..34].copy_from_slice(&self.boundary_count.to_le_bytes());
        out[34..36].copy_from_slice(&self.coboundary_count.to_le_bytes());
        out[36..40].copy_from_slice(&self.cell_id.to_le_bytes());
        for (index, value) in self.cayley_param.iter().enumerate() {
            out[40 + index * 4..44 + index * 4].copy_from_slice(&value.to_le_bytes());
        }
        out[56..64].copy_from_slice(&self.reserved);
        out
    }
}

const _: () = assert!(std::mem::size_of::<CellDescriptor>() == ABI_SIZE);
const _: () = assert!(std::mem::align_of::<CellDescriptor>() == ABI_ALIGN);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, incidence_mask) == 0usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, fiber_offset) == 8usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, fiber_len) == 16usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, dimension) == 20usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, epoch_id) == 22usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, boundary_csr_offset) == 24usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, coboundary_csr_offset) == 28usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, boundary_count) == 32usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, coboundary_count) == 34usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, cell_id) == 36usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, cayley_param) == 40usize);
const _: () = assert!(std::mem::offset_of!(CellDescriptor, reserved) == 56usize);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_matches_the_systems_abi() {
        assert_eq!(ABI_SIZE, 64usize);
        assert_eq!(ABI_ALIGN, 64usize);
        assert_eq!(ABI_VERSION, 1u32);
        assert_eq!(std::mem::size_of::<CellDescriptor>(), 64usize);
        assert_eq!(std::mem::align_of::<CellDescriptor>(), 64usize);

        let cell = CellDescriptor::new(7u32, 1u16, 1u64 << 3);
        assert!(cell.is_one_cell());
        assert!(!cell.is_face());
        assert!(cell.has_incidence(3));
        assert!(!cell.has_incidence(4));
        assert!(!cell.has_incidence(64));

        let bytes = cell.to_bytes();
        assert_eq!(bytes.len(), 64usize);
        assert_eq!(&bytes[0..8], &(1u64 << 3).to_le_bytes());
        assert_eq!(&bytes[36..40], &7u32.to_le_bytes());
        assert_eq!(bytes[40..56], [0u8; 16]);
    }

    #[test]
    fn descriptors_keep_their_alignment_in_an_array() {
        let cells = [
            CellDescriptor::new(0u32, 0u16, 0u64),
            CellDescriptor::new(1u32, 1u16, 1u64),
        ];
        let base = cells.as_ptr() as usize;
        assert_eq!(base % ABI_ALIGN, 0usize);
        assert_eq!(std::mem::size_of_val(&cells), 2 * ABI_SIZE);
    }
}
