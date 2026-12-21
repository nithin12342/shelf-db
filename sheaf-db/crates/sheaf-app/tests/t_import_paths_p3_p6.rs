// Timestamp: 2026-12-21_09-25-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_import_paths_p3_p6.rs - Phase 2 import gates P3 (sidecar and manifest)
// and P6 (round-trip read plus one corrupt-byte error per stored format).

use sheaf_engine::sharding::manifest::{persist_and_reload, read_manifest};
use sheaf_storage::bcsf::builder::BcsfBuilder;
use sheaf_storage::bcsf::partition::{partition_reader, Partition};
use sheaf_storage::bcsf::segment::{open_segment, write_segment};
use sheaf_storage::lsp::wal_backend::WalBackend;
use sheaf_storage::lsp::wal_replication::{append_delta, replay_shard_wal};
use sheaf_runtime::replication::SectionDelta;
use sheaf_vcs::sharding::cover::{build, edge_id, Cell};
use sheaf_vcs::sharding::ShardManifest;
use std::path::{Path, PathBuf};

fn temp(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("sheaf_p3p6_{name}_{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("ghosts"));
    let _ = std::fs::remove_file(path.with_extension("partition"));
    let _ = std::fs::remove_file(path.with_extension("wal"));
    path
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn cover_1000() -> (Vec<Cell>, Vec<(u64, u64)>) {
    let mut cells = Vec::new();
    let mut edges = Vec::new();
    for id in 1..=1000u64 {
        cells.push(Cell { id, dim: 0, value: id as f32 });
    }
    for id in 1..1000u64 {
        cells.push(Cell { id: edge_id(id, id + 1), dim: 1, value: id as f32 * 0.5 });
        edges.push((id, id + 1));
    }
    (cells, edges)
}

fn flip_middle(path: &Path) {
    let mut bytes = std::fs::read(path).expect("read file to corrupt");
    let index = bytes.len() / 2;
    bytes[index] ^= 0x5a;
    std::fs::write(path, bytes).expect("write corrupted file");
}

fn payment_form_cells() -> Vec<(u8, Vec<u64>, [u8; 16], [f32; 4])> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/verification_2026-12-21_08-48-39/data");
    let read = |name: &str| -> Vec<Vec<String>> {
        std::fs::read_to_string(root.join(name))
            .expect("read fixture")
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
            .collect()
    };
    let mut cells = Vec::new();
    let mut discrete = [0u8; 16];
    for name in ["payment_accounts.csv", "payment_merchants.csv", "payment_countries.csv"] {
        for row in read(name) {
            let id: u64 = row[0].parse().unwrap();
            discrete[..8].copy_from_slice(&id.to_le_bytes());
            cells.push((0, Vec::new(), discrete, [1.0, 2.0, 3.0, 4.0]));
        }
    }
    for row in read("payment_rows.csv") {
        let id: u64 = row[0].parse().unwrap();
        let account: u64 = row[1].parse().unwrap();
        let merchant: u64 = row[2].parse().unwrap();
        let country: u64 = row[3].parse().unwrap();
        discrete[..8].copy_from_slice(&id.to_le_bytes());
        cells.push((2, vec![account - 1, 200 + merchant - 1, 240 + country - 1], discrete, [1.0, 2.0, 3.0, 4.0]));
    }
    cells
}

fn write_payment_segment(path: &Path) {
    let mut builder = BcsfBuilder::new();
    for (dim, boundary, discrete, stalk) in payment_form_cells() {
        builder.push_slice(dim, &boundary, &discrete, &stalk, &[]);
    }
    let reader = builder.finish();
    write_segment(&reader, path, 41, 42).expect("write payment segment");
}

#[test]
fn p3_manifest_ghost_sidecar_and_partition_sidecar_round_trip() {
    let (cells, edges) = cover_1000();
    let cover = build(&cells, &edges, 4).expect("4-shard cover");
    assert_eq!(cover.shards.len(), 4);
    let expected = ShardManifest::from_cover(&cover);
    let manifest_path = temp("manifest");
    let reloaded = persist_and_reload(&cover, &manifest_path).expect("persist and reload");
    assert_eq!(reloaded, expected);
    assert_eq!(reloaded.ghost_count(), cover.ghost_count());
    assert_eq!(reloaded.checksum, expected.checksum);
    assert!(reloaded.verify_checksum());
    assert!(cover.ghost_count() > 0, "the cover must have boundary ghosts");
    assert!(manifest_path.with_extension("ghosts").exists());
    let read_back = read_manifest(&manifest_path).expect("read manifest");
    assert_eq!(read_back, expected);

    let segment_path = temp("partition_segment.bcsf").with_extension("bcsf");
    let _ = std::fs::remove_file(&segment_path);
    write_payment_segment(&segment_path);
    let reader = open_segment(&segment_path).expect("open payment segment");
    let partition = partition_reader(&reader, 2048);
    assert!(partition.domains.len() > 1, "expected multiple domains");
    let ghost_total: usize = partition.domains.iter().map(|d| d.ghosts.len()).sum();
    assert!(ghost_total > 0, "cross-domain boundary references need ghosts");
    let sidecar_path = temp("partition.sidecar").with_extension("partition");
    partition
        .write_sidecar(&sidecar_path, 41, 42)
        .expect("write partition sidecar");
    let (loaded, generation, fingerprint) =
        Partition::read_sidecar(&sidecar_path).expect("read partition sidecar");
    assert_eq!((generation, fingerprint), (41, 42));
    assert_eq!(loaded.domains.len(), partition.domains.len());
    for (left, right) in loaded.domains.iter().zip(&partition.domains) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.cell_range, right.cell_range);
        assert_eq!(left.ghosts, right.ghosts);
    }
    assert_eq!(loaded.domain_bytes, partition.domain_bytes);

    // One corrupt byte in the partition sidecar must fail the CRC gate.
    let good_sidecar = std::fs::read(&sidecar_path).unwrap();
    let mut bad_sidecar = good_sidecar.clone();
    let index = bad_sidecar.len() - 1;
    bad_sidecar[index] ^= 0xff;
    std::fs::write(&sidecar_path, bad_sidecar).unwrap();
    let error = match Partition::from_sidecar(&std::fs::read(&sidecar_path).unwrap()) {
        Ok(_) => panic!("a corrupt partition sidecar must return an explicit error"),
        Err(error) => error,
    };
    assert!(error.contains("crc mismatch"), "unexpected error: {error}");
    std::fs::write(&sidecar_path, good_sidecar).unwrap();

    // P6: segment round trip keeps byte count and checksum, and corrupt fails.
    let segment_bytes = std::fs::read(&segment_path).unwrap();
    let segment_hash = fnv1a(&segment_bytes);
    let reopened = open_segment(&segment_path).expect("P6 reopen segment");
    assert_eq!(reopened.len(), 2248);
    assert_eq!(std::fs::read(&segment_path).unwrap(), segment_bytes);
    assert_eq!(fnv1a(&std::fs::read(&segment_path).unwrap()), segment_hash);
    flip_middle(&segment_path);
    let error = open_segment(&segment_path).expect_err("corrupt segment must fail");
    assert!(
        error.contains("crc mismatch") || error.contains("header crc"),
        "unexpected segment error: {error}"
    );

    // P6: manifest and ghost sidecar round trip and corrupt-byte errors.
    let manifest_bytes = std::fs::read(&manifest_path).unwrap();
    let manifest_hash = fnv1a(&manifest_bytes);
    assert_eq!(read_manifest(&manifest_path).expect("P6 manifest read"), expected);
    assert_eq!(fnv1a(&std::fs::read(&manifest_path).unwrap()), manifest_hash);
    flip_middle(&manifest_path);
    let error = read_manifest(&manifest_path).expect_err("corrupt manifest must fail");
    assert!(!error.is_empty());
    persist_and_reload(&cover, &manifest_path).expect("restore manifest");
    let ghosts_path = manifest_path.with_extension("ghosts");
    let ghost_bytes = std::fs::read(&ghosts_path).unwrap();
    let ghost_hash = fnv1a(&ghost_bytes);
    assert_eq!(read_manifest(&manifest_path).expect("ghost sidecar check"), expected);
    assert_eq!(fnv1a(&std::fs::read(&ghosts_path).unwrap()), ghost_hash);
    flip_middle(&ghosts_path);
    let error = read_manifest(&manifest_path).expect_err("corrupt ghost sidecar must fail");
    assert!(!error.is_empty());

    for path in [&manifest_path, &segment_path, &sidecar_path, &ghosts_path] {
        let _ = std::fs::remove_file(path);
    }
}

#[test]
fn p6_wal_round_trip_and_corrupt_byte_returns_explicit_signal() {
    let wal_path = temp("roundtrip").with_extension("wal");
    let deltas = vec![
        SectionDelta::new(1, 7, b"INSERT CELL A(1);".to_vec()),
        SectionDelta::new(2, 7, b"INSERT CELL A(2);".to_vec()),
    ];
    let mut wal = WalBackend::open(&wal_path).expect("open WAL");
    for delta in &deltas {
        append_delta(&mut wal, 7, delta).expect("append delta");
    }
    drop(wal);
    let bytes = std::fs::read(&wal_path).unwrap();
    let hash = fnv1a(&bytes);
    let replay = replay_shard_wal(&wal_path, 7).expect("replay clean WAL");
    assert_eq!(replay.applied_records, 2);
    assert_eq!(replay.last_sequence, 2);
    assert!(!replay.torn_tail);
    assert!(replay.rejected.is_empty());
    assert_eq!(fnv1a(&std::fs::read(&wal_path).unwrap()), hash);

    // Flip one byte inside the committed record payload region.
    let mut corrupt = bytes.clone();
    let index = 20;
    corrupt[index] ^= 0x55;
    std::fs::write(&wal_path, corrupt).unwrap();
    let result = replay_shard_wal(&wal_path, 7).expect("replay damaged WAL returns a report");
    assert!(
        result.torn_tail || !result.rejected.is_empty() || result.applied_records != 2,
        "a corrupt WAL byte must be reported explicitly"
    );
    let _ = std::fs::remove_file(&wal_path);
}
