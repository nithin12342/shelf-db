// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D2. Block-sparse poset with u64 incidence words.
//
// The descriptor array is the 64-byte ABI record from `cell_descriptor.rs`.
// Boundary and coboundary ids live in two CSR arrays. A cell owns a slice of
// each array through the offsets and counts in its descriptor. No cell stores
// a heap pointer, so the whole poset stays cache resident.
//
// Traceability: REQ-D2 -> SPEC-D2 -> FILE-D2 -> BLOCK_SPARSE_POSET -> VERIFY-D2.

use std::fmt;

use super::cell_descriptor::CellDescriptor;

/// Why a block-sparse poset operation failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PosetError {
    /// The cell index is outside the descriptor array.
    CellIndexOutOfRange(usize),
    /// A cell has more incident ids than the u16 count can hold.
    TooManyIncidentCells(usize),
    /// A CSR array would pass the u32 offset limit.
    CsrOverflow(usize),
    /// A descriptor points outside a CSR array.
    InvalidCsr(&'static str),
}

impl fmt::Display for PosetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PosetError::CellIndexOutOfRange(index) => {
                write!(f, "cell index {index} is outside the poset")
            }
            PosetError::TooManyIncidentCells(count) => {
                write!(f, "{count} incident ids exceed the u16 count")
            }
            PosetError::CsrOverflow(length) => {
                write!(f, "CSR length {length} exceeds the u32 offset limit")
            }
            PosetError::InvalidCsr(reason) => write!(f, "invalid CSR: {reason}"),
        }
    }
}

impl std::error::Error for PosetError {}

/// A cell complex held as descriptors plus two CSR id arrays.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockSparsePoset {
    descriptors: Vec<CellDescriptor>,
    boundary_csr: Vec<u32>,
    coboundary_csr: Vec<u32>,
}

impl BlockSparsePoset {
    /// Build an empty poset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of cells in the poset.
    pub fn len(&self) -> usize {
        self.descriptors.len()
    }

    /// True when the poset holds no cell.
    pub fn is_empty(&self) -> bool {
        self.descriptors.is_empty()
    }

    /// All descriptors in insertion order.
    pub fn descriptors(&self) -> &[CellDescriptor] {
        &self.descriptors
    }

    /// The boundary CSR array.
    pub fn boundary_csr(&self) -> &[u32] {
        &self.boundary_csr
    }

    /// The coboundary CSR array.
    pub fn coboundary_csr(&self) -> &[u32] {
        &self.coboundary_csr
    }

    /// Append one cell and return its index.
    pub fn insert_cell(
        &mut self,
        cell_id: u32,
        dimension: u16,
        incidence_mask: u64,
        boundary: &[u32],
        coboundary: &[u32],
    ) -> Result<usize, PosetError> {
        if boundary.len() > u16::MAX as usize || coboundary.len() > u16::MAX as usize {
            return Err(PosetError::TooManyIncidentCells(
                boundary.len().max(coboundary.len()),
            ));
        }
        let boundary_end = self.boundary_csr.len() + boundary.len();
        let coboundary_end = self.coboundary_csr.len() + coboundary.len();
        if boundary_end > u32::MAX as usize || coboundary_end > u32::MAX as usize {
            return Err(PosetError::CsrOverflow(boundary_end.max(coboundary_end)));
        }

        let mut descriptor = CellDescriptor::new(cell_id, dimension, incidence_mask);
        descriptor.boundary_csr_offset = self.boundary_csr.len() as u32;
        descriptor.coboundary_csr_offset = self.coboundary_csr.len() as u32;
        descriptor.boundary_count = boundary.len() as u16;
        descriptor.coboundary_count = coboundary.len() as u16;
        self.boundary_csr.extend_from_slice(boundary);
        self.coboundary_csr.extend_from_slice(coboundary);
        let index = self.descriptors.len();
        self.descriptors.push(descriptor);
        Ok(index)
    }

    /// One descriptor, or an explicit index error.
    pub fn descriptor(&self, cell: usize) -> Result<&CellDescriptor, PosetError> {
        self.descriptors
            .get(cell)
            .ok_or(PosetError::CellIndexOutOfRange(cell))
    }

    /// One mutable descriptor, or an explicit index error.
    pub fn descriptor_mut(&mut self, cell: usize) -> Result<&mut CellDescriptor, PosetError> {
        self.descriptors
            .get_mut(cell)
            .ok_or(PosetError::CellIndexOutOfRange(cell))
    }

    /// The boundary ids of one cell as a borrowed slice.
    pub fn boundary(&self, cell: usize) -> Result<&[u32], PosetError> {
        let descriptor = self.descriptor(cell)?;
        Ok(slice_for(
            &self.boundary_csr,
            descriptor.boundary_csr_offset,
            descriptor.boundary_count,
        )?)
    }

    /// The coboundary ids of one cell as a borrowed slice.
    pub fn coboundary(&self, cell: usize) -> Result<&[u32], PosetError> {
        let descriptor = self.descriptor(cell)?;
        Ok(slice_for(
            &self.coboundary_csr,
            descriptor.coboundary_csr_offset,
            descriptor.coboundary_count,
        )?)
    }

    /// The incidence word of one cell.
    pub fn incidence_mask(&self, cell: usize) -> Result<u64, PosetError> {
        Ok(self.descriptor(cell)?.incidence_mask)
    }

    /// Replace the incidence word of one cell.
    pub fn set_incidence_mask(&mut self, cell: usize, mask: u64) -> Result<(), PosetError> {
        self.descriptor_mut(cell)?.incidence_mask = mask;
        Ok(())
    }

    /// True when one cell has incidence bit `bit` set.
    pub fn has_incidence(&self, cell: usize, bit: u32) -> Result<bool, PosetError> {
        Ok(self.descriptor(cell)?.has_incidence(bit))
    }

    /// Union of every incidence word.
    pub fn incidence_union(&self) -> u64 {
        self.descriptors
            .iter()
            .fold(0u64, |acc, cell| acc | cell.incidence_mask)
    }

    /// Indices of cells whose incidence word intersects `mask`.
    pub fn selected_cells(&self, mask: u64) -> Vec<usize> {
        self.descriptors
            .iter()
            .enumerate()
            .filter(|(_, cell)| (cell.incidence_mask & mask) != 0)
            .map(|(index, _)| index)
            .collect()
    }

    /// Bytes held by the two CSR arrays.
    pub fn csr_bytes(&self) -> usize {
        (self.boundary_csr.len() + self.coboundary_csr.len()) * std::mem::size_of::<u32>()
    }

    /// Check that every descriptor points inside its CSR array.
    pub fn validate(&self) -> Result<(), PosetError> {
        let mut previous_boundary = 0usize;
        let mut previous_coboundary = 0usize;
        for (index, descriptor) in self.descriptors.iter().enumerate() {
            let boundary_start = descriptor.boundary_csr_offset as usize;
            let coboundary_start = descriptor.coboundary_csr_offset as usize;
            if boundary_start < previous_boundary || coboundary_start < previous_coboundary {
                return Err(PosetError::InvalidCsr("offsets are not monotonic"));
            }
            if boundary_start
                .checked_add(descriptor.boundary_count as usize)
                .is_none_or(|end| end > self.boundary_csr.len())
            {
                return Err(PosetError::InvalidCsr("boundary slice outside the CSR"));
            }
            if coboundary_start
                .checked_add(descriptor.coboundary_count as usize)
                .is_none_or(|end| end > self.coboundary_csr.len())
            {
                return Err(PosetError::InvalidCsr("coboundary slice outside the CSR"));
            }
            if descriptor.cell_id as usize != index {
                return Err(PosetError::InvalidCsr("cell id does not match its index"));
            }
            previous_boundary = boundary_start + descriptor.boundary_count as usize;
            previous_coboundary = coboundary_start + descriptor.coboundary_count as usize;
        }
        Ok(())
    }
}

/// Borrow one CSR slice with checked arithmetic.
fn slice_for(csr: &[u32], offset: u32, count: u16) -> Result<&[u32], PosetError> {
    let start = offset as usize;
    let end = start
        .checked_add(count as usize)
        .ok_or(PosetError::InvalidCsr("slice end overflow"))?;
    csr.get(start..end)
        .ok_or(PosetError::InvalidCsr("slice outside the CSR"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poset::cell_descriptor::{ABI_ALIGN, ABI_SIZE};

    /// Build a triangle: three faces, three one-cells, one two-cell.
    fn triangle() -> BlockSparsePoset {
        let mut poset = BlockSparsePoset::new();
        poset.insert_cell(0, 0, 1u64 << 0, &[], &[3, 4]).unwrap();
        poset.insert_cell(1, 0, 1u64 << 1, &[], &[3, 5]).unwrap();
        poset.insert_cell(2, 0, 1u64 << 2, &[], &[4, 5]).unwrap();
        poset.insert_cell(3, 1, 0b0111, &[0, 1], &[6]).unwrap();
        poset.insert_cell(4, 1, 0b0111, &[1, 2], &[6]).unwrap();
        poset.insert_cell(5, 1, 0b0111, &[2, 0], &[6]).unwrap();
        poset.insert_cell(6, 2, 0b1000, &[3, 4, 5], &[]).unwrap();
        poset
    }

    #[test]
    fn csr_slices_follow_the_descriptor_offsets() {
        let poset = triangle();
        assert_eq!(poset.len(), 7usize);
        assert_eq!(poset.boundary(3).unwrap(), &[0u32, 1u32]);
        assert_eq!(poset.boundary(4).unwrap(), &[1u32, 2u32]);
        assert_eq!(poset.coboundary(0).unwrap(), &[3u32, 4u32]);
        assert_eq!(poset.coboundary(1).unwrap(), &[3u32, 5u32]);
        assert_eq!(poset.boundary(6).unwrap(), &[3u32, 4u32, 5u32]);
        assert_eq!(poset.csr_bytes(), (9 + 9) * 4);
        assert!(poset.validate().is_ok());
    }

    #[test]
    fn incidence_words_are_u64_masks_and_query_by_bits() {
        let mut poset = triangle();
        assert_eq!(poset.incidence_mask(3).unwrap(), 0b0111u64);
        assert!(poset.has_incidence(3, 2).unwrap());
        assert!(!poset.has_incidence(3, 3).unwrap());
        assert_eq!(poset.incidence_union(), 0b1111u64);
        assert_eq!(poset.selected_cells(1u64 << 4), Vec::<usize>::new());
        assert_eq!(poset.selected_cells(1u64 << 2), vec![2usize, 3usize, 4usize, 5usize]);
        poset.set_incidence_mask(3, 1u64 << 7).unwrap();
        assert_eq!(poset.incidence_mask(3).unwrap(), 1u64 << 7);
        assert!(poset.has_incidence(3, 7).unwrap());
    }

    #[test]
    fn descriptor_records_keep_the_64_byte_abi() {
        let poset = triangle();
        let descriptor = poset.descriptor(3).unwrap();
        assert_eq!(std::mem::size_of_val(descriptor), ABI_SIZE);
        assert_eq!(std::mem::align_of_val(descriptor), ABI_ALIGN);
        assert_eq!(descriptor.boundary_count, 2u16);
        assert_eq!(descriptor.boundary_csr_offset, 0u32);
        assert_eq!(descriptor.coboundary_count, 1u16);
    }

    #[test]
    fn bad_inputs_return_named_errors() {
        let mut poset = triangle();
        assert_eq!(
            poset.boundary(99),
            Err(PosetError::CellIndexOutOfRange(99usize))
        );
        assert_eq!(
            poset.insert_cell(7, 1, 0, &[0u32; 65_536], &[]),
            Err(PosetError::TooManyIncidentCells(65_536usize))
        );
        poset.descriptor_mut(3).unwrap().boundary_csr_offset = u32::MAX;
        assert_eq!(
            poset.boundary(3),
            Err(PosetError::InvalidCsr("slice outside the CSR"))
        );
        assert!(matches!(poset.validate(), Err(PosetError::InvalidCsr(_))));
    }
}
