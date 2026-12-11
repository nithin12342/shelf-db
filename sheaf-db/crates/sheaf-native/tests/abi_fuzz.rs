//! ABI fuzz gate. Deterministic malformed inputs across every adapter.
//!
//! Each case must return a named error or None. No case may panic, abort,
//! or read outside a caller buffer.

use sheaf_native::kernel::{fallback::FallbackKernel, ComplexSpec, KernelBackend, KernelError};
use sheaf_native::storage::{FallbackStorage, SpineEntry, StorageBackend, StorageError};

fn kernels() -> Vec<Box<dyn KernelBackend>> {
    let mut out: Vec<Box<dyn KernelBackend>> = vec![Box::new(FallbackKernel)];
    #[cfg(sheaf_native_kernel)]
    out.push(Box::new(sheaf_native::kernel::native::NativeKernel));
    out
}

fn storages() -> Vec<Box<dyn StorageBackend>> {
    let mut out: Vec<Box<dyn StorageBackend>> = vec![Box::new(FallbackStorage)];
    #[cfg(sheaf_native_storage)]
    out.push(Box::new(sheaf_native::storage::NativeStorage));
    out
}

#[test]
fn malformed_complex_specs_return_named_errors() {
    for kernel in kernels() {
        let zero_dim = ComplexSpec {
            num_vertices: 2,
            stalk_dim: 0,
            edge_src: &[],
            edge_dst: &[],
            r_src: None,
            r_dst: None,
        };
        assert_eq!(zero_dim.validate(), Err(KernelError::InvalidArgument));
        assert_eq!(kernel.coboundary(&zero_dim, &[], &mut []), Err(KernelError::InvalidArgument));

        let odd_edges = ComplexSpec {
            num_vertices: 2,
            stalk_dim: 1,
            edge_src: &[0],
            edge_dst: &[],
            r_src: None,
            r_dst: None,
        };
        assert_eq!(odd_edges.validate(), Err(KernelError::InvalidArgument));
        assert_eq!(kernel.coboundary(&odd_edges, &[], &mut []), Err(KernelError::InvalidArgument));

        let short_restriction = ComplexSpec {
            num_vertices: 2,
            stalk_dim: 1,
            edge_src: &[0],
            edge_dst: &[1],
            r_src: Some(&[0.0]),
            r_dst: None,
        };
        assert_eq!(short_restriction.validate(), Err(KernelError::InvalidArgument));
        assert_eq!(
            kernel.coboundary(&short_restriction, &[], &mut [0.0]),
            Err(KernelError::InvalidArgument)
        );
    }
}

#[test]
fn malformed_storage_inputs_return_named_errors() {
    let entry = SpineEntry {
        cell_id: 1,
        stalk_hash: [0u8; 16],
        byte_offset: 0,
        flags_mode: 0,
    };
    for storage in storages() {
        let too_many = vec![entry; 17];
        assert_eq!(storage.spine_pack(&too_many), Err(StorageError::InvalidArgument));

        let packed = [0u8; 512];
        assert_eq!(storage.spine_get(&packed, 16), None);
        assert_eq!(storage.spine_get(&packed, usize::MAX), None);

        assert_eq!(
            storage.bcsf_pack_header(&[], &[], 0, 0, 0, 0),
            Err(StorageError::InvalidArgument)
        );
        assert_eq!(
            storage.bcsf_pack_header(&[0.0], &[0.0], 5, 0, 0, 0),
            Err(StorageError::InvalidArgument)
        );
        assert_eq!(
            storage.bcsf_pack_header(&[], &[0.0], 2, 0, 0, 0),
            Err(StorageError::InvalidArgument)
        );
    }
}

#[test]
fn zero_length_buffers_do_not_panic() {
    for kernel in kernels() {
        let spec = ComplexSpec {
            num_vertices: 0,
            stalk_dim: 1,
            edge_src: &[],
            edge_dst: &[],
            r_src: None,
            r_dst: None,
        };
        // A zero-vertex complex is a valid empty section. It must not panic.
        assert!(kernel.coboundary(&spec, &[], &mut []).is_ok());
    }
}
