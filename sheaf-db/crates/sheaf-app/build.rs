// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// build.rs - compile the Zig frontier kernels and link one static archive.
//
// A missing Zig toolchain is a hard error. The native backend must fail at
// link time, not report a backend error at run time.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const ZIG_SOURCES: &[&str] = &[
    "build.zig",
    "src/lib.zig",
    "src/frontier_bfs.zig",
    "src/pullback_sieve.zig",
];

/// Find Zig on PATH and verify the version that this kernel set requires.
fn require_zig() -> PathBuf {
    let output = match Command::new("zig").arg("version").output() {
        Ok(output) => output,
        Err(error) => panic!(
            "sheaf-app build requires Zig 0.17.0 on PATH, but 'zig version' could not run: {}. Install Zig 0.17.0 or add it to PATH; there is no runtime fallback.",
            error
        ),
    };
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        panic!(
            "sheaf-app build requires Zig 0.17.0 on PATH, but 'zig version' failed: {}",
            detail.trim()
        );
    }
    let version = String::from_utf8_lossy(&output.stdout);
    let version = version.trim();
    if !version.starts_with("0.17.") {
        panic!(
            "sheaf-app build requires Zig 0.17.0, but 'zig version' reported '{}'. Install Zig 0.17.0 or add it to PATH; there is no runtime fallback.",
            version
        );
    }
    PathBuf::from("zig")
}

/// Run one external command and panic with its full output on failure.
fn run(command: &mut Command, label: &str) {
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => panic!("sheaf-app build could not execute {}: {}", label, error),
    };
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!(
            "sheaf-app build command '{}' failed with status {}: stdout={} stderr={}",
            label,
            output.status,
            stdout.trim(),
            stderr.trim()
        );
    }
}

/// Forward sheaf_native link metadata only when a dependency exports it.
///
/// Cargo sets DEP_SHEAF_NATIVE_* variables only for a direct dependency whose
/// Cargo.toml declares links = "sheaf_native". The Zig kernel needs no C ABI
/// symbols, so an absent archive is reported and never hidden.
fn emit_sheaf_native_flags_if_needed() {
    let mut search_dirs: Vec<PathBuf> = Vec::new();
    for (key, value) in env::vars() {
        if key.starts_with("DEP_SHEAF_NATIVE_") && value.ends_with("libsheaf_native.a") {
            if let Some(parent) = Path::new(&value).parent() {
                search_dirs.push(parent.to_path_buf());
            }
        }
    }
    if search_dirs.is_empty() {
        println!(
            "cargo:warning=sheaf-app: sheaf_native link flags not emitted: sheaf-sys is not a direct dependency of this crate, and the Zig archive is self-contained"
        );
        return;
    }
    search_dirs.sort();
    search_dirs.dedup();
    for dir in search_dirs {
        println!("cargo:rustc-link-search=native={}", dir.display());
    }
    println!("cargo:rustc-link-lib=static=sheaf_native");
}

fn main() {
    let manifest = PathBuf::from(
        env::var("CARGO_MANIFEST_DIR").expect("sheaf-app build requires CARGO_MANIFEST_DIR from Cargo"),
    );
    let workspace = manifest
        .parent()
        .and_then(|parent| parent.parent())
        .unwrap_or_else(|| panic!("sheaf-app build cannot locate the workspace root above {}", manifest.display()));
    let zig_dir = workspace.join("zig");
    let build_file = zig_dir.join("build.zig");
    if !build_file.is_file() {
        panic!(
            "sheaf-app build requires the Zig build file at {}. The native backend has no runtime fallback.",
            build_file.display()
        );
    }

    println!("cargo:rerun-if-env-changed=SHEAF_ZIG");
    println!("cargo:rerun-if-changed={}", build_file.display());
    for source in ZIG_SOURCES {
        let path = zig_dir.join(source);
        if !path.is_file() {
            panic!("sheaf-app build requires the Zig source at {}", path.display());
        }
        println!("cargo:rerun-if-changed={}", path.display());
    }

    let zig = require_zig();
    run(
        Command::new(&zig)
            .arg("build")
            .arg("-Doptimize=ReleaseFast")
            .current_dir(&zig_dir),
        "zig build -Doptimize=ReleaseFast",
    );

    let lib_dir = zig_dir.join("zig-out").join("lib");
    let archive = lib_dir.join("libsheaf_zig.a");
    if !archive.is_file() {
        panic!(
            "sheaf-app build ran zig build but found no archive at {}. The native backend fails at link time; no runtime fallback is used.",
            archive.display()
        );
    }
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=sheaf_zig");
    emit_sheaf_native_flags_if_needed();
}
