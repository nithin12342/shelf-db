// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// build/ebpf.rs - compile the eBPF loader when a Linux BPF toolchain exists.
//
// On Linux the build script checks for clang and compiles the C loader to an
// object. A missing toolchain prints a warning and keeps the Rust fallback,
// so the workspace remains buildable on every host.

use std::env;
use std::path::Path;
use std::process::Command;

/// Attempt the eBPF loader object build. Failure is a warning, not fatal.
pub fn build(native_root: &Path, out_dir: &Path) {
    let ebpf_root = native_root.join("ebpf");
    println!("cargo:rerun-if-changed={}", ebpf_root.display());
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }
    let compiler = env::var("CC").unwrap_or_else(|_| "clang".to_owned());
    match Command::new(&compiler).arg("--version").output() {
        Ok(output) if output.status.success() => {}
        Ok(_) => {
            println!("cargo:warning=sheaf-native: eBPF build skipped: clang is not usable");
            return;
        }
        Err(_) => {
            println!("cargo:warning=sheaf-native: eBPF build skipped: clang is not installed");
            return;
        }
    }
    let source = ebpf_root.join("loader.c");
    let object = out_dir.join("sheaf_ebpf_loader.o");
    let include = ebpf_root.join("include");
    let result = Command::new(&compiler)
        .arg("-target")
        .arg("bpf")
        .arg("-O2")
        .arg("-c")
        .arg(&source)
        .arg("-I")
        .arg(&include)
        .arg("-o")
        .arg(&object)
        .output();
    match result {
        Ok(output) if output.status.success() => {
            println!("cargo:rustc-cfg=sheaf_native_ebpf");
        }
        Ok(output) => {
            println!(
                "cargo:warning=sheaf-native: eBPF loader compile failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Err(error) => {
            println!("cargo:warning=sheaf-native: eBPF loader compile skipped: {error}");
        }
    }
}
