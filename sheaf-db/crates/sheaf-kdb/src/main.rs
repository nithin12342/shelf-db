// sheaf-kdb - drive a kdb+ engine through its C API for a measured comparison.
// Timestamp: 2026-12-01_21-30-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
//
// Usage: sheaf-kdb --dll <q.dll> --qhome <dir> --csv <quotes.csv> --out <json>
//                  [--reps 5]
//
// The engine loads the same rows that ShelfDB exported. One generated q script
// holds the table, the six queries, the warm-up pass and the timed passes. The
// script writes its own timing file and its own result files, so a failure
// leaves no marker file and the harness stops.
mod engine;
mod queries;

use engine::Engine;
use std::fs;
use std::time::Instant;

struct Arguments {
    dll: String,
    qhome: String,
    csv: String,
    out: String,
    reps: usize,
}

fn parse() -> Result<Arguments, String> {
    let (mut dll, mut qhome, mut csv, mut out) = (None, None, None, None);
    let mut reps = 5usize;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} requires a value"));
        match arg.as_str() {
            "--dll" => dll = Some(value()?),
            "--qhome" => qhome = Some(value()?),
            "--csv" => csv = Some(value()?),
            "--out" => out = Some(value()?),
            "--reps" => reps = value()?.parse().map_err(|_| "--reps requires an integer")?,
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    if reps == 0 {
        return Err("--reps must be greater than zero".into());
    }
    Ok(Arguments {
        dll: dll.ok_or("--dll is required")?,
        qhome: qhome.ok_or("--qhome is required")?,
        csv: csv.ok_or("--csv is required")?,
        out: out.ok_or("--out is required")?,
        reps,
    })
}

/// Absolute path with forward slashes. q treats a backslash as an escape.
fn absolute(path: &str) -> String {
    let path = std::path::Path::new(path);
    let full = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };
    full.to_string_lossy().replace('\\', "/")
}

fn read_rows(path: &str) -> Result<Vec<(i64, f64, i64)>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let mut rows = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 3 {
            return Err(format!("line {} must hold three fields", number + 1));
        }
        let i: i64 = fields[0].parse().map_err(|_| format!("line {}: i is not an integer", number + 1))?;
        let price: f64 = fields[1].parse().map_err(|_| format!("line {}: price is not numeric", number + 1))?;
        let size: i64 = fields[2].parse().map_err(|_| format!("line {}: size is not an integer", number + 1))?;
        rows.push((i, price, size));
    }
    Ok(rows)
}

/// One q expression that creates the quotes table. Integer columns use long
/// literals and the price column uses float literals.
fn table_expression(rows: &[(i64, f64, i64)]) -> String {
    let mut text = String::with_capacity(rows.len() * 24 + 32);
    text.push_str("([]i:");
    for (index, (value, _, _)) in rows.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        text.push_str(&value.to_string());
    }
    text.push_str(";price:");
    for (index, (_, cost, _)) in rows.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        text.push_str(&format!("{cost:?}"));
    }
    text.push_str(";size:");
    for (index, (_, _, amount)) in rows.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        text.push_str(&amount.to_string());
    }
    text.push(')');
    text
}

/// The whole measurement happens inside q so that every timed region is one
/// evaluation and no quoting crosses the C boundary.
fn script(table: &str, base: &str, timings: &str, identity: &str, done: &str, error: &str, reps: usize) -> String {
    let mut text = String::new();
    text.push_str("quotes:");
    text.push_str(table);
    text.push_str(";\n");
    text.push_str("run:{[qs] s:.z.P; r:value qs; e:.z.P; (\"j\"$e-s; count r)};\n");
    text.push_str("bench:{[name;qs;tag]\n");
    text.push_str("  run qs;\n");
    text.push_str(&format!("  a:run each {reps}#enlist qs;\n"));
    text.push_str("  d:asc a[;0]; c:first a[;1];\n");
    text.push_str("  (hsym `$\"");
    text.push_str(base);
    text.push_str("/kdb_\",tag,\".csv\") 0: csv 0: value qs;\n");
    text.push_str("  TT,::enlist \",\" sv (name;string c;string d[");
    text.push_str(&format!("{}", reps / 2));
    text.push_str("];string min d;string max d);\n");
    text.push_str("  };\n");
    text.push_str("main:{[]\n");
    text.push_str("  TT::();\n");
    for query in queries::QUERIES.iter() {
        text.push_str(&format!("  bench[\"{}\";\"{}\";\"{}\"];\n", query.name, query.text, query.result));
    }
    text.push_str("  (hsym `$\"");
    text.push_str(identity);
    text.push_str("\") 0: enlist \",\" sv ((string count quotes);(string sum quotes[`price]);(string sum quotes[`size]));\n");
    text.push_str("  (hsym `$\"");
    text.push_str(timings);
    text.push_str("\") 0: TT;\n");
    text.push_str("  (hsym `$\"");
    text.push_str(done);
    text.push_str("\") 0: enlist \"done\";\n");
    text.push_str("  };\n");
    text.push_str("fail:{[x] (hsym `$\"");
    text.push_str(error);
    text.push_str("\") 0: enlist x};\n");
    text.push_str("@[main; ::; fail];\n");
    text
}

/// One timing line that the q script wrote.
struct Timing {
    name: String,
    rows: usize,
    median: u128,
    min: u128,
    max: u128,
}

/// Read the timing file that q wrote: name,rows,median_ns,min_ns,max_ns.
fn read_timings(path: &str) -> Result<Vec<Timing>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let mut records = Vec::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 5 {
            return Err(format!("timing line must hold five fields: {line}"));
        }
        let rows = fields[1].parse().map_err(|_| format!("bad row count: {line}"))?;
        let median = fields[2].parse().map_err(|_| format!("bad median: {line}"))?;
        let min = fields[3].parse().map_err(|_| format!("bad minimum: {line}"))?;
        let max = fields[4].parse().map_err(|_| format!("bad maximum: {line}"))?;
        records.push(Timing { name: fields[0].to_string(), rows, median, min, max });
    }
    Ok(records)
}

/// First and last data line of a result file. The first line is the header.
fn edges(path: &str) -> Result<(String, String, String), String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let mut lines = text.lines().filter(|line| !line.is_empty());
    let header = lines.next().ok_or_else(|| format!("{path} is empty"))?.to_string();
    let body: Vec<&str> = lines.collect();
    Ok((
        header,
        body.first().map(|line| line.to_string()).unwrap_or_default(),
        body.last().map(|line| line.to_string()).unwrap_or_default(),
    ))
}

fn json_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn main() {
    let arguments = match parse() {
        Ok(arguments) => arguments,
        Err(error) => {
            eprintln!("sheaf-kdb: {error}");
            std::process::exit(2);
        }
    };
    let out = absolute(&arguments.out);
    let base = std::path::Path::new(&out).parent().map(|path| path.to_string_lossy().to_string()).unwrap_or_default();
    let stem = std::path::Path::new(&out).file_stem().unwrap_or_default().to_string_lossy().to_string();
    let timings = format!("{out}.timings.csv");
    let identity_path = format!("{out}.identity.csv");
    let done = format!("{out}.done");
    let error_path = format!("{out}.qerr.txt");
    let _ = fs::remove_file(&done);
    let _ = fs::remove_file(&error_path);

    let started = Instant::now();
    let engine = match Engine::open(&arguments.dll, &arguments.qhome) {
        Ok(engine) => engine,
        Err(error) => {
            eprintln!("sheaf-kdb: cannot start the engine: {error}");
            std::process::exit(2);
        }
    };
    let init_us = started.elapsed().as_micros();
    let rows = match read_rows(&arguments.csv) {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("sheaf-kdb: {error}");
            std::process::exit(2);
        }
    };
    let load = Instant::now();
    let table = table_expression(&rows);
    let program = script(&table, &base, &timings, &identity_path, &done, &error_path, arguments.reps);
    let script_path = format!("{out}.bench.q");
    if let Err(error) = fs::write(&script_path, &program) {
        eprintln!("sheaf-kdb: cannot write the script: {error}");
        std::process::exit(2);
    }
    engine.eval(&format!("system \"l {script_path}\""));
    let load_us = load.elapsed().as_micros();
    if !std::path::Path::new(&done).exists() {
        let message = fs::read_to_string(&error_path).unwrap_or_else(|_| "no q error recorded".into());
        eprintln!("sheaf-kdb: the benchmark script did not finish: {}", message.trim());
        eprintln!("sheaf-kdb: the generated script is {script_path}");
        std::process::exit(2);
    }
    let identity = fs::read_to_string(&identity_path).unwrap_or_default().trim().to_string();
    let fields: Vec<&str> = identity.split(',').collect();
    let parsed = fields.len() == 3
        && fields[0].parse::<usize>().ok() == Some(rows.len())
        && fields[1].parse::<f64>().map(|value| value == rows.iter().map(|row| row.1).sum::<f64>()).unwrap_or(false)
        && fields[2].parse::<i64>().ok() == Some(rows.iter().map(|row| row.2).sum::<i64>());
    println!("identity: engine={identity} export rows={} price_sum={:?} size_sum={}",
        rows.len(), rows.iter().map(|row| row.1).sum::<f64>(), rows.iter().map(|row| row.2).sum::<i64>());
    if !parsed {
        eprintln!("sheaf-kdb: the engine did not load the exported rows");
        std::process::exit(2);
    }
    let records = match read_timings(&timings) {
        Ok(records) => records,
        Err(error) => {
            eprintln!("sheaf-kdb: {error}");
            std::process::exit(2);
        }
    };
    let mut entries = Vec::new();
    for Timing { name, rows: count, median, min, max } in records {
        let query = queries::QUERIES.iter().find(|query| query.name == name)
            .unwrap_or_else(|| { eprintln!("sheaf-kdb: unknown query {name}"); std::process::exit(2) });
        if count != query.expected_rows {
            eprintln!("sheaf-kdb: {name} returned {count} rows, expected {}", query.expected_rows);
            std::process::exit(2);
        }
        let result_path = format!("{base}/{stem}_{}.csv", query.result);
        let (header, first, last) = match edges(&result_path) {
            Ok(edges) => edges,
            Err(error) => {
                eprintln!("sheaf-kdb: {error}");
                std::process::exit(2);
            }
        };
        entries.push(format!(
            "    {{\"query\": {}, \"rows\": {}, \"reps\": {}, \"median_ns\": {}, \"median_us\": {}, \"min_us\": {}, \"max_us\": {}, \"columns\": {}, \"first\": {}, \"last\": {}}}",
            json_text(&name),
            count,
            arguments.reps,
            median,
            median as f64 / 1000.0,
            min as f64 / 1000.0,
            max as f64 / 1000.0,
            json_text(&header),
            json_text(&first),
            json_text(&last)
        ));
        println!("{name}: rows={count} median_us={:.1} min_us={:.1} max_us={:.1}", median as f64 / 1000.0, min as f64 / 1000.0, max as f64 / 1000.0);
    }
    let document = format!(
        "{{\n  \"command\": \"sheaf-kdb\",\n  \"engine\": \"kdb+ 5f (KDB-X) through q.dll, one worker thread\",\n  \"csv\": {},\n  \"rows\": {},\n  \"init_us\": {},\n  \"load_us\": {},\n  \"identity\": {},\n  \"timing_basis\": \"in-process .z.P around one value evaluation, nanosecond long cast\",\n  \"results\": [\n{}\n  ]\n}}\n",
        json_text(&arguments.csv),
        rows.len(),
        init_us,
        load_us,
        json_text(&identity),
        entries.join(",\n")
    );
    match fs::write(&out, document) {
        Ok(()) => println!("sheaf-kdb wrote {out} ({} rows)", rows.len()),
        Err(error) => {
            eprintln!("sheaf-kdb: cannot write output: {error}");
            std::process::exit(2);
        }
    }
}
