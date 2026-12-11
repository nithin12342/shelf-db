// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// build.rs - generate the gRPC service when the grpc feature is on (NF-10),
// and link the same Zig frontier kernels that sheaf-app uses.
//
// The generated code goes to OUT_DIR. The build script finds protoc in the
// repository tools directory first, then on PATH. Without the feature the
// crate keeps its zero-dependency default build. A missing Zig toolchain is
// a hard error; this crate has no runtime native fallback.

use std::env;
use std::path::PathBuf;
use std::process::Command;

/// Find Zig on PATH and verify the version that the kernels require.
fn require_zig() -> PathBuf {
    let output = match Command::new("zig").arg("version").output() {
        Ok(output) => output,
        Err(error) => panic!(
            "sheaf-runtime build requires Zig 0.17.0 on PATH, but 'zig version' could not run: {}. Install Zig 0.17.0 or add it to PATH; there is no runtime fallback.",
            error
        ),
    };
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        panic!(
            "sheaf-runtime build requires Zig 0.17.0 on PATH, but 'zig version' failed: {}",
            detail.trim()
        );
    }
    let version = String::from_utf8_lossy(&output.stdout);
    let version = version.trim();
    if !version.starts_with("0.17.") {
        panic!(
            "sheaf-runtime build requires Zig 0.17.0, but 'zig version' reported '{}'. Install Zig 0.17.0 or add it to PATH; there is no runtime fallback.",
            version
        );
    }
    PathBuf::from("zig")
}

/// Run one external command and panic with its full output on failure.
fn run(command: &mut Command, label: &str) {
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => panic!("sheaf-runtime build could not execute {}: {}", label, error),
    };
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!(
            "sheaf-runtime build command '{}' failed with status {}: stdout={} stderr={}",
            label,
            output.status,
            stdout.trim(),
            stderr.trim()
        );
    }
}

/// Build and link libsheaf_zig.a with a private prefix.
///
/// Cargo can run sheaf-app and sheaf-runtime build scripts at the same time.
/// A private prefix gives this crate its own copy of the identical archive,
/// so two installs never write one path concurrently.
fn link_zig_kernels() {
    let manifest = PathBuf::from(
        env::var("CARGO_MANIFEST_DIR").expect("sheaf-runtime build requires CARGO_MANIFEST_DIR from Cargo"),
    );
    let workspace = manifest
        .parent()
        .and_then(|parent| parent.parent())
        .unwrap_or_else(|| panic!("sheaf-runtime build cannot locate the workspace root above {}", manifest.display()));
    let zig_dir = workspace.join("zig");
    let build_file = zig_dir.join("build.zig");
    if !build_file.is_file() {
        panic!(
            "sheaf-runtime build requires the Zig build file at {}. The native backend has no runtime fallback.",
            build_file.display()
        );
    }

    println!("cargo:rerun-if-env-changed=SHEAF_ZIG");
    println!("cargo:rerun-if-changed={}", build_file.display());
    for source in ["src/lib.zig", "src/frontier_bfs.zig", "src/pullback_sieve.zig"] {
        let path = zig_dir.join(source);
        if !path.is_file() {
            panic!("sheaf-runtime build requires the Zig source at {}", path.display());
        }
        println!("cargo:rerun-if-changed={}", path.display());
    }

    let prefix = zig_dir.join("zig-out-runtime");
    let zig = require_zig();
    run(
        Command::new(&zig)
            .arg("build")
            .arg("-Doptimize=ReleaseFast")
            .arg("--prefix")
            .arg(&prefix)
            .current_dir(&zig_dir),
        "zig build -Doptimize=ReleaseFast --prefix <runtime-prefix>",
    );

    let lib_dir = prefix.join("lib");
    let archive = lib_dir.join("libsheaf_zig.a");
    if !archive.is_file() {
        panic!(
            "sheaf-runtime build ran zig build but found no archive at {}. The native backend fails at link time; no runtime fallback is used.",
            archive.display()
        );
    }
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=sheaf_zig");
}

#[cfg(feature = "grpc")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    link_zig_kernels();
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let protoc = manifest.join("../../tools/protoc/bin/protoc.exe");
    if protoc.is_file() {
        std::env::set_var("PROTOC", &protoc);
    }
    tonic_build::configure()
        .build_server(true)
        .build_client(true)
        .compile_protos(&["src/grpc/proto/sheaf.proto"], &["src/grpc/proto"])?;
    println!("cargo:rerun-if-changed=src/grpc/proto/sheaf.proto");
    Ok(())
}

#[cfg(not(feature = "grpc"))]
fn main() {
    link_zig_kernels();
    println!("cargo:rustc-check-cfg=cfg(sheaf_native_rdma)");}
