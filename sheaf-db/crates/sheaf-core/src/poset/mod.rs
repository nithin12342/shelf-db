// crates/sheaf-core/src/poset/mod.rs
pub mod block_sparse;
pub mod cell;
pub mod cell_descriptor;
pub mod id;
pub mod incidence;
pub mod ordering;

pub use block_sparse::{BlockSparsePoset, PosetError};
pub use cell_descriptor::{CellDescriptor, ABI_ALIGN, ABI_SIZE, ABI_VERSION};
