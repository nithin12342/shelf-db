// Timestamp: 2026-12-06_18-35-37 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// sqlite_support/mod.rs - shared harness for output equivalence against
// SQLite 3.44.4.
//
// The harness reads real rows from the TPC-H shaped CSV files in this
// repository, loads the same rows into ShelfDB and into SQLite, runs one
// query on each engine, and compares the two result sets field by field.
// The expected value comes from SQLite, so no constant produces the result.

use rusqlite::types::Value as SqlValue;
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sheaf_app::model::{QueryOutput, Value};
use sheaf_app::topological::execute_bulk;

/// The dataset folder that holds the 100 customer, 400 order, and 800
/// lineitem rows. The same rows were loaded into SQLite, PostgreSQL, and
/// MongoDB in the trilateral run of 2026-11-29.
const DATASET: &str = "results/trilateral_same_env_2026-11-29_18-07-30/data_clean";

pub const SOLVE: &str =
    "SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005)";

/// One declared field type. The harness uses it for the TQL declaration, the
/// SQLite declaration, and the comparison rule.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Int,
    Float,
    Text,
}

/// One stored table. The CSV files have no header row, so the column order
/// is declared here and checked against the field count of each row.
pub struct Table {
    file: &'static str,
    sql_name: &'static str,
    cell_type: &'static str,
    hyper_type: &'static str,
    columns: &'static [(&'static str, Kind)],
}

pub const CUSTOMER: Table = Table {
    file: "customer.csv",
    sql_name: "customer",
    cell_type: "CustomerRow",
    hyper_type: "Customer",
    columns: &[
        ("c_id", Kind::Int),
        ("c_name", Kind::Text),
        ("c_segment", Kind::Text),
        ("c_balance", Kind::Float),
    ],
};

pub const ORDERS: Table = Table {
    file: "orders.csv",
    sql_name: "orders",
    cell_type: "OrderRow",
    hyper_type: "Order",
    columns: &[
        ("o_id", Kind::Int),
        ("o_customer", Kind::Int),
        ("o_status", Kind::Text),
        ("o_total", Kind::Float),
    ],
};

pub const LINEITEM: Table = Table {
    file: "lineitem.csv",
    sql_name: "lineitem",
    cell_type: "LineItemRow",
    hyper_type: "LineItem",
    columns: &[
        ("l_id", Kind::Int),
        ("l_order", Kind::Int),
        ("l_part", Kind::Int),
        ("l_quantity", Kind::Float),
        ("l_price", Kind::Float),
        ("l_return", Kind::Text),
    ],
};

fn dataset_path(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join(DATASET)
        .join(file)
}

/// Read one header-less CSV file. The check on the field count rejects a
/// changed data file instead of reading shifted columns.
pub fn load(table: &Table) -> Vec<Vec<String>> {
    let path = dataset_path(table.file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "unsupported: cannot read the dataset {}: {error}",
            path.display()
        )
    });
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let fields: Vec<String> = line.split(',').map(|f| f.trim().to_string()).collect();
        assert_eq!(
            fields.len(),
            table.columns.len(),
            "{} line {} has {} fields, the declared layout has {}",
            table.file,
            index + 1,
            fields.len(),
            table.columns.len()
        );
        rows.push(fields);
    }
    assert!(!rows.is_empty(), "{} has no rows", table.file);
    rows
}

fn tql_kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Int => "u64",
        Kind::Float => "f64",
        Kind::Text => "string",
    }
}

fn sql_kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Int => "INTEGER",
        Kind::Float => "REAL",
        Kind::Text => "TEXT",
    }
}

fn sql_text(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn tql_text(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\\\""))
}

/// Build the complete TQL program: the type declarations, one cell and one
/// hypercell per input row, and the MATCH statement.
pub fn tql_program(table: &Table, rows: &[Vec<String>], match_tail: &str) -> String {
    let fields = table
        .columns
        .iter()
        .map(|(name, kind)| format!("{name}: {}", tql_kind(*kind)))
        .collect::<Vec<_>>()
        .join(", ");
    let mut source = format!(
        "DEFINE CELL TYPE {cell} (dim: 0, discrete: {{ {fields} }}, continuous: Float32[1]);\n\
         DEFINE HYPERCELL TYPE {hyper} (dim: 1, discrete: {{ }}, continuous: Float32[1]);\n\
         DEFINE MORPHISM {cell}To{hyper}: {cell} -> {hyper} USING PROJECTION {{ }} AND MATRIX [[1.0]];\n",
        cell = table.cell_type,
        hyper = table.hyper_type,
    );
    for (index, row) in rows.iter().enumerate() {
        let pairs = table
            .columns
            .iter()
            .zip(row)
            .map(|((name, kind), raw)| {
                let literal = match kind {
                    Kind::Int | Kind::Float => raw.clone(),
                    Kind::Text => tql_text(raw),
                };
                format!("{name}: {literal}")
            })
            .collect::<Vec<_>>()
            .join(", ");
        let id = index + 1;
        source.push_str(&format!(
            "INSERT CELL {cell}({id}) DISCRETE {{ {pairs} }} CONTINUOUS [1.0];\n",
            cell = table.cell_type
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL {hyper}({hid}) OVER BOUNDARY [{cell}({id})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
            hyper = table.hyper_type,
            hid = 900_000 + id,
            cell = table.cell_type
        ));
    }
    source.push_str(&format!(
        "MATCH HYPERCELL t: {hyper} OVER (r: {cell}) {match_tail}\n",
        hyper = table.hyper_type,
        cell = table.cell_type
    ));
    source
}

/// Build the SQLite script: the table declaration, one INSERT per row, and
/// the SELECT that the test compares against.
pub fn sql_script(table: &Table, rows: &[Vec<String>], select: &str) -> String {
    let fields = table
        .columns
        .iter()
        .map(|(name, kind)| format!("{name} {}", sql_kind(*kind)))
        .collect::<Vec<_>>()
        .join(", ");
    let mut script = format!("CREATE TABLE {}({fields});\n", table.sql_name);
    for row in rows {
        let values = table
            .columns
            .iter()
            .zip(row)
            .map(|((_, kind), raw)| match kind {
                Kind::Int | Kind::Float => raw.clone(),
                Kind::Text => sql_text(raw),
            })
            .collect::<Vec<_>>()
            .join(",");
        script.push_str(&format!(
            "INSERT INTO {} VALUES ({values});\n",
            table.sql_name
        ));
    }
    script.push_str(select);
    script.push('\n');
    script
}

/// Run one script in an in process SQLite database and return the rows.
/// The reference engine is a real SQLite library. No external shell is used.
pub fn sqlite(script: &str) -> Vec<Vec<String>> {
    let mut setup = String::new();
    let mut query = String::new();
    let mut in_query = false;
    for line in script.lines() {
        if !in_query && line.trim().to_ascii_uppercase().starts_with("SELECT") {
            in_query = true;
        }
        if in_query {
            query.push_str(line);
            query.push('\n');
        } else {
            setup.push_str(line);
            setup.push('\n');
        }
    }
    assert!(!query.is_empty(), "the SQLite script has no SELECT statement");
    let connection = Connection::open_in_memory().expect("open an in memory SQLite database");
    connection
        .execute_batch(&setup)
        .expect("load the real CSV rows into SQLite");
    let mut statement = connection.prepare(&query).expect("prepare the SQLite query");
    let columns = statement.column_count();
    let mapped = statement
        .query_map([], |row| {
            (0..columns)
                .map(|index| {
                    let value: SqlValue = row.get(index)?;
                    Ok(match value {
                        SqlValue::Null => String::new(),
                        SqlValue::Integer(v) => v.to_string(),
                        SqlValue::Real(v) => v.to_string(),
                        SqlValue::Text(v) => v,
                        SqlValue::Blob(v) => format!("{v:?}"),
                    })
                })
                .collect::<Result<Vec<String>, rusqlite::Error>>()
        })
        .expect("run the SQLite query");
    mapped
        .map(|row| row.expect("read one SQLite result row"))
        .collect()
}

fn tql_number(value: &Value) -> Option<f64> {
    match value {
        Value::Int(v) => Some(*v as f64),
        Value::Float(v) => Some(*v),
        _ => None,
    }
}

/// Compare one field. A type mismatch, a NULL against a value, or a value
/// outside the tolerance fails the test with the case name and the position.
fn check_field(case: &str, row: usize, column: usize, kind: Kind, got: &Value, want: &str) {
    match kind {
        Kind::Int => {
            let parsed = want
                .parse::<i64>()
                .unwrap_or_else(|_| panic!("{case} row {row} column {column}: SQLite gave {want:?}"));
            match got {
                Value::Int(v) if *v == parsed => {}
                other => panic!(
                    "{case} row {row} column {column}: ShelfDB gave {other:?}, SQLite gave {parsed}"
                ),
            }
        }
        Kind::Float => {
            let parsed = want
                .parse::<f64>()
                .unwrap_or_else(|_| panic!("{case} row {row} column {column}: SQLite gave {want:?}"));
            let actual = tql_number(got)
                .unwrap_or_else(|| panic!("{case} row {row} column {column}: ShelfDB gave {got:?}"));
            let tolerance = 1e-9 * parsed.abs().max(1.0);
            assert!(
                (actual - parsed).abs() <= tolerance,
                "{case} row {row} column {column}: ShelfDB gave {actual}, SQLite gave {parsed}"
            );
        }
        Kind::Text => match got {
            Value::Text(v) if v == want => {}
            other => panic!(
                "{case} row {row} column {column}: ShelfDB gave {other:?}, SQLite gave {want:?}"
            ),
        },
    }
}

/// Compare a finished ShelfDB result against the SQLite rows.
pub fn compare(case: &str, kinds: &[Kind], out: &QueryOutput, expected: &[Vec<String>]) {
    assert_eq!(
        out.columns.len(),
        kinds.len(),
        "{case}: ShelfDB emitted {} columns, the test expects {}",
        out.columns.len(),
        kinds.len()
    );
    assert_eq!(
        out.rows.len(),
        expected.len(),
        "{case}: ShelfDB returned {} rows, SQLite returned {}. ShelfDB columns: {:?}",
        out.rows.len(),
        expected.len(),
        out.columns
    );
    for (index, (row, want)) in out.rows.iter().zip(expected).enumerate() {
        assert_eq!(
            row.len(),
            kinds.len(),
            "{case} row {index}: ShelfDB returned {} fields",
            row.len()
        );
        for (column, (kind, value)) in kinds.iter().zip(want).enumerate() {
            check_field(case, index, column, *kind, &row[column], value);
        }
    }
}

/// Run one case on both engines and compare the results.
pub fn equivalent(case: &str, table: &Table, kinds: &[Kind], select: &str, match_tail: &str) {
    let rows = load(table);
    let expected = sqlite(&sql_script(table, &rows, select));
    let program = tql_program(table, &rows, match_tail);
    let out = execute_bulk(&program)
        .unwrap_or_else(|error| panic!("{case}: the production executor rejected the query: {error}"));
    compare(case, kinds, &out, &expected);
}

/// Linear interpolation, the PostgreSQL `percentile_cont` definition.
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let position = q * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower as f64)
}

pub fn sample_stddev(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let variance = values
        .iter()
        .map(|value| (value - mean) * (value - mean))
        .sum::<f64>()
        / (n - 1.0);
    variance.sqrt()
}

/// Group the raw SQLite customer rows by segment and keep the amounts in
/// sorted order. The distribution aggregates read this map.
pub fn grouped_amounts(raw: &[Vec<String>]) -> BTreeMap<String, Vec<f64>> {
    let mut groups: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for row in raw {
        groups
            .entry(row[0].clone())
            .or_default()
            .push(row[1].parse::<f64>().expect("a real balance"));
    }
    groups
}
