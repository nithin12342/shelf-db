// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// Shared helpers for the Phase 3 operation matrix tests. Every helper reads
// the frozen CSV fixtures or the frozen expected JSON. The production executor
// builds the independent oracle inside each test from the same CSV rows.
#![allow(dead_code)]

use serde_json::Value as Json;
use sheaf_app::model::{QueryOutput, Value};
use sheaf_app::topological;
use std::path::{Path, PathBuf};

pub fn verification_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../results/verification_2026-12-21_08-48-39")
}

pub fn data_dir() -> PathBuf {
    verification_dir().join("data")
}

pub fn clean_a_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean")
}

pub fn expected() -> Json {
    let path = verification_dir().join("expected/cases.json");
    let text = std::fs::read_to_string(&path).expect("read frozen expected cases");
    serde_json::from_str(&text).expect("expected cases JSON")
}

pub fn schema(name: &str) -> String {
    std::fs::read_to_string(verification_dir().join("schemas").join(name))
        .expect("read production schema")
}

pub fn read_rows(path: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect()
}

pub fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn int(value: &Value) -> i64 {
    match value {
        Value::Int(v) => *v,
        other => panic!("expected integer, got {other:?}"),
    }
}

pub fn float(value: &Value) -> f64 {
    match value {
        Value::Float(v) => *v,
        Value::Int(v) => *v as f64,
        other => panic!("expected number, got {other:?}"),
    }
}

pub fn text(value: &Value) -> String {
    match value {
        Value::Text(v) => v.clone(),
        other => panic!("expected text, got {other:?}"),
    }
}

pub fn boolean(value: &Value) -> bool {
    match value {
        Value::Bool(v) => *v,
        other => panic!("expected boolean, got {other:?}"),
    }
}

pub fn is_null(value: &Value) -> bool {
    matches!(value, Value::Null)
}

pub fn trade_program() -> String {
    let mut source = schema("trade_schema.tql");
    for row in read_rows(&clean_a_dir().join("customer.csv")) {
        let id: u64 = row[0].parse().expect("customer id");
        source.push_str(&format!(
            "INSERT CELL CustomerRow({}) DISCRETE {{ c_id: {id}, c_name: {}, c_segment: {}, c_balance: {} }} CONTINUOUS [{}];\n",
            1_000_000 + id,
            quote(&row[1]),
            quote(&row[2]),
            row[3],
            row[3]
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Customer({}) OVER BOUNDARY [CustomerRow({})] DISCRETE {{ }} CONTINUOUS [{}];\n",
            1_500_000 + id,
            1_000_000 + id,
            row[3]
        ));
    }
    for row in read_rows(&clean_a_dir().join("orders.csv")) {
        let id: u64 = row[0].parse().expect("order id");
        source.push_str(&format!(
            "INSERT CELL OrderRow({}) DISCRETE {{ o_id: {id}, o_customer: {}, o_status: {}, o_total: {} }} CONTINUOUS [{}];\n",
            2_000_000 + id,
            row[1],
            quote(&row[2]),
            row[3],
            row[3]
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Order({}) OVER BOUNDARY [OrderRow({})] DISCRETE {{ }} CONTINUOUS [{}];\n",
            2_500_000 + id,
            2_000_000 + id,
            row[3]
        ));
    }
    for row in read_rows(&clean_a_dir().join("lineitem.csv")) {
        let id: u64 = row[0].parse().expect("lineitem id");
        source.push_str(&format!(
            "INSERT CELL LineItemRow({}) DISCRETE {{ l_id: {id}, l_order: {}, l_part: {}, l_quantity: {}, l_price: {}, l_return: {} }} CONTINUOUS [{}];\n",
            3_000_000 + id,
            row[1],
            row[2],
            row[3],
            row[4],
            quote(&row[5]),
            row[4]
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL LineItem({}) OVER BOUNDARY [LineItemRow({})] DISCRETE {{ }} CONTINUOUS [{}];\n",
            3_500_000 + id,
            3_000_000 + id,
            row[4]
        ));
    }
    source
}

pub fn payment_program() -> String {
    let mut source = schema("payment_schema.tql");
    let data = data_dir();
    for row in read_rows(&data.join("payment_accounts.csv")) {
        let id: u64 = row[0].parse().expect("account id");
        source.push_str(&format!(
            "INSERT CELL Account({}) DISCRETE {{ account_id: {id}, owner: {}, country_code: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            10_000_000 + id,
            quote(&row[1]),
            quote(&row[2])
        ));
    }
    for row in read_rows(&data.join("payment_merchants.csv")) {
        let id: u64 = row[0].parse().expect("merchant id");
        source.push_str(&format!(
            "INSERT CELL Merchant({}) DISCRETE {{ merchant_id: {id}, category: {}, risk_tier: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            20_000_000 + id,
            quote(&row[1]),
            row[2]
        ));
    }
    for row in read_rows(&data.join("payment_countries.csv")) {
        let id: u64 = row[0].parse().expect("country id");
        source.push_str(&format!(
            "INSERT CELL Country({}) DISCRETE {{ country_id: {id}, code: {}, region: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            30_000_000 + id,
            quote(&row[1]),
            quote(&row[2])
        ));
    }
    for row in read_rows(&data.join("payment_rows.csv")) {
        let id: u64 = row[0].parse().expect("payment id");
        let account: u64 = row[1].parse().expect("account id");
        let merchant: u64 = row[2].parse().expect("country id");
        let country: u64 = row[3].parse().expect("country id");
        let memo = if row[7].is_empty() {
            String::new()
        } else {
            format!(", memo: {}", quote(&row[7]))
        };
        source.push_str(&format!(
            "INSERT HYPERCELL Payment({}) OVER BOUNDARY [Account({}), Merchant({}), Country({})] DISCRETE {{ tx_id: {id}, amount: {}, risk: {}, currency: {}{memo} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            40_000_000 + id,
            10_000_000 + account,
            20_000_000 + merchant,
            30_000_000 + country,
            row[4],
            row[5],
            quote(&row[6])
        ));
    }
    source
}

pub const EDGE_DDL: &str = "DEFINE CELL TYPE EdgeRow (dim: 0, discrete: { e_id: u64, e_name: string, e_segment: string, e_balance: f64 }, continuous: Float32[1]);\n\
DEFINE HYPERCELL TYPE Edge (dim: 1, discrete: { }, continuous: Float32[1]);\n\
DEFINE MORPHISM EdgeRowToEdge: EdgeRow -> Edge USING PROJECTION { } AND MATRIX [[1.0]];\n";

/// Dataset E program. An empty segment field becomes an omitted discrete field
/// so the stored value reads as NULL, as the frozen fixture states.
pub fn dataset_e_program() -> String {
    let mut source = String::from(EDGE_DDL);
    let mut rows = Vec::new();
    for row in read_rows(&data_dir().join("edge_trade.csv")) {
        let id: u64 = row[0].parse().expect("edge id");
        let segment = if row[2].is_empty() {
            String::new()
        } else {
            format!(", e_segment: {}", quote(&row[2]))
        };
        source.push_str(&format!(
            "INSERT CELL EdgeRow({}) DISCRETE {{ e_id: {id}, e_name: {}, e_balance: {}{segment} }} CONTINUOUS [{}];\n",
            1_000_000 + id,
            quote(&row[1]),
            row[3],
            row[3]
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Edge({}) OVER BOUNDARY [EdgeRow({})] DISCRETE {{ }} CONTINUOUS [{}];\n",
            1_500_000 + id,
            1_000_000 + id,
            row[3]
        ));
        rows.push(row);
    }
    assert_eq!(rows.len(), 12);
    source
}

pub const BULK_DDL: &str = "DEFINE CELL TYPE BulkRow (dim: 0, discrete: { b_id: u64, b_order: u64, b_part: u64, b_quantity: f64, b_price: f64, b_return: string }, continuous: Float32[1]);\n\
DEFINE HYPERCELL TYPE Bulk (dim: 1, discrete: { }, continuous: Float32[1]);\n\
DEFINE MORPHISM BulkRowToBulk: BulkRow -> Bulk USING PROJECTION { } AND MATRIX [[1.0]];\n";

/// Dataset D program for the first `count` rows. Each row adds one cell and
/// one hypercell, so `count` rows hold `2 * count` cells.
pub fn bulk_program(count: usize) -> String {
    let rows = read_rows(&data_dir().join("bulk_lineitem.csv"));
    let mut source = String::from(BULK_DDL);
    for row in rows.iter().take(count) {
        let id: u64 = row[0].parse().expect("bulk id");
        source.push_str(&format!(
            "INSERT CELL BulkRow({}) DISCRETE {{ b_id: {id}, b_order: {}, b_part: {}, b_quantity: {}, b_price: {}, b_return: {} }} CONTINUOUS [{}];\n",
            1_000_000 + id,
            row[1],
            row[2],
            row[3],
            row[4],
            quote(&row[5]),
            row[4]
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Bulk({}) OVER BOUNDARY [BulkRow({})] DISCRETE {{ }} CONTINUOUS [{}];\n",
            1_500_000 + id,
            1_000_000 + id,
            row[4]
        ));
    }
    source
}

pub fn run_trade(query: &str) -> Result<QueryOutput, String> {
    topological::execute_bulk(&(trade_program() + query))
}

pub fn run_payment(query: &str) -> Result<QueryOutput, String> {
    topological::execute_bulk(&(payment_program() + query))
}

pub fn run_edge(query: &str) -> Result<QueryOutput, String> {
    topological::execute_bulk(&(dataset_e_program() + query))
}

pub const TRADE_SOLVE: &str =
    "SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005)";

pub const PAYMENT_SOLVE: &str =
    "SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005)";

pub fn trade_query(where_clause: &str, emit: &str) -> Result<QueryOutput, String> {
    let filter = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" WHERE {where_clause}")
    };
    run_trade(&format!(
        "MATCH HYPERCELL h: Order OVER (r: OrderRow){filter} {TRADE_SOLVE} EMIT SECTION {{ {emit} }};"
    ))
}

pub fn payment_query(where_clause: &str, emit: &str) -> Result<QueryOutput, String> {
    let filter = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" WHERE {where_clause}")
    };
    run_payment(&format!(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country){filter} {PAYMENT_SOLVE} EMIT SECTION {{ {emit} }};"
    ))
}

pub fn lineitem_query(where_clause: &str, emit: &str) -> Result<QueryOutput, String> {
    let filter = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" WHERE {where_clause}")
    };
    run_trade(&format!(
        "MATCH HYPERCELL h: LineItem OVER (r: LineItemRow){filter} {TRADE_SOLVE} EMIT SECTION {{ {emit} }};"
    ))
}

pub fn customer_query(where_clause: &str, emit: &str) -> Result<QueryOutput, String> {
    customer_sql(where_clause, emit, "")
}

pub fn payment_sql(
    where_clause: &str,
    emit: &str,
    tail: &str,
) -> Result<QueryOutput, String> {
    let filter = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" WHERE {where_clause}")
    };
    run_payment(&format!(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country){filter} {PAYMENT_SOLVE} EMIT SECTION {{ {emit} }}{tail};"
    ))
}

pub fn customer_sql(where_clause: &str, emit: &str, tail: &str) -> Result<QueryOutput, String> {
    let filter = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" WHERE {where_clause}")
    };
    run_trade(&format!(
        "MATCH HYPERCELL h: Customer OVER (r: CustomerRow){filter} {TRADE_SOLVE} EMIT SECTION {{ {emit} }}{tail};"
    ))
}

pub fn lineitem_sql(
    where_clause: &str,
    emit: &str,
    tail: &str,
) -> Result<QueryOutput, String> {
    let filter = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" WHERE {where_clause}")
    };
    run_trade(&format!(
        "MATCH HYPERCELL h: LineItem OVER (r: LineItemRow){filter} {TRADE_SOLVE} EMIT SECTION {{ {emit} }}{tail};"
    ))
}

pub fn edge_sql(where_clause: &str, emit: &str, tail: &str) -> Result<QueryOutput, String> {
    let filter = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" WHERE {where_clause}")
    };
    run_edge(&format!(
        "MATCH HYPERCELL e: Edge OVER (r: EdgeRow){filter} SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ {emit} }}{tail};"
    ))
}

/// Linear-interpolation quantile with the same definition as the aggregate.
pub fn quantile(mut values: Vec<f64>, q: f64) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).expect("finite values"));
    let position = q * (values.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    values[lower] + (values[upper] - values[lower]) * (position - lower as f64)
}

pub fn sample_stddev(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let variance = values
        .iter()
        .map(|v| (v - mean) * (v - mean))
        .sum::<f64>()
        / (n - 1.0);
    variance.sqrt()
}

/// Output column labels joined for comparison.
pub fn columns(output: &QueryOutput) -> Vec<String> {
    output.columns.clone()
}
