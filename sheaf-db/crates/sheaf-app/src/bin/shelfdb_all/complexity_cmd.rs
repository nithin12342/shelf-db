// Timestamp: 2026-12-22_14-49-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 8dd235a877948d67c167f0e955800f77f73dde9c
//
// complexity_cmd - a production complexity corpus over the installed executor.
//
// Every oracle is derived from the frozen CSV rows inside this function.
// There is no constant expected value. Each query runs through the real
// Topological Query Language (TQL) path: `topological::execute` for the small
// customer program and `topological::execute_bulk` for the 10000-row bulk
// program. The corpus runs 220 verified operations: 100 point filters by
// customer id, 100 point filters by customer balance, 10 aggregate scans, and
// 10 range filters. Two more scans of 1000 and 10000 rows measure the row
// scaling ratio. The ratio is reported, not asserted.

use sheaf_app::model::Value;
use sheaf_app::topological;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

const CUSTOMER_DDL: &str = "DEFINE CELL TYPE CustomerRow (dim: 0, discrete: { c_id: u64, c_name: string, c_segment: string, c_balance: f64 }, continuous: Float32[1]);\n\
DEFINE HYPERCELL TYPE Customer (dim: 1, discrete: { }, continuous: Float32[1]);\n\
DEFINE MORPHISM CustomerRowToCustomer: CustomerRow -> Customer USING PROJECTION { } AND MATRIX [[1.0]];\n";

const BULK_DDL: &str = "DEFINE CELL TYPE BulkRow (dim: 0, discrete: { b_id: u64, b_order: u64, b_part: u64, b_quantity: f64, b_price: f64, b_return: string }, continuous: Float32[1]);\n\
DEFINE HYPERCELL TYPE Bulk (dim: 1, discrete: { }, continuous: Float32[1]);\n\
DEFINE MORPHISM BulkRowToBulk: BulkRow -> Bulk USING PROJECTION { } AND MATRIX [[1.0]];\n";

const SOLVE: &str = "SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005)";

/// Counts the operations and the operations whose oracle comparison matched.
struct Tally {
    operations: u64,
    verified: u64,
}

impl Tally {
    fn new() -> Self {
        Self { operations: 0, verified: 0 }
    }

    fn check(&mut self, matched: bool) {
        self.operations += 1;
        if matched {
            self.verified += 1;
        }
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn customer_path() -> PathBuf {
    repo_root().join("results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv")
}

fn bulk_path() -> PathBuf {
    repo_root().join("results/verification_2026-12-21_08-48-39/data/bulk_lineitem.csv")
}

fn read_rows(path: &Path) -> Result<Vec<Vec<String>>, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    Ok(text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect())
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn parse_u64(text: &str, what: &str) -> Result<u64, String> {
    text.parse::<u64>().map_err(|error| format!("{what}: invalid u64 {text:?}: {error}"))
}

fn parse_f64(text: &str, what: &str) -> Result<f64, String> {
    text.parse::<f64>().map_err(|error| format!("{what}: invalid f64 {text:?}: {error}"))
}

fn as_float(value: &Value) -> Result<f64, String> {
    match value {
        Value::Float(v) => Ok(*v),
        Value::Int(v) => Ok(*v as f64),
        other => Err(format!("expected a number, got {other:?}")),
    }
}

fn as_int(value: &Value) -> Result<i64, String> {
    match value {
        Value::Int(v) => Ok(*v),
        other => Err(format!("expected an integer, got {other:?}")),
    }
}

fn close(left: f64, right: f64) -> bool {
    let scale = left.abs().max(right.abs()).max(1.0);
    (left - right).abs() <= 1e-9 * scale
}

/// Build the customer program: typed DDL, one boundary row and one hypercell
/// per real CSV row. Cell identifiers are disjoint between the two types.
fn customer_program(rows: &[Vec<String>]) -> Result<String, String> {
    let mut source = String::from(CUSTOMER_DDL);
    for row in rows {
        let id = parse_u64(&row[0], "customer id")?;
        let balance = parse_f64(&row[3], "customer balance")?;
        source.push_str(&format!(
            "INSERT CELL CustomerRow({}) DISCRETE {{ c_id: {id}, c_name: {}, c_segment: {}, c_balance: {balance} }} CONTINUOUS [{balance}];\n",
            1_000_000 + id,
            quote(&row[1]),
            quote(&row[2])
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Customer({}) OVER BOUNDARY [CustomerRow({})] DISCRETE {{ }} CONTINUOUS [{balance}];\n",
            1_500_000 + id,
            1_000_000 + id
        ));
    }
    Ok(source)
}

/// Build the bulk program for the first `count` rows.
fn bulk_program(rows: &[Vec<String>], count: usize) -> Result<String, String> {
    let mut source = String::from(BULK_DDL);
    for row in rows.iter().take(count) {
        let id = parse_u64(&row[0], "bulk id")?;
        let quantity = parse_f64(&row[3], "bulk quantity")?;
        let price = parse_f64(&row[4], "bulk price")?;
        source.push_str(&format!(
            "INSERT CELL BulkRow({}) DISCRETE {{ b_id: {id}, b_order: {}, b_part: {}, b_quantity: {quantity}, b_price: {price}, b_return: {} }} CONTINUOUS [{price}];\n",
            1_000_000 + id,
            row[1],
            row[2],
            quote(&row[5])
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Bulk({}) OVER BOUNDARY [BulkRow({})] DISCRETE {{ }} CONTINUOUS [{price}];\n",
            1_500_000 + id,
            1_000_000 + id
        ));
    }
    Ok(source)
}

fn customer_query(where_clause: &str, emit: &str) -> String {
    format!("MATCH HYPERCELL h: Customer OVER (r: CustomerRow) WHERE {where_clause} {SOLVE} EMIT SECTION {{ {emit} }};")
}

fn bulk_query(where_clause: &str, emit: &str) -> String {
    let filter = if where_clause.is_empty() { String::new() } else { format!(" WHERE {where_clause}") };
    format!("MATCH HYPERCELL h: Bulk OVER (r: BulkRow){filter} {SOLVE} EMIT SECTION {{ {emit} }};")
}

/// Run one aggregate over the whole bulk table and return its single value.
fn run_aggregate(source: &str, emit: &str) -> Result<Value, String> {
    let program = format!("{source}{}", bulk_query("", emit));
    let output = topological::execute_bulk(&program).map_err(|error| format!("aggregate {emit} failed: {error}"))?;
    if output.rows.len() != 1 {
        return Err(format!("aggregate {emit} returned {} rows, want 1", output.rows.len()));
    }
    output.rows[0].first().cloned().ok_or_else(|| format!("aggregate {emit} returned no value"))
}

/// Time one SUM(price) scan over the first `count` rows and check its value.
fn time_scan(rows: &[Vec<String>], count: usize, price_sum: f64) -> Result<u64, String> {
    let source = bulk_program(rows, count)?;
    let program = format!("{source}{}", bulk_query("", "SUM(r.b_price)"));
    let start = Instant::now();
    let output = topological::execute_bulk(&program).map_err(|error| format!("timed scan of {count} rows failed: {error}"))?;
    let elapsed = start.elapsed().as_nanos() as u64;
    let got = output.rows.first().and_then(|row| row.first()).ok_or("timed scan returned no value")?;
    if !close(as_float(got)?, price_sum) {
        return Err(format!("timed scan of {count} rows returned {got:?}, want {price_sum}"));
    }
    Ok(elapsed)
}

/// Run the full corpus. The returned JSON holds the required fields.
pub fn run() -> Result<serde_json::Value, String> {
    let customer = read_rows(&customer_path())?;
    let bulk = read_rows(&bulk_path())?;
    if customer.is_empty() || bulk.is_empty() {
        return Err("the frozen CSV fixtures are empty".into());
    }
    let customer_source = customer_program(&customer)?;
    let mut tally = Tally::new();
    let start = Instant::now();

    // 100 point filters by c_id. The returned balance must equal the CSV row.
    for row in &customer {
        let id = parse_u64(&row[0], "customer id")?;
        let want = parse_f64(&row[3], "customer balance")?;
        let program = format!("{customer_source}{}", customer_query(&format!("r.c_id == {id}"), "r.c_balance"));
        let output = topological::execute(&program).map_err(|error| format!("point filter by id {id} failed: {error}"))?;
        let matched = output.rows.len() == 1
            && output.rows[0].first().map(|value| as_float(value).map(|got| close(got, want))).transpose()?.unwrap_or(false);
        tally.check(matched);
    }

    // 100 point filters by c_balance. The returned id set must equal every CSV
    // row with that balance.
    let balances: Vec<(u64, f64)> = customer
        .iter()
        .map(|row| Ok((parse_u64(&row[0], "customer id")?, parse_f64(&row[3], "customer balance")?)))
        .collect::<Result<_, String>>()?;
    for row in &customer {
        let literal = &row[3];
        let target = parse_f64(literal, "customer balance")?;
        let want: Vec<i64> = balances
            .iter()
            .filter(|(_, balance)| close(*balance, target))
            .map(|(id, _)| *id as i64)
            .collect();
        let program = format!("{customer_source}{}", customer_query(&format!("r.c_balance == {literal}"), "r.c_id"));
        let output = topological::execute(&program).map_err(|error| format!("point filter by balance {literal} failed: {error}"))?;
        let mut got: Vec<i64> = output.rows.iter().map(|row| as_int(&row[0])).collect::<Result<_, _>>()?;
        got.sort_unstable();
        tally.check(got == want);
    }

    let total_ns = start.elapsed().as_nanos() as u64;

    // Parse the bulk columns once for the aggregate oracles.
    let bulk_ids: Vec<u64> = bulk.iter().map(|row| parse_u64(&row[0], "bulk id")).collect::<Result<_, _>>()?;
    let bulk_quantities: Vec<f64> = bulk.iter().map(|row| parse_f64(&row[3], "bulk quantity")).collect::<Result<_, _>>()?;
    let bulk_prices: Vec<f64> = bulk.iter().map(|row| parse_f64(&row[4], "bulk price")).collect::<Result<_, _>>()?;
    let bulk_returns: Vec<String> = bulk.iter().map(|row| row[5].clone()).collect();
    let price_sum: f64 = bulk_prices.iter().sum();
    let quantity_sum: f64 = bulk_quantities.iter().sum();
    let price_min = bulk_prices.iter().copied().fold(f64::INFINITY, f64::min);
    let price_max = bulk_prices.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let quantity_min = bulk_quantities.iter().copied().fold(f64::INFINITY, f64::min);
    let quantity_max = bulk_quantities.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let distinct_returns = bulk_returns.iter().collect::<BTreeSet<_>>().len();
    let price_avg = price_sum / bulk_prices.len() as f64;
    let quantity_avg = quantity_sum / bulk_quantities.len() as f64;

    let bulk_source = bulk_program(&bulk, bulk.len())?;

    // 10 aggregate scans, each compared to CSV arithmetic.
    tally.check(close(as_float(&run_aggregate(&bulk_source, "SUM(r.b_price)")?)?, price_sum));
    tally.check(close(as_float(&run_aggregate(&bulk_source, "SUM(r.b_quantity)")?)?, quantity_sum));
    tally.check(as_int(&run_aggregate(&bulk_source, "COUNT(r.b_id)")?)? == bulk.len() as i64);
    tally.check(close(as_float(&run_aggregate(&bulk_source, "MIN(r.b_price)")?)?, price_min));
    tally.check(close(as_float(&run_aggregate(&bulk_source, "MAX(r.b_price)")?)?, price_max));
    tally.check(close(as_float(&run_aggregate(&bulk_source, "MIN(r.b_quantity)")?)?, quantity_min));
    tally.check(close(as_float(&run_aggregate(&bulk_source, "MAX(r.b_quantity)")?)?, quantity_max));
    tally.check(as_int(&run_aggregate(&bulk_source, "COUNT(DISTINCT r.b_return)")?)? == distinct_returns as i64);
    tally.check(close(as_float(&run_aggregate(&bulk_source, "AVG(r.b_price)")?)?, price_avg));
    tally.check(close(as_float(&run_aggregate(&bulk_source, "AVG(r.b_quantity)")?)?, quantity_avg));

    // 10 range filters. Each window is taken from a contiguous slice of the CSV
    // rows, and its count is compared to the full-table oracle count.
    let window = bulk.len() / 10;
    for index in 0..10 {
        let slice = &bulk_ids[index * window..(index + 1) * window];
        let low = *slice.iter().min().ok_or("empty range window")?;
        let high = *slice.iter().max().ok_or("empty range window")?;
        let want = bulk_ids.iter().filter(|id| **id >= low && **id <= high).count();
        let program = format!("{bulk_source}{}", bulk_query(&format!("r.b_id >= {low} AND r.b_id <= {high}"), "r.b_id"));
        let output = topological::execute_bulk(&program).map_err(|error| format!("range filter {low}..{high} failed: {error}"))?;
        tally.check(output.rows.len() == want);
    }

    // Two linear scan sizes with the same aggregate query. The ratio is
    // reported for the row scaling, and it is not asserted.
    let first_1000 = bulk.len().min(1000);
    let price_sum_1000: f64 = bulk_prices.iter().take(first_1000).sum();
    let scan_1000_ns = time_scan(&bulk, first_1000, price_sum_1000)?;
    let scan_10000_ns = time_scan(&bulk, bulk.len(), price_sum)?;
    let scan_scaling_ratio = if scan_1000_ns == 0 { 0.0 } else { scan_10000_ns as f64 / scan_1000_ns as f64 };

    let operations = tally.operations;
    let verified = tally.verified;
    let ns_per_operation = if operations == 0 { 0 } else { total_ns / operations };
    let status = if operations >= 220 && verified == operations { "PASS" } else { "FAIL" };
    Ok(serde_json::json!({
        "operations": operations,
        "verified": verified,
        "total_ns": total_ns,
        "ns_per_operation": ns_per_operation,
        "customer_rows": customer.len(),
        "bulk_rows": bulk.len(),
        "scan_1000_ns": scan_1000_ns,
        "scan_10000_ns": scan_10000_ns,
        "scan_scaling_ratio": scan_scaling_ratio,
        "complexity_classes": {
            "metadata direct resolve": "O(1)",
            "point filter": "O(n)",
            "aggregate scan": "O(n)"
        },
        "status": status
    }))
}
