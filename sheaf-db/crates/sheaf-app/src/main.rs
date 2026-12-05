// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// Local command entry point for the Topological Query Language (TQL).
// The database accepts one query language. There is no SQL command and no
// PostgreSQL wire server.

mod server;

use sheaf_app::{model, service};
use model::MAX_REQUEST_BYTES;
use service::{Application, Request, Response};
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "sheaf-app: local database command interface

Usage:
  sheaf-app tql PROGRAM
  sheaf-app tql-file FILE
  sheaf-app serve [--address ADDRESS] [--connections N]
  sheaf-app --help

TQL means Topological Query Language. It is the only query language.
Quote an inline query as one argument.
Query output uses JavaScript Object Notation (JSON). Each result includes rows,
the executed TQL program, an executable plan, and measured execution statistics.
Input files must be regular files. Queries and file contents cannot exceed 65536 bytes.

serve uses four-byte little-endian length framing around JSON Request and Response objects.
Request fields: language (tql), query (string).
The default serve address is 127.0.0.1:7400.
Only numeric loopback addresses are allowed. IPv6 loopback [::1]:PORT is also allowed.
--connections N stops after N accepted connections, including failed connections. N must be positive.
The server owns the database serially. Connections support repeated requests.
Socket reads and writes use a 30-second timeout. An idle client can block other clients until timeout.
";

enum Input { Text(String), File(PathBuf) }
enum Command {
    Help,
    Query { input: Input },
    Serve { address: SocketAddr, connections: Option<usize> },
}

fn value(args: &mut impl Iterator<Item = OsString>, flag: &str) -> Result<OsString, String> {
    let value = args.next().ok_or_else(|| format!("{flag} requires a value"))?;
    if value.is_empty() || value.to_string_lossy().starts_with("--") || value == "-h" {
        return Err(format!("{flag} requires a value"));
    }
    Ok(value)
}

fn utf8(value: OsString, name: &str) -> Result<String, String> {
    value.into_string().map_err(|_| format!("{name} must use UTF-8"))
}

fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut args = args.into_iter();
    let name = utf8(args.next().ok_or("missing command")?, "command")?;
    let command = match name.as_str() {
        "--help" | "-h" => Command::Help,
        "tql" | "tql-file" => {
            let argument = value(&mut args, &name)?;
            let input = if name.ends_with("-file") { Input::File(PathBuf::from(argument)) }
                else { Input::Text(utf8(argument, "query")?) };
            Command::Query { input }
        }
        "serve" => {
            let mut address = None;
            let mut connections = None;
            while let Some(arg) = args.next() {
                match arg.to_str() {
                    Some("--address") => {
                        if address.is_some() { return Err("--address can appear only once".into()); }
                        let text = utf8(value(&mut args, "--address")?, "address")?;
                        let parsed: SocketAddr = text.parse()
                            .map_err(|_| "--address requires a numeric address and port, for example 127.0.0.1:7400")?;
                        if !parsed.ip().is_loopback() { return Err("--address must be a loopback address".into()); }
                        address = Some(parsed);
                    }
                    Some("--connections") => {
                        if connections.is_some() { return Err("--connections can appear only once".into()); }
                        let number = utf8(value(&mut args, "--connections")?, "connection count")?
                            .parse::<usize>().map_err(|_| "--connections requires a positive integer")?;
                        if number == 0 { return Err("--connections must be greater than zero".into()); }
                        connections = Some(number);
                    }
                    _ => return Err(format!("unknown serve argument: {}", arg.to_string_lossy())),
                }
            }
            let address = address.unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 7400)));
            Command::Serve { address, connections }
        }
        _ => return Err(format!("unknown command or argument: {name}")),
    };
    if let Some(extra) = args.next() {
        return Err(format!("unexpected argument: {}", extra.to_string_lossy()));
    }
    Ok(command)
}

fn read_file(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|error| format!("cannot open '{}': {error}", path.display()))?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() { return Err("query input must be a regular file".into()); }
    if metadata.len() > MAX_REQUEST_BYTES as u64 { return Err("input file exceeds 65536 bytes".into()); }
    // A bounded reader also handles a file that grows after the metadata examination.
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_REQUEST_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    if bytes.len() > MAX_REQUEST_BYTES { return Err("input file exceeds 65536 bytes".into()); }
    String::from_utf8(bytes).map_err(|_| "input file must use UTF-8".into())
}

fn print_json(value: &impl serde::Serialize) -> Result<(), String> {
    let mut output = io::stdout().lock();
    serde_json::to_writer(&mut output, value).map_err(|error| error.to_string())?;
    output.write_all(b"\n").map_err(|error| error.to_string())
}

fn run(command: Command) -> Result<(), String> {
    if matches!(&command, Command::Help) {
        return io::stdout().lock().write_all(HELP.as_bytes()).map_err(|error| error.to_string());
    }
    // Reject invalid input before the query is executed.
    let request = if let Command::Query { input } = &command {
        let query = match input { Input::Text(text) => text.clone(), Input::File(path) => read_file(path)? };
        if query.len() > MAX_REQUEST_BYTES { return Err("query exceeds 65536 bytes".into()); }
        Some(Request { language: "tql".into(), query })
    } else { None };
    match command {
        Command::Help => unreachable!(),
        Command::Query { .. } => {
            let application = Application::new();
            let results = application.execute(&request.ok_or("missing query request")?)?;
            print_json(&Response { ok: true, results, error: None })
        }
        Command::Serve { address, connections } => {
            let listener = server::bind(address).map_err(|error| error.to_string())?;
            eprintln!("serve listening on {} (localhost only, serial database owner)",
                listener.local_addr().map_err(|error| error.to_string())?);
            let application = Application::new();
            let options = server::ServerOptions { connections, ..Default::default() };
            server::serve(listener, &application, options).map_err(|error| error.to_string())
        }
    }
}

fn main() -> ExitCode {
    match parse(std::env::args_os().skip(1)).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sheaf-app: {error}\nUse sheaf-app --help for usage.");
            let _ = print_json(&Response { ok: false, results: Vec::new(), error: Some(error) });
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(words: &[&str]) -> Result<Command, String> {
        parse(words.iter().map(OsString::from))
    }

    #[test]
    fn tql_is_the_only_query_command() {
        assert!(matches!(command(&["tql", "MATCH HYPERCELL t: Tick;"]), Ok(Command::Query { .. })));
        assert!(matches!(command(&["tql-file", "query.tql"]), Ok(Command::Query { .. })));
        assert!(command(&["sql", "SELECT 1"]).is_err());
        assert!(command(&["sql-file", "query.sql"]).is_err());
        assert!(command(&["pgserve"]).is_err());
    }

    #[test]
    fn argument_errors_are_explicit() {
        for words in [vec![], vec!["tql"], vec!["init"],
            vec!["serve", "--connections", "0"], vec!["serve", "--connections", "-1"],
            vec!["serve", "--address", "0.0.0.0:9000"], vec!["serve", "--unknown"],
            vec!["tql-file"], vec!["--mystery"],
            vec!["serve", "--address"], vec!["tql", "x", "extra"]] {
            assert!(command(&words).is_err(), "accepted {words:?}");
        }
    }
}
