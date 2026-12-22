// Timestamp: 2026-12-21_13-14-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
//
//! The 64 byte pipeline work item, the 32 byte pre-flight manifest, and the
//! fingerprint helpers shared by every stage.
//!
//! The work item is one L1 data cache line. The fields run from widest to
//! narrowest so the compiler inserts no padding byte. A const assertion below
//! fails the build if the layout changes.

use core::mem::{align_of, size_of};

/// Append a statement to the domain program. The payload is a text segment.
pub const OP_INSERT: u8 = 0x01;
/// Evaluate the domain program. The payload is the query statement.
pub const OP_READ: u8 = 0x02;
/// End of stream marker.
pub const OP_END: u8 = 0x03;
/// A write ahead log record produced by the domain engine.
pub const OP_WAL: u8 = 0x04;
/// A committed write ahead log block.
pub const OP_COMMIT: u8 = 0x05;
/// A rendered result row produced by the domain engine.
pub const OP_ROW: u8 = 0x06;
/// The fingerprint fast path found the client state fresh.
pub const OP_STATE_FRESH: u8 = 0x07;

/// The item carries a client state fingerprint to check in stage 0.
pub const FLAG_FINGERPRINT_CHECK: u8 = 0x01;
/// The ledger folded this item.
pub const FLAG_LEDGERED: u8 = 0x02;

/// The universal message envelope. It is exactly one 64 byte cache line.
///
/// Field order is widest first: two 64 bit words, four 32 bit words, one 16 bit
/// word, two 8 bit tags, then the 32 byte inline buffer. The widths sum to 64.
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct WorkItem {
    /// Ingress timestamp in hybrid logical clock units.
    pub timestamp_hlc: u64,
    /// Routing tag. Stage 1 sets it to the payload hash.
    pub routing_tag: u64,
    /// Client state fingerprint checked by the stage 0 manifest ledger.
    pub state_fingerprint: u32,
    /// Monotonic item sequence number.
    pub sequence_num: u32,
    /// Offset of the payload inside the static arena.
    pub payload_offset: u32,
    /// Length of the payload inside the static arena.
    pub payload_len: u16,
    /// One of the `OP_*` operation codes.
    pub op_code: u8,
    /// One of the `FLAG_*` bit flags.
    pub stage_flags: u8,
    /// Inline storage for payloads of 32 bytes or less.
    pub inline_buffer: [u8; 32],
}

impl WorkItem {
    /// A zeroed work item.
    pub const fn zero() -> Self {
        Self {
            timestamp_hlc: 0,
            routing_tag: 0,
            state_fingerprint: 0,
            sequence_num: 0,
            payload_offset: 0,
            payload_len: 0,
            op_code: 0,
            stage_flags: 0,
            inline_buffer: [0; 32],
        }
    }

    /// An item that points at an arena payload.
    pub const fn payload(op_code: u8, sequence_num: u32, payload_offset: u32, payload_len: u16) -> Self {
        Self {
            timestamp_hlc: 0,
            routing_tag: 0,
            state_fingerprint: 0,
            sequence_num,
            payload_offset,
            payload_len,
            op_code,
            stage_flags: 0,
            inline_buffer: [0; 32],
        }
    }

    /// An item with no arena payload.
    pub const fn control(op_code: u8, sequence_num: u32) -> Self {
        Self::payload(op_code, sequence_num, 0, 0)
    }

    /// The pre-flight manifest that describes this item.
    pub const fn manifest(&self) -> Manifest {
        Manifest {
            base_sequence: self.timestamp_hlc,
            partition_epoch: self.routing_tag,
            expected_payload_bytes: self.payload_len as u32,
            state_fingerprint: self.state_fingerprint,
            manifest_crc32: 0,
            burst_frame_count: 1,
            target_resource_id: 0,
            cache_flags: self.stage_flags,
        }
    }
}

impl Default for WorkItem {
    fn default() -> Self {
        Self::zero()
    }
}

/// The 32 byte pre-flight manifest. The 32 bit state fingerprint lets stage 0
/// short circuit a fresh read before any storage access.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    /// Initial sequence number for the burst.
    pub base_sequence: u64,
    /// Current partition generation epoch.
    pub partition_epoch: u64,
    /// Aggregate payload bytes across the burst.
    pub expected_payload_bytes: u32,
    /// Client state fingerprint for cache validation.
    pub state_fingerprint: u32,
    /// Structural checksum of the manifest metadata.
    pub manifest_crc32: u32,
    /// Frame count in the burst.
    pub burst_frame_count: u16,
    /// Destination resource identifier.
    pub target_resource_id: u8,
    /// Cache revalidation directives.
    pub cache_flags: u8,
}

impl Manifest {
    /// The cache flag that requests a fingerprint check.
    pub const FLAG_FINGERPRINT_CHECK: u8 = FLAG_FINGERPRINT_CHECK;

    /// Compute and store the structural checksum over every other field.
    pub fn seal(&mut self) -> u32 {
        let mut copy = *self;
        copy.manifest_crc32 = 0;
        let bytes = manifest_bytes(&copy);
        let crc = crc32(&bytes, 0);
        self.manifest_crc32 = crc;
        crc
    }

    /// True when the stored checksum matches the current fields.
    pub fn is_valid(&self) -> bool {
        let mut copy = *self;
        let stored = copy.manifest_crc32;
        copy.manifest_crc32 = 0;
        crc32(&manifest_bytes(&copy), 0) == stored
    }
}

/// The first 28 bytes of a manifest, used for its checksum.
fn manifest_bytes(m: &Manifest) -> [u8; 28] {
    let mut out = [0u8; 28];
    out[0..8].copy_from_slice(&m.base_sequence.to_le_bytes());
    out[8..16].copy_from_slice(&m.partition_epoch.to_le_bytes());
    out[16..20].copy_from_slice(&m.expected_payload_bytes.to_le_bytes());
    out[20..24].copy_from_slice(&m.state_fingerprint.to_le_bytes());
    out[24..26].copy_from_slice(&m.burst_frame_count.to_le_bytes());
    out[26] = m.target_resource_id;
    out[27] = m.cache_flags;
    out
}

/// Incremental FNV-1a 32 bit hash. The hash of a concatenation equals the fold
/// of the parts in order, so a stage can fingerprint a growing program.
#[derive(Clone, Copy, Debug)]
pub struct Fnv1a32(u32);

impl Fnv1a32 {
    /// The FNV offset basis.
    pub const OFFSET: u32 = 0x811c_9dc5;
    /// The FNV prime.
    pub const PRIME: u32 = 0x0100_0193;

    /// Start from the offset basis.
    pub const fn new() -> Self {
        Self(Self::OFFSET)
    }

    /// Continue from an earlier state.
    pub const fn from_state(state: u32) -> Self {
        Self(state)
    }

    /// Fold more bytes into the state.
    pub fn write(&mut self, bytes: &[u8]) {
        let mut hash = self.0;
        for &byte in bytes {
            hash ^= byte as u32;
            hash = hash.wrapping_mul(Self::PRIME);
        }
        self.0 = hash;
    }

    /// The current state.
    pub const fn finish(&self) -> u32 {
        self.0
    }
}

impl Default for Fnv1a32 {
    fn default() -> Self {
        Self::new()
    }
}

/// The FNV-1a hash of one byte slice.
pub fn fnv1a32(bytes: &[u8]) -> u32 {
    let mut hash = Fnv1a32::new();
    hash.write(bytes);
    hash.finish()
}

/// Continue an FNV-1a hash.
pub fn fnv1a32_update(state: u32, bytes: &[u8]) -> u32 {
    let mut hash = Fnv1a32::from_state(state);
    hash.write(bytes);
    hash.finish()
}

/// CRC-32 (IEEE) with a chained seed. The seed is the earlier result.
pub fn crc32(bytes: &[u8], seed: u32) -> u32 {
    let mut crc = !seed;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

// Layout gates. These fail the build if a field changes the cache line shape.
const _: () = assert!(size_of::<WorkItem>() == 64, "WorkItem must be exactly 64 bytes");
const _: () = assert!(align_of::<WorkItem>() == 64, "WorkItem must be 64 byte aligned");
const _: () = assert!(size_of::<Manifest>() == 32, "Manifest must be exactly 32 bytes");
