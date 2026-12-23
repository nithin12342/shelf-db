// Timestamp: 2026-12-22_12-17-34 +05:30
// Single installed binary that exposes every verified ShelfDB feature.

#[path = "shelfdb_all/cluster.rs"]
mod cluster;
#[path = "shelfdb_all/complexity_cmd.rs"]
mod complexity_cmd;
#[path = "shelfdb_all/linux.rs"]
mod linux;
#[path = "shelfdb_all/speed_cmd.rs"]
mod speed_cmd;
#[path = "shelfdb_all/dist.rs"]
mod dist;
#[path = "shelfdb_all/duckdb_parity_cmd.rs"]
mod duckdb_parity_cmd;
#[path = "shelfdb_all/full_6m_verify_cmd.rs"]
mod full_6m_verify_cmd;
#[path = "shelfdb_all/meta.rs"]
mod meta;
#[path = "shelfdb_all/native.rs"]
mod native;
#[path = "shelfdb_all/pipeline_cmd.rs"]
mod pipeline_cmd;
#[path = "shelfdb_all/seq.rs"]
mod seq;
#[path = "shelfdb_all/sqlite_cmd.rs"]
mod sqlite_cmd;
#[path = "shelfdb_all/tpch_full_cmd.rs"]
mod tpch_full_cmd;
#[path = "shelfdb_all/tql_file_cmd.rs"]
mod tql_file_cmd;
#[path = "shelfdb_all/universal_verify_cmd.rs"]
mod universal_verify_cmd;

use serde_json::{json, Value};
use std::ffi::OsString;
use std::process::ExitCode;

fn help() -> Value {
    json!({
        "binary": "shelfdb_all",
        "commands": [
            "native", "meta", "seq", "dist", "pipeline", "cluster", "sqlite", "io_uring", "complexity", "speed", "full-6m-verify", "universal-verify", "duckdb-parity-verify", "tpch-full [--lineitem <PATH>]", "tql-file <PATH> [--rows-only]", "tql <PROGRAM>"
        ],
        "rule": "one query language: Topological Query Language"
    })
}

fn run(command: &str) -> Result<Value, String> {
    match command {
        "native" => native::run(),
        "meta" => meta::run(),
        "seq" => seq::run(),
        "dist" => dist::run(),
        "full-6m-verify" => full_6m_verify_cmd::run(),
        "universal-verify" => universal_verify_cmd::run(),
        "duckdb-parity-verify" => duckdb_parity_cmd::run(),
        "pipeline" => pipeline_cmd::run(),
        "cluster" => cluster::run(),
        "sqlite" => sqlite_cmd::run(),
        "io_uring" => linux::run(),
        "complexity" => complexity_cmd::run(),
        "speed" => speed_cmd::run(),
        "--help" | "-h" | "help" => Ok(help()),
        other => Err(format!("unknown command: {other}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let command = match args.first() {
        Some(value) => value.to_string_lossy().into_owned(),
        None => {
            eprintln!("shelfdb_all: missing command. Use shelfdb_all --help");
            return ExitCode::FAILURE;
        }
    };
    if command == "tpch-full" {
        return match tpch_full_cmd::run_from(&args) {
            Ok(value) => {
                println!("{value}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("shelfdb_all: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if command == "tql" || command == "tql-file" {
        return match tql_file_cmd::run_from(&args) {
            Ok(value) => {
                println!("{value}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("shelfdb_all: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() > 1 {
        eprintln!("shelfdb_all: unexpected argument. Use shelfdb_all <command>");
        return ExitCode::FAILURE;
    }
    match run(&command) {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("shelfdb_all: {error}");
            ExitCode::FAILURE
        }
    }
}
