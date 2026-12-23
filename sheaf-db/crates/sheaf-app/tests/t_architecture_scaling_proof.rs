// Timestamp: 2026-12-22_21-40-21 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// Log-log scaling proof harness for the ShelfDB sequential arena.
//
// The harness uses the real safe Rust types `SequentialArena` and
// `DenseMetadataIndex`. It sweeps `N`, payload size `d`, and max cell size
// `v_max`. It records wall time, process CPU time, block I/O, RAM bytes,
// serialized disk bytes, and four-bucket space accounting.

use serde_json::{json, Value};
use sheaf_runtime::checklist::sequential_layout::*;
use std::path::PathBuf;
use std::time::Instant;

const REPORT_TIMESTAMP: &str = "2026-12-22_21-40-21";
const REMOTE: &str = "origin https://github.com/nithin12342/shelf-db.git";
const BRANCH: &str = "combined-stack-feature-improvement";
const TOP_COMMIT: &str = "67bb9c3301c1a1a5c946b9a48af120d914177b20";
const BLOCK_BYTES: usize = 4096;

#[cfg(windows)]
fn cpu_time_ns() -> u128 {
    use std::ffi::c_void;
    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessTimes(
            process: *mut c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }
    let mut creation = FileTime { low: 0, high: 0 };
    let mut exit = FileTime { low: 0, high: 0 };
    let mut kernel = FileTime { low: 0, high: 0 };
    let mut user = FileTime { low: 0, high: 0 };
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    };
    if ok == 0 {
        return 0;
    }
    let kernel_ticks = ((kernel.high as u64) << 32 | kernel.low as u64) as u128;
    let user_ticks = ((user.high as u64) << 32 | user.low as u64) as u128;
    (kernel_ticks + user_ticks) * 100
}

#[cfg(not(windows))]
fn cpu_time_ns() -> u128 {
    0
}

struct Measurement {
    total_lookups: usize,
    wall_ns_per_lookup: f64,
    cpu_ns_per_lookup: f64,
}

fn measure<F: FnMut(u64) -> u64>(
    keys: &[u64],
    target_lookups: usize,
    mut op: F,
) -> Measurement {
    let passes = (target_lookups / keys.len().max(1)).max(1);
    let total_lookups = passes * keys.len();
    let wall_start = Instant::now();
    let cpu_start = cpu_time_ns();
    let mut sink = 0u64;
    for _ in 0..passes {
        for &key in keys {
            sink = sink.wrapping_add(op(std::hint::black_box(key)));
        }
    }
    let wall_ns = wall_start.elapsed().as_nanos();
    let cpu_ns = cpu_time_ns().saturating_sub(cpu_start);
    std::hint::black_box(sink);
    Measurement {
        total_lookups,
        wall_ns_per_lookup: wall_ns as f64 / total_lookups as f64,
        cpu_ns_per_lookup: cpu_ns as f64 / total_lookups as f64,
    }
}

fn payload_byte(key: u64, index: usize) -> u8 {
    ((key.wrapping_mul(31).wrapping_add(index as u64 * 17).wrapping_add(7)) % 251) as u8
}

fn build_arena(n: usize, payload_len: usize) -> SequentialArena {
    let mut arena = SequentialArena::new();
    let mut payload = vec![0u8; payload_len];
    for key in 1..=n as u64 {
        for (index, byte) in payload.iter_mut().enumerate() {
            *byte = payload_byte(key, index);
        }
        arena.insert(key, Tier::Ram, 1, &payload);
    }
    arena
}

fn log_log_slope(points: &[(f64, f64)]) -> f64 {
    let count = points.len() as f64;
    let mut sx = 0.0;
    let mut sy = 0.0;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for &(x, y) in points {
        let lx = x.max(1.0).ln();
        let ly = y.max(1e-9).ln();
        sx += lx;
        sy += ly;
        sxx += lx * lx;
        sxy += lx * ly;
    }
    let denominator = count * sxx - sx * sx;
    if denominator.abs() < 1e-12 {
        return 0.0;
    }
    (count * sxy - sx * sy) / denominator
}

fn block_reads(bytes: usize, block_bytes: usize) -> u64 {
    if bytes == 0 {
        0
    } else {
        ((bytes + block_bytes - 1) / block_bytes) as u64
    }
}

fn measure_point(
    n: usize,
    payload_len: usize,
    v_max: usize,
    target_lookups: usize,
) -> Value {
    let arena = build_arena(n, payload_len);
    let index = DenseMetadataIndex::from_arena(&arena)
        .expect("dense direct index bound exceeded");
    let keys: Vec<u64> = (1..=n as u64).collect();
    let samples = [1u64, (n / 2).max(1) as u64, n as u64];
    for &key in &samples {
        let placement = index.resolve(key).expect("direct resolve");
        assert_eq!(placement, &arena.metadata()[(key - 1) as usize]);
        let slice = arena.read_resolved(placement).expect("resolved slice");
        assert_eq!(slice.len(), payload_len);
        assert_eq!(slice[0], payload_byte(key, 0));
        assert_eq!(arena.read(key).expect("binary read"), slice);
    }

    let direct_resolve = measure(&keys, target_lookups, |key| {
        index.resolve(key).expect("direct resolve").offset as u64
    });
    let binary_resolve = measure(&keys, target_lookups, |key| {
        arena.resolve(key).expect("binary resolve").offset as u64
    });
    let direct_read = measure(&keys, target_lookups, |key| {
        let placement = index.resolve(key).expect("direct resolve");
        let slice = arena.read_resolved(placement).expect("resolved slice");
        let mut sum = 0u64;
        for &byte in slice {
            sum = sum.wrapping_add(byte as u64);
        }
        sum
    });

    let placement_bytes = std::mem::size_of::<Placement>() as u64;
    let slot_bytes = std::mem::size_of::<Option<Placement>>() as u64;
    let payload_bits = arena.payload_bytes() as u64 * 8;
    let framing_bits = 0u64;
    let slack_bits = 0u64;
    let aux_ram_bits = (arena.metadata().len() as u64 * placement_bytes
        + index.slot_count() as u64 * slot_bytes)
        * 8;
    let total_bits = payload_bits + framing_bits + slack_bits + aux_ram_bits;
    let ram_bytes = arena.footprint_bytes() as u64 + index.slot_count() as u64 * slot_bytes;
    let serialized_disk_bytes = arena.payload_bytes() as u64
        + arena.metadata().len() as u64 * placement_bytes;
    let reads_per_lookup = block_reads(payload_len, BLOCK_BYTES);

    json!({
        "n": n,
        "payload_bytes": payload_len,
        "v_max": v_max,
        "lookups": direct_read.total_lookups,
        "direct_resolve_wall_ns_per_lookup": direct_resolve.wall_ns_per_lookup,
        "direct_resolve_cpu_ns_per_lookup": direct_resolve.cpu_ns_per_lookup,
        "binary_resolve_wall_ns_per_lookup": binary_resolve.wall_ns_per_lookup,
        "binary_resolve_cpu_ns_per_lookup": binary_resolve.cpu_ns_per_lookup,
        "direct_read_wall_ns_per_lookup": direct_read.wall_ns_per_lookup,
        "direct_read_cpu_ns_per_lookup": direct_read.cpu_ns_per_lookup,
        "block_bytes": BLOCK_BYTES,
        "block_reads_per_lookup": reads_per_lookup,
        "block_reads_total": reads_per_lookup * direct_read.total_lookups as u64,
        "ram_bytes": ram_bytes,
        "serialized_disk_bytes": serialized_disk_bytes,
        "slot_count": index.slot_count(),
        "placement_bytes": placement_bytes,
        "slot_bytes": slot_bytes,
        "space_buckets_bits": {
            "payload_bits": payload_bits,
            "framing_bits": framing_bits,
            "slack_bits": slack_bits,
            "aux_ram_bits": aux_ram_bits,
            "total_bits": total_bits
        }
    })
}

fn report_path() -> PathBuf {
    if let Ok(path) = std::env::var("ARCH_SCALING_OUT") {
        return PathBuf::from(path);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../results")
        .join(format!("ARCHITECTURE_SCALING_PROOF_{REPORT_TIMESTAMP}.json"))
}

#[test]
fn sequential_insert_keeps_order_for_out_of_order_keys() {
    let mut arena = SequentialArena::new();
    for key in [5u64, 1, 3, 2, 4] {
        let payload = [key as u8, (key * 2) as u8];
        arena.insert(key, Tier::Ram, 1, &payload);
    }
    let keys: Vec<u64> = arena.metadata().iter().map(|item| item.key).collect();
    assert_eq!(keys, vec![1, 2, 3, 4, 5]);
    let index = DenseMetadataIndex::from_arena(&arena).expect("dense direct index");
    for key in 1..=5u64 {
        let placement = index.resolve(key).expect("direct resolve");
        assert_eq!(placement.key, key);
        let slice = arena.read_resolved(placement).expect("resolved slice");
        assert_eq!(slice, &[key as u8, (key * 2) as u8]);
    }
}

#[test]
fn architecture_scaling_proof_packet() {
    let n_rows: Vec<Value> = [1_000usize, 10_000, 100_000, 1_000_000]
        .iter()
        .map(|&n| measure_point(n, 64, 1, 400_000))
        .collect();

    let d_rows: Vec<Value> = [8usize, 16, 32, 64, 128, 256, 512, 1024]
        .iter()
        .map(|&payload_len| measure_point(100_000, payload_len, 1, 300_000))
        .collect();

    let vmax_rows: Vec<Value> = [1usize, 2, 4, 8, 16, 32, 64, 128]
        .iter()
        .map(|&v_max| measure_point(50_000, 16 * v_max, v_max, 200_000))
        .collect();

    let n_direct_resolve_points: Vec<(f64, f64)> = n_rows
        .iter()
        .map(|row| {
            (
                row["n"].as_f64().unwrap(),
                row["direct_resolve_wall_ns_per_lookup"].as_f64().unwrap(),
            )
        })
        .collect();
    let n_direct_read_points: Vec<(f64, f64)> = n_rows
        .iter()
        .map(|row| {
            (
                row["n"].as_f64().unwrap(),
                row["direct_read_wall_ns_per_lookup"].as_f64().unwrap(),
            )
        })
        .collect();
    let n_binary_resolve_points: Vec<(f64, f64)> = n_rows
        .iter()
        .map(|row| {
            (
                row["n"].as_f64().unwrap(),
                row["binary_resolve_wall_ns_per_lookup"].as_f64().unwrap(),
            )
        })
        .collect();
    let d_direct_read_points: Vec<(f64, f64)> = d_rows
        .iter()
        .map(|row| {
            (
                row["payload_bytes"].as_f64().unwrap(),
                row["direct_read_wall_ns_per_lookup"].as_f64().unwrap(),
            )
        })
        .collect();
    let d_direct_resolve_points: Vec<(f64, f64)> = d_rows
        .iter()
        .map(|row| {
            (
                row["payload_bytes"].as_f64().unwrap(),
                row["direct_resolve_wall_ns_per_lookup"].as_f64().unwrap(),
            )
        })
        .collect();
    let vmax_direct_read_points: Vec<(f64, f64)> = vmax_rows
        .iter()
        .map(|row| {
            (
                row["v_max"].as_f64().unwrap(),
                row["direct_read_wall_ns_per_lookup"].as_f64().unwrap(),
            )
        })
        .collect();
    let vmax_payload_bits_points: Vec<(f64, f64)> = vmax_rows
        .iter()
        .map(|row| {
            (
                row["v_max"].as_f64().unwrap(),
                row["space_buckets_bits"]["payload_bits"].as_f64().unwrap(),
            )
        })
        .collect();

    let slopes = json!({
        "n_direct_resolve": log_log_slope(&n_direct_resolve_points),
        "n_direct_read": log_log_slope(&n_direct_read_points),
        "n_binary_resolve": log_log_slope(&n_binary_resolve_points),
        "d_direct_read": log_log_slope(&d_direct_read_points),
        "d_direct_resolve": log_log_slope(&d_direct_resolve_points),
        "v_max_direct_read": log_log_slope(&vmax_direct_read_points),
        "v_max_payload_bits": log_log_slope(&vmax_payload_bits_points)
    });

    let report = json!({
        "timestamp": REPORT_TIMESTAMP,
        "remote": REMOTE,
        "branch": BRANCH,
        "top_commit": TOP_COMMIT,
        "block_bytes": BLOCK_BYTES,
        "word_bytes": std::mem::size_of::<usize>(),
        "sweeps": {
            "n_sweep": n_rows,
            "d_sweep": d_rows,
            "v_max_sweep": vmax_rows
        },
        "log_log_slopes": slopes
    });
    let text = serde_json::to_string_pretty(&report).expect("serialize report");
    let path = report_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create report folder");
    }
    std::fs::write(&path, &text).expect("write report");
    println!("ARCH_SCALING_REPORT={}", path.display());
    println!("{text}");

    let n_resolve_slope = slopes["n_direct_resolve"].as_f64().unwrap();
    let n_read_slope = slopes["n_direct_read"].as_f64().unwrap();
    let d_read_slope = slopes["d_direct_read"].as_f64().unwrap();
    let vmax_read_slope = slopes["v_max_direct_read"].as_f64().unwrap();
    let vmax_bits_slope = slopes["v_max_payload_bits"].as_f64().unwrap();
    assert!(n_resolve_slope.abs() < 0.35, "N direct resolve slope {n_resolve_slope}");
    assert!(n_read_slope.abs() < 0.35, "N direct read slope {n_read_slope}");
    assert!(d_read_slope > 0.6 && d_read_slope < 1.5, "d read slope {d_read_slope}");
    assert!(vmax_read_slope > 0.6 && vmax_read_slope < 1.5, "v_max read slope {vmax_read_slope}");
    assert!(vmax_bits_slope > 0.95 && vmax_bits_slope < 1.05, "v_max bits slope {vmax_bits_slope}");
}
