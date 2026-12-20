// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/registered_wal_buffers.rs - fixed-buffer WAL adapter over the native pool (F02).

use sheaf_native::wal::registered::{Capability, RegBufError, RegisteredBuffers};
use std::path::Path;

/// Thin adapter that exposes capability and fixed-buffer writes to storage.
pub struct RegisteredWalBuffers {
    pool: RegisteredBuffers,
}

impl RegisteredWalBuffers {
    /// Allocate a pool of `count` buffers of `buffer_bytes` bytes each.
    pub fn new(path: &Path, count: u32, buffer_bytes: u32) -> Result<Self, RegBufError> {
        Ok(Self { pool: RegisteredBuffers::new(path, count, buffer_bytes)? })
    }

    pub fn capability(&self) -> Capability {
        self.pool.capability()
    }

    /// Register the pool. The native tier returns an explicit Unsupported
    /// error on hosts without io_uring.
    pub fn register(&mut self) -> Result<(), RegBufError> {
        self.pool.register()
    }

    /// Fill buffer `index` with `payload` and submit a fixed write.
    pub fn write(&mut self, index: u32, payload: &[u8]) -> Result<u32, RegBufError> {
        if payload.len() > self.pool.buffer_bytes() as usize {
            return Err(RegBufError::InvalidArgument("payload exceeds the buffer size"));
        }
        let buffer = self.pool.buffer(index)?;
        buffer[..payload.len()].copy_from_slice(payload);
        let len = u32::try_from(payload.len())
            .map_err(|_| RegBufError::InvalidArgument("payload length exceeds u32"))?;
        self.pool.write_fixed(index, len)
    }

    /// Flush the fixed-buffer file.
    pub fn fsync(&mut self) -> Result<(), RegBufError> {
        self.pool.fsync()
    }

    pub fn pool(&self) -> &RegisteredBuffers {
        &self.pool
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_buffer_write_reports_platform_capability() {
        let dir = std::env::temp_dir().join("sheaf_regbuf_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("reg.wal");
        let mut buffers = match RegisteredWalBuffers::new(&path, 2, 64) {
            Ok(buffers) => buffers,
            Err(error) => panic!("pool allocation failed: {error}"),
        };
        if !buffers.capability().is_supported() {
            let reason = buffers.capability().reason().unwrap_or("").to_owned();
            assert!(!reason.is_empty());
            let error = buffers.register().expect_err("no kernel registration");
            assert!(matches!(error, RegBufError::Unsupported { .. }));
        }
        let _ = std::fs::remove_file(&path);
    }
}
