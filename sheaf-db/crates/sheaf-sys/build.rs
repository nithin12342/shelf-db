// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Working HEAD at write time: ea1148c99581582512ff7ecfa194dac799d972e2
//
// Compiles the C and C++ ABI sources with gcc and g++ from PATH, archives the
// objects with ar, and emits link directives. A missing tool is a hard error.

use std::env;
use std::path::PathBuf;
use std::process::Command;

const SOURCES: &[(&str, &str)] = &[
    ("csrc/src/slab_dma.c", "slab_dma.o"),
    ("csrc/src/simd_pullback.cpp", "simd_pullback.o"),
    ("csrc/src/cayley.cpp", "cayley.o"),
];

fn require_tool(name: &str) -> PathBuf {
    match Command::new(name).arg("--version").output() {
        Ok(output) if output.status.success() => PathBuf::from(name),
        Ok(output) => {
            let detail = String::from_utf8_lossy(&output.stderr);
            panic!(
                "sheaf-sys build requires '{}' on PATH, but '{} --version' failed: {}",
                name,
                name,
                detail.trim()
            );
        }
        Err(error) => {
            panic!(
                "sheaf-sys build requires '{}' on PATH, but it was not found: {}. Install the native toolchain or add it to PATH.",
                name, error
            );
        }
    }
}

fn run(tool: &str, args: &[String]) {
    let output = Command::new(tool).args(args).output().unwrap_or_else(|error| {
        panic!("sheaf-sys build could not execute '{}': {}", tool, error);
    });
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!(
            "sheaf-sys build command '{} {}' failed with status {}: stdout={} stderr={}",
            tool,
            args.join(" "),
            output.status,
            stdout.trim(),
            stderr.trim()
        );
    }
}

fn main() {
    let manifest_dir = PathBuf::from(
        env::var("CARGO_MANIFEST_DIR")
            .expect("sheaf-sys build requires CARGO_MANIFEST_DIR from Cargo"),
    );
    let workspace_root = manifest_dir
        .parent()
        .and_then(|parent| parent.parent())
        .unwrap_or_else(|| {
            panic!(
                "sheaf-sys build cannot locate the workspace root above {}",
                manifest_dir.display()
            )
        });
    let include_dir = workspace_root.join("csrc").join("include");
    let out_dir = PathBuf::from(
        env::var("OUT_DIR").expect("sheaf-sys build requires OUT_DIR from Cargo"),
    );

    if !include_dir.is_dir() {
        panic!(
            "sheaf-sys build requires the ABI include directory at {}",
            include_dir.display()
        );
    }

    let gcc = require_tool("gcc").to_string_lossy().into_owned();
    let gxx = require_tool("g++").to_string_lossy().into_owned();
    let ar = require_tool("ar").to_string_lossy().into_owned();

    println!(
        "cargo:rerun-if-changed={}",
        include_dir.join("sheaf_abi.h").display()
    );

    let mut objects: Vec<String> = Vec::new();
    for (relative_source, object_name) in SOURCES {
        let source = workspace_root.join(relative_source);
        if !source.is_file() {
            panic!("sheaf-sys build requires the source file {}", source.display());
        }
        println!("cargo:rerun-if-changed={}", source.display());

        let object = out_dir.join(object_name);
        let is_c = relative_source.ends_with(".c");
        let tool: &str = if is_c { &gcc } else { &gxx };
        let mut args: Vec<String> = vec!["-c".to_string(), "-O2".to_string()];
        if is_c {
            args.push("-std=c11".to_string());
        } else {
            args.push("-std=c++20".to_string());
            args.push("-fno-exceptions".to_string());
            args.push("-fno-rtti".to_string());
        }
        args.push("-I".to_string());
        args.push(include_dir.to_string_lossy().into_owned());
        args.push("-o".to_string());
        args.push(object.to_string_lossy().into_owned());
        args.push(source.to_string_lossy().into_owned());
        run(tool, &args);
        objects.push(object.to_string_lossy().into_owned());
    }

    let archive = out_dir.join("libsheaf_native.a");
    let mut ar_args: Vec<String> = vec!["rcs".to_string(), archive.to_string_lossy().into_owned()];
    ar_args.extend(objects);
    run(&ar, &ar_args);

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=sheaf_native");
}
