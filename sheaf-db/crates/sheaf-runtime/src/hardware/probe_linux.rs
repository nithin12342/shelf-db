// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/probe_linux.rs - Linux host facts from sysfs and proc (F15).

use super::capability::{Capability, HostFacts};
use std::fs;
use std::path::Path;

fn read_trim(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_owned())
}

fn cache_size_bytes(index: usize) -> u64 {
    let base = format!("/sys/devices/system/cpu/cpu0/cache/index{index}");
    let level = read_trim(&format!("{base}/level")).and_then(|s| s.parse::<u32>().ok());
    let size = read_trim(&format!("{base}/size"));
    let bytes = size.as_deref().map(parse_size).unwrap_or(0);
    match (level, bytes) {
        (Some(1), b) | (Some(2), b) | (Some(3), b) => b,
        _ => 0,
    }
}

fn parse_size(text: &str) -> u64 {
    let text = text.trim();
    let (digits, multiplier) = if let Some(rest) = text.strip_suffix('K') {
        (rest, 1024u64)
    } else if let Some(rest) = text.strip_suffix('M') {
        (rest, 1024 * 1024)
    } else if let Some(rest) = text.strip_suffix('G') {
        (rest, 1024 * 1024 * 1024)
    } else {
        (text, 1)
    };
    digits.parse::<u64>().unwrap_or(0).saturating_mul(multiplier)
}

fn cache_sum(level: u32) -> u64 {
    let mut total = 0u64;
    let mut index = 0usize;
    while Path::new(&format!("/sys/devices/system/cpu/cpu0/cache/index{index}")).exists() {
        let base = format!("/sys/devices/system/cpu/cpu0/cache/index{index}");
        let seen_level = read_trim(&format!("{base}/level")).and_then(|s| s.parse::<u32>().ok());
        let kind = read_trim(&format!("{base}/type")).unwrap_or_default();
        if seen_level == Some(level) && kind != "Instruction" {
            let size = read_trim(&format!("{base}/size")).as_deref().map(parse_size).unwrap_or(0);
            total = total.saturating_add(size);
        }
        index += 1;
    }
    total
}

fn memory_bytes() -> u64 {
    let Ok(text) = fs::read_to_string("/proc/meminfo") else { return 0 };
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let kb = rest.split_whitespace().next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
            return kb.saturating_mul(1024);
        }
    }
    0
}

fn has_block(prefix: &str) -> Option<String> {
    let entries = fs::read_dir("/sys/block").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(prefix) {
            return Some(name);
        }
    }
    None
}

pub(super) fn probe() -> HostFacts {
    let _ = cache_size_bytes(0);
    let nvme = match has_block("nvme") {
        Some(name) => Capability::Available { detail: format!("block device /dev/{name}") },
        None => Capability::Unsupported { reason: "no NVMe block device present".into() },
    };
    let hdd = match has_block("sd") {
        Some(name) => Capability::Available { detail: format!("block device /dev/{name}") },
        None => Capability::Unsupported { reason: "no HDD present".into() },
    };
    let rdma = if Path::new("/sys/class/infiniband").read_dir().ok().and_then(|mut d| d.next()).is_some() {
        Capability::Available { detail: "infiniband device present".into() }
    } else {
        Capability::Unsupported { reason: "no RDMA device".into() }
    };
    let cuda = if Path::new("/dev/nvidia0").exists() {
        Capability::Available { detail: "/dev/nvidia0 present".into() }
    } else {
        Capability::Unsupported { reason: "no CUDA device".into() }
    };
    let io_uring = if Path::new("/sys/kernel/io_uring").exists() || cfg!(target_os = "linux") {
        Capability::Available { detail: "Linux kernel io_uring interface".into() }
    } else {
        Capability::Unsupported { reason: "not Linux".into() }
    };
    let huge = read_trim("/sys/kernel/mm/transparent_hugepage/enabled").unwrap_or_default();
    let huge_pages = if huge.contains("[always]") || huge.contains("[madvise]") {
        Capability::Available { detail: format!("transparent huge pages: {huge}") }
    } else {
        Capability::Unsupported { reason: format!("transparent huge pages unavailable: {huge}") }
    };
    let logical_cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    HostFacts {
        platform: "linux".into(),
        logical_cpus,
        l1_cache_bytes: cache_sum(1),
        l2_cache_bytes: cache_sum(2),
        l3_cache_bytes: cache_sum(3),
        dram_bytes: memory_bytes(),
        nvme,
        hdd,
        rdma,
        cuda,
        io_uring,
        huge_pages,
    }
}
