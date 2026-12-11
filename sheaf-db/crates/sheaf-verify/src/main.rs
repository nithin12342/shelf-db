// sheaf-verify - recompute the six canonical results and check every engine.
// Timestamp: 2026-12-01_22-05-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
//
// The expected result is folded from the same 100000 rows that every engine
// loaded. No expected value is written into this file as a constant. Two
// checks run:
//   1. ShelfDB result files hold the same checksum and row count.
//   2. Every external result CSV holds the same values in the same order.
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
enum Cell {
    Int(i64),
    Float(f64),
}

impl Cell {
    /// Match sheaf-app Value::text. An integer prints its digits and a float
    /// prints through Rust f64::to_string.
    fn text(&self) -> String {
        match self {
            Cell::Int(value) => value.to_string(),
            Cell::Float(value) => value.to_string(),
        }
    }

    fn number(&self) -> f64 {
        match self {
            Cell::Int(value) => *value as f64,
            Cell::Float(value) => *value,
        }
    }
}

struct Expected {
    query: &'static str,
    aliases: &'static [&'static str],
    rows: Vec<Vec<Cell>>,
}

impl Expected {
    /// The same text shape that sheaf-app uses for its checksum.
    fn checksum(&self) -> String {
        let mut text = String::new();
        for row in &self.rows {
            for cell in row {
                text.push_str(&cell.text());
                text.push('\u{1f}');
            }
            text.push('\n');
        }
        format!("{:016x}", fnv(text.as_bytes()))
    }
}

fn fnv(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Fold the stored rows into the six canonical results. The rows arrive in
/// `i` order, so a single pass gives every group in ascending bucket order.
fn expected(rows: &[(i64, f64, i64)]) -> Vec<Expected> {
    let mut window = Vec::new();
    let mut single = Vec::new();
    let mut index = 0;
    while index < rows.len() {
        let bucket = rows[index].0 / 60;
        let start = index;
        let (mut price, mut size) = (0.0f64, 0i64);
        while index < rows.len() && rows[index].0 / 60 == bucket {
            price += rows[index].1;
            size += rows[index].2;
            index += 1;
        }
        let count = (index - start) as f64;
        window.push(vec![Cell::Int(bucket), Cell::Float(price / count), Cell::Int(size)]);
        if bucket < 60 {
            single.push(vec![Cell::Int(bucket), Cell::Float(price / count)]);
        }
    }

    let mut slice_price = 0.0f64;
    let mut slice_size = 0i64;
    let mut slice_count = 0usize;
    let mut scan_price = 0.0f64;
    let mut point = Vec::new();
    let mut lastpoint = Vec::new();
    for (i, price, size) in rows {
        if *i >= 900 && *i < 4500 {
            slice_price += *price;
            slice_size += *size;
            slice_count += 1;
        }
        scan_price += *price;
        if *i == 2535 {
            point = vec![vec![Cell::Float(*price), Cell::Int(*size)]];
        }
        lastpoint = vec![vec![Cell::Int(*i), Cell::Float(*price), Cell::Int(*size)]];
    }

    vec![
        Expected { query: "window", aliases: &["window"], rows: window },
        Expected {
            query: "slice",
            aliases: &["slice"],
            rows: vec![vec![
                Cell::Float(slice_price / slice_count as f64),
                Cell::Int(slice_size),
            ]],
        },
        Expected { query: "point", aliases: &["point"], rows: point },
        Expected {
            query: "scan",
            aliases: &["scan"],
            rows: vec![vec![Cell::Float(scan_price / rows.len() as f64)]],
        },
        Expected { query: "single-groupby-1-1-1", aliases: &["single-groupby-1-1-1", "single"], rows: single },
        Expected { query: "lastpoint", aliases: &["lastpoint"], rows: lastpoint },
    ]
}

fn read_rows(path: &Path) -> Result<Vec<(i64, f64, i64)>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut rows = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 3 {
            return Err(format!("line {} must hold three fields", number + 1));
        }
        let index: i64 = fields[0].parse().map_err(|_| format!("line {}: i is not an integer", number + 1))?;
        let price: f64 = fields[1].parse().map_err(|_| format!("line {}: price is not numeric", number + 1))?;
        let size: i64 = fields[2].parse().map_err(|_| format!("line {}: size is not an integer", number + 1))?;
        rows.push((index, price, size));
    }
    Ok(rows)
}

/// Read a result CSV. The first line is a header and is skipped. Each value is
/// parsed as a number, and quote marks are removed.
fn read_result(path: &Path) -> Result<Vec<Vec<f64>>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header = lines.next().ok_or_else(|| format!("{} is empty", path.display()))?;
    let mut rows = Vec::new();
    for (number, line) in lines.enumerate() {
        let mut row = Vec::new();
        for field in line.split(',') {
            let clean = field.trim().trim_matches('"').trim();
            let value: f64 = clean
                .parse()
                .map_err(|_| format!("{} line {}: {clean:?} is not a number", path.display(), number + 2))?;
            row.push(value);
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return Err(format!("{} holds a header and no data (header {header:?})", path.display()));
    }
    Ok(rows)
}

/// Compare one engine result with the expected cells. Integers must match
/// exactly. Floats use a relative tolerance of 1e-9.
fn compare(actual: &[Vec<f64>], wanted: &[Vec<Cell>]) -> Result<(), String> {
    if actual.len() != wanted.len() {
        return Err(format!("row count {} does not match {}", actual.len(), wanted.len()));
    }
    for (index, (row, want)) in actual.iter().zip(wanted.iter()).enumerate() {
        if row.len() != want.len() {
            return Err(format!("row {index}: {} columns do not match {}", row.len(), want.len()));
        }
        for (column, (value, cell)) in row.iter().zip(want.iter()).enumerate() {
            let target = cell.number();
            let tolerance = 1e-9 * target.abs().max(1.0);
            if (value - target).abs() > tolerance {
                return Err(format!("row {index} column {column}: {value} does not match {target}"));
            }
        }
    }
    Ok(())
}

fn find_result(directory: &Path, aliases: &[&str]) -> Result<PathBuf, String> {
    let entries = fs::read_dir(directory).map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
    let mut matches = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("csv") {
            continue;
        }
        let stem = path.file_stem().and_then(|value| value.to_str()).unwrap_or("");
        if aliases.iter().any(|alias| stem.ends_with(&format!("_{alias}"))) {
            matches.push(path);
        }
    }
    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(format!("no result CSV for {} in {}", aliases[0], directory.display())),
        _ => Err(format!("more than one result CSV for {} in {}", aliases[0], directory.display())),
    }
}

struct Arguments {
    csv: String,
    shelfdb: Vec<(String, String)>,
    engines: Vec<(String, String)>,
    out: String,
}

fn parse() -> Result<Arguments, String> {
    let (mut csv, mut out) = (None, None);
    let mut shelfdb = Vec::new();
    let mut engines = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} requires a value"));
        match arg.as_str() {
            "--csv" => csv = Some(value()?),
            "--out" => out = Some(value()?),
            "--shelfdb" => {
                let text = value()?;
                let (label, path) = text.split_once('=').ok_or("--shelfdb needs label=path")?;
                shelfdb.push((label.to_string(), path.to_string()));
            }
            "--engine" => {
                let text = value()?;
                let (label, path) = text.split_once('=').ok_or("--engine needs label=dir")?;
                engines.push((label.to_string(), path.to_string()));
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    if shelfdb.is_empty() && engines.is_empty() {
        return Err("give at least one --shelfdb or --engine".into());
    }
    Ok(Arguments {
        csv: csv.ok_or("--csv is required")?,
        shelfdb,
        engines,
        out: out.ok_or("--out is required")?,
    })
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
            eprintln!("sheaf-verify: {error}");
            std::process::exit(2);
        }
    };
    let rows = match read_rows(Path::new(&arguments.csv)) {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("sheaf-verify: {error}");
            std::process::exit(2);
        }
    };
    let wanted = expected(&rows);
    println!("input: {} rows from {}", rows.len(), arguments.csv);
    for sample in &wanted {
        println!("expected {}: rows={} checksum={}", sample.query, sample.rows.len(), sample.checksum());
    }

    let mut failures = 0usize;
    let mut checks = Vec::new();

    for (label, path) in &arguments.shelfdb {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("sheaf-verify: cannot read {path}: {error}");
                std::process::exit(2);
            }
        };
        let document: serde_json::Value = match serde_json::from_str(&text) {
            Ok(document) => document,
            Err(error) => {
                eprintln!("sheaf-verify: {path} is not JSON: {error}");
                std::process::exit(2);
            }
        };
        let results = document["results"].as_array().cloned().unwrap_or_default();
        for sample in &wanted {
            let record = results.iter().find(|record| record["query"] == sample.query);
            let (ok, detail) = match record {
                Some(record) => {
                    let checksum = record["checksum"].as_str().unwrap_or("");
                    let count = record["output_rows"].as_u64().unwrap_or(0) as usize;
                    if checksum != sample.checksum() {
                        (false, format!("checksum {checksum} does not match {}", sample.checksum()))
                    } else if count != sample.rows.len() {
                        (false, format!("row count {count} does not match {}", sample.rows.len()))
                    } else {
                        (true, format!("checksum {checksum}, rows {count}"))
                    }
                }
                None => (false, "no record for this query".to_string()),
            };
            println!("{label} {}: {} {detail}", sample.query, if ok { "pass" } else { "FAIL" });
            if !ok {
                failures += 1;
            }
            checks.push(format!(
                "    {{\"source\": {}, \"query\": {}, \"ok\": {}, \"detail\": {}}}",
                json_text(label),
                json_text(sample.query),
                ok,
                json_text(&detail)
            ));
        }
    }

    for (label, directory) in &arguments.engines {
        let directory = Path::new(directory);
        for sample in &wanted {
            let path = match find_result(directory, sample.aliases) {
                Ok(path) => path,
                Err(error) => {
                    eprintln!("sheaf-verify: {error}");
                    std::process::exit(2);
                }
            };
            let actual = match read_result(&path) {
                Ok(actual) => actual,
                Err(error) => {
                    eprintln!("sheaf-verify: {error}");
                    std::process::exit(2);
                }
            };
            let (ok, detail) = match compare(&actual, &sample.rows) {
                Ok(()) => (true, format!("{} rows match on every value", actual.len())),
                Err(error) => (false, error),
            };
            println!("{label} {}: {} {detail}", sample.query, if ok { "pass" } else { "FAIL" });
            if !ok {
                failures += 1;
            }
            checks.push(format!(
                "    {{\"source\": {}, \"query\": {}, \"file\": {}, \"ok\": {}, \"detail\": {}}}",
                json_text(label),
                json_text(sample.query),
                json_text(&path.display().to_string()),
                ok,
                json_text(&detail)
            ));
        }
    }

    let document = format!(
        "{{\n  \"command\": \"sheaf-verify\",\n  \"csv\": {},\n  \"rows\": {},\n  \"checks\": {},\n  \"failures\": {},\n  \"results\": [\n{}\n  ]\n}}\n",
        json_text(&arguments.csv),
        rows.len(),
        checks.len(),
        failures,
        checks.join(",\n")
    );
    if let Some(parent) = Path::new(&arguments.out).parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Err(error) = fs::write(&arguments.out, &document) {
        eprintln!("sheaf-verify: cannot write {}: {error}", arguments.out);
        std::process::exit(2);
    }
    println!("{} checks, {} failures, wrote {}", checks.len(), failures, arguments.out);
    if failures > 0 {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A two-row input folds to values that the test computes from first
    /// principles, so a wrong fold fails instead of repeating a constant.
    #[test]
    fn fold_matches_hand_arithmetic() {
        let rows = [(0i64, 2.0f64, 10i64), (1, 4.0, 20)];
        let folded = expected(&rows);
        let window = &folded[0];
        assert_eq!(window.rows.len(), 1);
        assert_eq!(window.rows[0][0].number(), 0.0);
        assert!((window.rows[0][1].number() - 3.0).abs() < 1e-12);
        assert!((window.rows[0][2].number() - 30.0).abs() < 1e-12);
        let scan = &folded[3];
        assert!((scan.rows[0][0].number() - 3.0).abs() < 1e-12);
        let last = &folded[5];
        assert_eq!(last.rows[0][0].number(), 1.0);
        assert!((last.rows[0][2].number() - 20.0).abs() < 1e-12);
    }

    /// A different value must fail the comparison, and the same value must
    /// pass it.
    #[test]
    fn comparison_rejects_a_wrong_value() {
        let wanted = vec![vec![Cell::Int(7), Cell::Float(2.5)]];
        assert!(compare(&[vec![7.0, 2.5]], &wanted).is_ok());
        assert!(compare(&[vec![7.0, 2.6]], &wanted).is_err());
        assert!(compare(&[vec![7.0]], &wanted).is_err());
    }
}
