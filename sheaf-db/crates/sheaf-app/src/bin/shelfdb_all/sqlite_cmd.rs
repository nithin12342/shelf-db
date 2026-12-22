// Timestamp: 2026-12-22_12-17-34 +05:30

use rusqlite::{types::Value as SqlValue, Connection};
use serde_json::{json, Value};
use sheaf_app::model::Value as TqlValue;
use sheaf_app::topological::execute_bulk;
use std::path::Path;

const DATASET: &str = "results/trilateral_same_env_2026-11-29_18-07-30/data_clean";
const SOLVE: &str = "SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005)";

#[derive(Clone, Copy)]
enum Kind {
    Int,
    Float,
    Text,
}

struct Table {
    file: &'static str,
    sql_name: &'static str,
    cell: &'static str,
    hyper: &'static str,
    columns: &'static [(&'static str, Kind)],
}

static CUSTOMER: Table = Table {
    file: "customer.csv",
    sql_name: "customer",
    cell: "CustomerRow",
    hyper: "Customer",
    columns: &[
        ("c_id", Kind::Int),
        ("c_name", Kind::Text),
        ("c_segment", Kind::Text),
        ("c_balance", Kind::Float),
    ],
};
static ORDERS: Table = Table {
    file: "orders.csv",
    sql_name: "orders",
    cell: "OrderRow",
    hyper: "Order",
    columns: &[
        ("o_id", Kind::Int),
        ("o_customer", Kind::Int),
        ("o_status", Kind::Text),
        ("o_total", Kind::Float),
    ],
};
static LINEITEM: Table = Table {
    file: "lineitem.csv",
    sql_name: "lineitem",
    cell: "LineItemRow",
    hyper: "LineItem",
    columns: &[
        ("l_id", Kind::Int),
        ("l_order", Kind::Int),
        ("l_part", Kind::Int),
        ("l_quantity", Kind::Float),
        ("l_price", Kind::Float),
        ("l_return", Kind::Text),
    ],
};

fn load(table: &Table) -> Result<Vec<Vec<String>>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join(DATASET).join(table.file);
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    Ok(text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect())
}

fn sql_kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Int => "INTEGER",
        Kind::Float => "REAL",
        Kind::Text => "TEXT",
    }
}

fn tql_kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Int => "u64",
        Kind::Float => "f64",
        Kind::Text => "string",
    }
}

fn sql_text(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn tql_text(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\\\""))
}

fn sql_script(table: &Table, rows: &[Vec<String>], select: &str) -> String {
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
        script.push_str(&format!("INSERT INTO {} VALUES ({values});\n", table.sql_name));
    }
    script.push_str(select);
    script.push('\n');
    script
}

fn tql_program(table: &Table, rows: &[Vec<String>], tail: &str) -> String {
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
        cell = table.cell,
        hyper = table.hyper
    );
    for (index, row) in rows.iter().enumerate() {
        let pairs = table
            .columns
            .iter()
            .zip(row)
            .map(|((name, kind), raw)| match kind {
                Kind::Int | Kind::Float => format!("{name}: {raw}"),
                Kind::Text => format!("{name}: {}", tql_text(raw)),
            })
            .collect::<Vec<_>>()
            .join(", ");
        let id = index + 1;
        source.push_str(&format!(
            "INSERT CELL {}({id}) DISCRETE {{ {pairs} }} CONTINUOUS [1.0];\n",
            table.cell
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL {}({}) OVER BOUNDARY [{}({id})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
            table.hyper,
            900_000 + id,
            table.cell
        ));
    }
    source.push_str(&format!(
        "MATCH HYPERCELL t: {} OVER (r: {}) {tail}\n",
        table.hyper, table.cell
    ));
    source
}

fn sqlite_rows(script: &str) -> Result<Vec<Vec<String>>, String> {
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
    let connection = Connection::open_in_memory().map_err(|error| error.to_string())?;
    connection.execute_batch(&setup).map_err(|error| error.to_string())?;
    let mut statement = connection.prepare(&query).map_err(|error| error.to_string())?;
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
        .map_err(|error| error.to_string())?;
    mapped.collect::<Result<Vec<_>, _>>().map_err(|error| error.to_string())
}

fn number(value: &TqlValue) -> Option<f64> {
    match value {
        TqlValue::Int(v) => Some(*v as f64),
        TqlValue::Float(v) => Some(*v),
        _ => None,
    }
}

fn compare(kinds: &[Kind], actual: &[Vec<TqlValue>], expected: &[Vec<String>]) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err(format!("row count {} differs from {}", actual.len(), expected.len()));
    }
    for (row_index, (got, want)) in actual.iter().zip(expected).enumerate() {
        for (column, (kind, text)) in kinds.iter().zip(want).enumerate() {
            let ok = match kind {
                Kind::Int => text.parse::<i64>().ok() == match &got[column] { TqlValue::Int(v) => Some(*v), _ => None },
                Kind::Text => match &got[column] { TqlValue::Text(v) => v == text, _ => false },
                Kind::Float => {
                    let wanted = text.parse::<f64>().map_err(|error| error.to_string())?;
                    let value = number(&got[column]).ok_or("expected a number")?;
                    (value - wanted).abs() <= 1e-9 * wanted.abs().max(1.0)
                }
            };
            if !ok {
                return Err(format!("row {row_index} column {column} differs"));
            }
        }
    }
    Ok(())
}

fn one_case(
    table: &Table,
    kinds: &[Kind],
    select: &str,
    tail: &str,
) -> Result<(), String> {
    let rows = load(table)?;
    let expected = sqlite_rows(&sql_script(table, &rows, select))?;
    let output = execute_bulk(&tql_program(table, &rows, tail)).map_err(|error| error.to_string())?;
    compare(kinds, &output.rows, &expected)
}

/// Run all nine SQLite equivalence cases through real processes.
pub fn run() -> Result<Value, String> {
    let mut passed = 0usize;
    let cases: [(&Table, &[Kind], &str, &str); 8] = [
        (&CUSTOMER, &[Kind::Text, Kind::Int, Kind::Float],
            "SELECT c_segment, COUNT(c_id), SUM(c_balance) FROM customer GROUP BY c_segment ORDER BY c_segment;",
            &format!("GROUP BY r.c_segment {SOLVE} EMIT SECTION {{ r.c_segment, COUNT(r.c_id), SUM(r.c_balance) }} ORDER BY r.c_segment;")),
        (&CUSTOMER, &[Kind::Text, Kind::Int],
            "SELECT c_segment, COUNT(c_id) FROM customer GROUP BY c_segment HAVING COUNT(c_id) >= 30 ORDER BY c_segment;",
            &format!("GROUP BY r.c_segment {SOLVE} EMIT SECTION {{ r.c_segment, COUNT(r.c_id) }} HAVING COUNT(r.c_id) >= 30 ORDER BY r.c_segment;")),
        (&LINEITEM, &[Kind::Int, Kind::Float],
            "SELECT l_id, l_price FROM lineitem ORDER BY l_price DESC, l_id ASC LIMIT 20;",
            &format!("{SOLVE} EMIT SECTION {{ r.l_id, r.l_price }} ORDER BY r.l_price DESC, r.l_id LIMIT 20;")),
        (&LINEITEM, &[Kind::Int, Kind::Float],
            "SELECT l_id, l_quantity * l_price FROM lineitem WHERE l_order = 1 ORDER BY l_id;",
            &format!("WHERE r.l_order == 1 {SOLVE} EMIT SECTION {{ r.l_id, r.l_quantity * r.l_price }} ORDER BY r.l_id;")),
        (&CUSTOMER, &[Kind::Int, Kind::Text],
            "SELECT c_id, c_name FROM customer WHERE c_name LIKE 'C1%' ORDER BY c_id;",
            &format!("WHERE r.c_name LIKE \"C1%\" {SOLVE} EMIT SECTION {{ r.c_id, r.c_name }} ORDER BY r.c_id;")),
        (&ORDERS, &[Kind::Text, Kind::Int],
            "SELECT o_status, COUNT(DISTINCT o_customer) FROM orders GROUP BY o_status ORDER BY o_status;",
            &format!("GROUP BY r.o_status {SOLVE} EMIT SECTION {{ r.o_status, COUNT(DISTINCT r.o_customer) }} ORDER BY r.o_status;")),
        (&CUSTOMER, &[Kind::Text, Kind::Float],
            "SELECT c_segment, SUM(c_balance) / COUNT(c_id) FROM customer GROUP BY c_segment ORDER BY c_segment;",
            &format!("GROUP BY r.c_segment {SOLVE} EMIT SECTION {{ r.c_segment, SUM(r.c_balance) / COUNT(r.c_id) }} ORDER BY r.c_segment;")),
        (&CUSTOMER, &[Kind::Int, Kind::Float, Kind::Float, Kind::Float, Kind::Float],
            "SELECT COUNT(c_id), SUM(c_balance), MIN(c_balance), MAX(c_balance), AVG(c_balance) FROM customer;",
            &format!("{SOLVE} EMIT SECTION {{ COUNT(r.c_id), SUM(r.c_balance), MIN(r.c_balance), MAX(r.c_balance), AVG(r.c_balance) }};")),
    ];
    for (table, kinds, select, tail) in cases {
        one_case(table, kinds, select, tail)?;
        passed += 1;
    }
    // Ninth case: distribution aggregates computed from raw SQLite rows.
    let rows = load(&CUSTOMER)?;
    let raw = sqlite_rows(&sql_script(
        &CUSTOMER,
        &rows,
        "SELECT c_segment, c_balance FROM customer ORDER BY c_segment, c_balance;",
    ))?;
    let mut groups: std::collections::BTreeMap<String, Vec<f64>> = std::collections::BTreeMap::new();
    for row in &raw {
        groups.entry(row[0].clone()).or_default().push(row[1].parse::<f64>().map_err(|error| error.to_string())?);
    }
    let expected: Vec<Vec<String>> = groups
        .iter()
        .map(|(key, values)| {
            let mut sorted = values.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite values"));
            let median = quantile(&sorted, 0.5);
            let q25 = quantile(&sorted, 0.25);
            let mean = sorted.iter().sum::<f64>() / sorted.len() as f64;
            let variance = sorted.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (sorted.len() - 1) as f64;
            vec![key.clone(), median.to_string(), variance.sqrt().to_string(), q25.to_string()]
        })
        .collect();
    let output = execute_bulk(&tql_program(
        &CUSTOMER,
        &rows,
        &format!("GROUP BY r.c_segment {SOLVE} EMIT SECTION {{ r.c_segment, MEDIAN(r.c_balance), STDDEV(r.c_balance), QUANTILE(r.c_balance, 0.25) }} ORDER BY r.c_segment;"),
    )).map_err(|error| error.to_string())?;
    compare(
        &[Kind::Text, Kind::Float, Kind::Float, Kind::Float],
        &output.rows,
        &expected,
    )?;
    passed += 1;

    Ok(json!({ "cases": passed, "engine": "sqlite-in-process", "status": "PASS" }))
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let position = q * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower as f64)
}
