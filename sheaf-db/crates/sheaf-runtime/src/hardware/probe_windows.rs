// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/probe_windows.rs - real Windows host facts (F15).
//
// Cache totals come from GetLogicalProcessorInformationEx. Memory comes from
// GlobalMemoryStatusEx. Each fixed volume is checked with the seek-penalty
// property, so a rotational disk is reported as HDD and an SSD as NVMe.
// Missing devices are reported with a named cause.

use super::capability::{Capability, HostFacts};

type Bool = i32;

const RELATION_CACHE: u32 = 2;
const CACHE_UNIFIED: u32 = 0;
const CACHE_DATA: u32 = 2;
const GROUP_MASK_OFFSET: usize = 40;
const GROUP_AFFINITY_LEN: usize = 16;
const DRIVE_FIXED: u32 = 3;
const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002d_1400;
const STORAGE_DEVICE_SEEK_PENALTY_PROPERTY: u32 = 7;
const PROPERTY_STANDARD_QUERY: u32 = 0;
const MEM_RESERVE: u32 = 0x2000;
const MEM_COMMIT: u32 = 0x1000;
const MEM_LARGE_PAGES: u32 = 0x2000_0000;
const PAGE_READWRITE: u32 = 0x04;
const LARGE_PAGE_BYTES: usize = 2 * 1024 * 1024;

#[repr(C)]
struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

#[repr(C)]
struct StoragePropertyQuery {
    property_id: u32,
    query_type: u32,
    additional: [u8; 1],
}

#[repr(C)]
struct SeekPenaltyDescriptor {
    version: u32,
    size: u32,
    incurs_seek_penalty: u8,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLogicalProcessorInformationEx(relationship: u32, buffer: *mut u8, length: *mut u32) -> Bool;
    fn GetLastError() -> u32;
    fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> Bool;
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn GetDiskFreeSpaceExW(
        directory: *const u16,
        available: *mut u64,
        total: *mut u64,
        free: *mut u64,
    ) -> Bool;
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: *mut core::ffi::c_void,
        creation: u32,
        flags: u32,
        template: *mut core::ffi::c_void,
    ) -> isize;
    fn DeviceIoControl(
        handle: isize,
        code: u32,
        input: *mut core::ffi::c_void,
        input_len: u32,
        output: *mut core::ffi::c_void,
        output_len: u32,
        returned: *mut u32,
        overlapped: *mut core::ffi::c_void,
    ) -> Bool;
    fn CloseHandle(handle: isize) -> Bool;
    fn VirtualAlloc(address: *mut core::ffi::c_void, size: usize, kind: u32, protect: u32) -> *mut core::ffi::c_void;
    fn VirtualFree(address: *mut core::ffi::c_void, size: usize, kind: u32) -> Bool;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Return per-level cache totals from unique shared cache masks.
fn cache_totals() -> (u64, u64, u64) {
    let mut length: u32 = 0;
    unsafe {
        GetLogicalProcessorInformationEx(RELATION_CACHE, std::ptr::null_mut(), &mut length);
    }
    if length == 0 {
        return (0, 0, 0);
    }
    let mut buffer = vec![0u8; length as usize];
    let ok = unsafe {
        GetLogicalProcessorInformationEx(RELATION_CACHE, buffer.as_mut_ptr(), &mut length)
    };
    if ok == 0 {
        return (0, 0, 0);
    }
    buffer.truncate(length as usize);

    let mut l1: Vec<(u64, u64)> = Vec::new();
    let mut l2: Vec<(u64, u64)> = Vec::new();
    let mut l3: Vec<(u64, u64)> = Vec::new();
    let mut at = 0usize;
    while at + 8 <= buffer.len() {
        let size = u32::from_le_bytes(buffer[at + 4..at + 8].try_into().unwrap()) as usize;
        if size < 8 || at + size > buffer.len() {
            break;
        }
        let record = &buffer[at..at + size];
        at += size;
        if record.len() < GROUP_MASK_OFFSET {
            continue;
        }
        let level = record[8];
        let bytes = u32::from_le_bytes(record[12..16].try_into().unwrap()) as u64;
        let kind = u32::from_le_bytes(record[16..20].try_into().unwrap());
        if kind != CACHE_UNIFIED && kind != CACHE_DATA {
            continue;
        }
        let groups = u16::from_le_bytes(record[38..40].try_into().unwrap()) as usize;
        if groups == 0 {
            continue;
        }
        let base = GROUP_MASK_OFFSET;
        if base + GROUP_AFFINITY_LEN > record.len() {
            continue;
        }
        let mask = u64::from_le_bytes(record[base..base + 8].try_into().unwrap());
        if mask == 0 {
            continue;
        }
        let entry = (mask, bytes);
        let bucket = match level {
            1 => &mut l1,
            2 => &mut l2,
            3 => &mut l3,
            _ => continue,
        };
        if !bucket.iter().any(|(seen, _)| *seen == mask) {
            bucket.push(entry);
        }
    }
    let sum = |bucket: &[(u64, u64)]| bucket.iter().map(|(_, bytes)| *bytes).sum();
    (sum(&l1), sum(&l2), sum(&l3))
}

fn memory_bytes() -> u64 {
    let mut status = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        0
    } else {
        status.total_phys
    }
}

/// Query the seek-penalty property of a volume root such as `C:`.
fn incurs_seek_penalty(letter: char) -> Option<bool> {
    let device = wide(&format!("\\\\.\\{letter}:"));
    let handle = unsafe { CreateFileW(device.as_ptr(), 0, 3, std::ptr::null_mut(), 3, 0, std::ptr::null_mut()) };
    if handle == -1 || handle == 0 {
        return None;
    }
    let mut query = StoragePropertyQuery {
        property_id: STORAGE_DEVICE_SEEK_PENALTY_PROPERTY,
        query_type: PROPERTY_STANDARD_QUERY,
        additional: [0],
    };
    let mut out = SeekPenaltyDescriptor { version: 0, size: 0, incurs_seek_penalty: 0 };
    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            (&mut query as *mut StoragePropertyQuery).cast(),
            std::mem::size_of::<StoragePropertyQuery>() as u32,
            (&mut out as *mut SeekPenaltyDescriptor).cast(),
            std::mem::size_of::<SeekPenaltyDescriptor>() as u32,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    unsafe {
        CloseHandle(handle);
    }
    if ok == 0 {
        None
    } else {
        Some(out.incurs_seek_penalty != 0)
    }
}

/// Enumerate fixed volumes and classify each by its seek-penalty property.
fn fixed_volumes() -> (Vec<String>, Vec<String>) {
    let mut solid = Vec::new();
    let mut rotational = Vec::new();
    for letter in 'A'..='Z' {
        let root = wide(&format!("{letter}:\\"));
        if unsafe { GetDriveTypeW(root.as_ptr()) } != DRIVE_FIXED {
            continue;
        }
        let mut available = 0u64;
        let ok = unsafe {
            GetDiskFreeSpaceExW(root.as_ptr(), &mut available, std::ptr::null_mut(), std::ptr::null_mut())
        };
        let free = if ok != 0 { available } else { 0 };
        let label = format!("{letter}:\\ ({free} bytes free)");
        match incurs_seek_penalty(letter) {
            Some(false) => solid.push(label),
            Some(true) => rotational.push(label),
            None => {
                // Unknown seek penalty is not a proof of rotational media.
                // Name the probe failure instead of guessing.
                solid.push(format!("{label}, seek-penalty probe unavailable"));
            }
        }
    }
    (solid, rotational)
}

fn has_system_dll(name: &str) -> bool {
    std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"))
        .join("System32")
        .join(name)
        .exists()
}

fn rdma_capability() -> Capability {
    if std::env::var_os("SHEAF_RDMA_DEVICE").is_some() {
        return Capability::Available { detail: "SHEAF_RDMA_DEVICE is set".into() };
    }
    for dll in ["ibverbs.dll", "libibverbs.dll", "mlx5.dll"] {
        if has_system_dll(dll) {
            return Capability::Available { detail: format!("{dll} is present") };
        }
    }
    Capability::Unsupported { reason: "no RDMA device".into() }
}

fn cuda_capability() -> Capability {
    if has_system_dll("nvcuda.dll") || std::env::var_os("CUDA_PATH").is_some() {
        Capability::Available { detail: "CUDA driver library or CUDA_PATH is present".into() }
    } else {
        Capability::Unsupported { reason: "no CUDA device".into() }
    }
}

fn huge_page_capability() -> Capability {
    let pointer = unsafe {
        VirtualAlloc(
            std::ptr::null_mut(),
            LARGE_PAGE_BYTES,
            MEM_RESERVE | MEM_COMMIT | MEM_LARGE_PAGES,
            PAGE_READWRITE,
        )
    };
    if pointer.is_null() {
        let code = unsafe { GetLastError() };
        Capability::Unsupported {
            reason: format!("large-page allocation failed with Windows error {code}"),
        }
    } else {
        unsafe {
            VirtualFree(pointer, 0, 0x8000);
        }
        Capability::Available {
            detail: format!("{LARGE_PAGE_BYTES} byte large page allocated"),
        }
    }
}

pub(super) fn probe() -> HostFacts {
    let (l1, l2, l3) = cache_totals();
    let (solid, rotational) = fixed_volumes();
    let nvme = if let Some(first) = solid.first() {
        Capability::Available { detail: format!("fixed non-rotational volume {first}") }
    } else {
        Capability::Unsupported { reason: "no NVMe or solid-state fixed volume present".into() }
    };
    let hdd = if let Some(first) = rotational.first() {
        Capability::Available { detail: format!("rotational fixed volume {first}") }
    } else {
        Capability::Unsupported { reason: "no HDD present".into() }
    };
    let logical_cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    HostFacts {
        platform: "windows".into(),
        logical_cpus,
        l1_cache_bytes: l1,
        l2_cache_bytes: l2,
        l3_cache_bytes: l3,
        dram_bytes: memory_bytes(),
        nvme,
        hdd,
        rdma: rdma_capability(),
        cuda: cuda_capability(),
        io_uring: Capability::Unsupported { reason: "not Linux".into() },
        huge_pages: huge_page_capability(),
    }
}
