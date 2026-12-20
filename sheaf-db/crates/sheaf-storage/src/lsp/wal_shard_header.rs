// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/wal_shard_header.rs - shard identity and sequence header for WAL frames (F12).

use super::wal::crc32;

/// Header length in bytes: shard, cell, sequence, length, checksum.
pub const WAL_SHARD_HEADER_LEN: usize = 8 + 8 + 8 + 4 + 4;

/// Fixed header carried by every replicated shard WAL record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalShardHeader {
    pub shard_id: u64,
    pub cell_id: u64,
    pub sequence: u64,
    pub payload_len: u32,
    pub payload_crc: u32,
}

impl WalShardHeader {
    pub fn for_payload(shard_id: u64, cell_id: u64, sequence: u64, payload: &[u8]) -> Result<Self, String> {
        let payload_len = u32::try_from(payload.len()).map_err(|_| "WAL payload exceeds u32 length")?;
        Ok(Self { shard_id, cell_id, sequence, payload_len, payload_crc: crc32(payload) })
    }

    pub fn encode(&self) -> [u8; WAL_SHARD_HEADER_LEN] {
        let mut out = [0u8; WAL_SHARD_HEADER_LEN];
        out[0..8].copy_from_slice(&self.shard_id.to_le_bytes());
        out[8..16].copy_from_slice(&self.cell_id.to_le_bytes());
        out[16..24].copy_from_slice(&self.sequence.to_le_bytes());
        out[24..28].copy_from_slice(&self.payload_len.to_le_bytes());
        out[28..32].copy_from_slice(&self.payload_crc.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < WAL_SHARD_HEADER_LEN {
            return Err("WAL shard header is truncated".into());
        }
        let shard_id = u64::from_le_bytes(bytes[0..8].try_into().unwrap());
        let cell_id = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        let sequence = u64::from_le_bytes(bytes[16..24].try_into().unwrap());
        let payload_len = u32::from_le_bytes(bytes[24..28].try_into().unwrap());
        let payload_crc = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        Ok(Self { shard_id, cell_id, sequence, payload_len, payload_crc })
    }

    pub fn validate_payload(&self, payload: &[u8]) -> Result<(), String> {
        if payload.len() != self.payload_len as usize {
            return Err(format!(
                "WAL payload length {} does not match header {}",
                payload.len(),
                self.payload_len
            ));
        }
        if crc32(payload) != self.payload_crc {
            return Err("WAL payload checksum does not match header".into());
        }
        Ok(())
    }

    /// Frame one payload with its header.
    pub fn frame(shard_id: u64, cell_id: u64, sequence: u64, payload: &[u8]) -> Result<Vec<u8>, String> {
        let header = Self::for_payload(shard_id, cell_id, sequence, payload)?;
        let mut out = Vec::with_capacity(WAL_SHARD_HEADER_LEN + payload.len());
        out.extend_from_slice(&header.encode());
        out.extend_from_slice(payload);
        Ok(out)
    }

    /// Split one framed record into its header and payload.
    pub fn unframe(bytes: &[u8]) -> Result<(Self, &[u8]), String> {
        let header = Self::decode(bytes)?;
        let payload = &bytes[WAL_SHARD_HEADER_LEN..];
        header.validate_payload(payload)?;
        Ok((header, payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_round_trips_and_rejects_corruption() {
        let payload = b"section-payload";
        let framed = WalShardHeader::frame(9, 42, 7, payload).expect("frame");
        let (header, body) = WalShardHeader::unframe(&framed).expect("unframe");
        assert_eq!(header.shard_id, 9);
        assert_eq!(header.cell_id, 42);
        assert_eq!(header.sequence, 7);
        assert_eq!(body, payload);
        let mut corrupt = framed.clone();
        let last = corrupt.len() - 1;
        corrupt[last] ^= 0xff;
        assert!(WalShardHeader::unframe(&corrupt).is_err());
    }
}
