// Timestamp: 2026-12-21_09-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_import_paths_p1_p2.rs - Phase 2 import gates P1 and P2 on real data.
//
// P1 runs the trade and payment DDL with INSERT statements through
// Application::execute and topological::execute_bulk. P2 writes Dataset B
// cells into a real BCSF segment and opens it again. Expected values come from
// results/verification_2026-12-21_08-48-39/expected/cases.json.

use serde_json::Value as Json;
use sheaf_app::model::Value;
use sheaf_app::service::{Application, Request, Response};
use sheaf_app::topological;
use sheaf_runtime::ingress::RequestHandler;
use sheaf_storage::bcsf::builder::BcsfBuilder;
use sheaf_storage::bcsf::segment::{open_segment, write_segment};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn verification_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../results/verification_2026-12-21_08-48-39")
}

fn data_dir() -> PathBuf {
    verification_dir().join("data")
}

fn clean_a_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean")
}

fn expected() -> Json {
    let path = verification_dir().join("expected/cases.json");
    let text = std::fs::read_to_string(&path).expect("read frozen expected cases");
    serde_json::from_str(&text).expect("expected cases JSON")
}

fn schema(name: &str) -> String {
    std::fs::read_to_string(verification_dir().join("schemas").join(name))
        .expect("read production schema")
}

fn read_rows(path: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect()
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn int(value: &Value) -> i64 {
    match value {
        Value::Int(v) => *v,
        other => panic!("expected integer, got {other:?}"),
    }
}

fn float(value: &Value) -> f64 {
    match value {
        Value::Float(v) => *v,
        Value::Int(v) => *v as f64,
        other => panic!("expected number, got {other:?}"),
    }
}

fn text(value: &Value) -> String {
    match value {
        Value::Text(v) => v.clone(),
        other => panic!("expected text, got {other:?}"),
    }
}

fn trade_program() -> String {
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

fn payment_program() -> String {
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
        let account: u64 = row[1].parse().expect("payment account");
        let merchant: u64 = row[2].parse().expect("payment merchant");
        let country: u64 = row[3].parse().expect("payment country");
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

#[test]
fn p1_trade_bulk_import_matches_every_csv_field_and_count() {
    let frozen = expected();
    let want = &frozen["expected"]["dataset_a"];
    let mut program = trade_program();
    let queries = [
        (
            "customer_count",
            "Customer",
            "CustomerRow",
            "r.c_id, r.c_name, r.c_segment, r.c_balance",
            clean_a_dir().join("customer.csv"),
        ),
        (
            "orders_count",
            "Order",
            "OrderRow",
            "r.o_id, r.o_customer, r.o_status, r.o_total",
            clean_a_dir().join("orders.csv"),
        ),
        (
            "lineitem_count",
            "LineItem",
            "LineItemRow",
            "r.l_id, r.l_order, r.l_part, r.l_quantity, r.l_price, r.l_return",
            clean_a_dir().join("lineitem.csv"),
        ),
    ];
    let mut total_rows = 0usize;
    for (count_key, hyper, row_type, emit, csv_path) in queries {
        let rows = read_rows(&csv_path);
        let query = format!(
            "MATCH HYPERCELL h: {hyper} OVER (r: {row_type}) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ {emit} }};\n"
        );
        let output = topological::execute_bulk(&(program.clone() + &query))
            .unwrap_or_else(|error| panic!("{hyper} import query failed: {error}"));
        assert_eq!(output.rows.len(), rows.len());
        assert_eq!(output.stats.candidate_rows, rows.len());
        assert_eq!(output.rows.len() as i64, want[count_key].as_i64().unwrap());
        total_rows += rows.len();
        for (got, source) in output.rows.iter().zip(&rows) {
            for (index, source_field) in source.iter().enumerate() {
                match &got[index] {
                    Value::Text(value) => assert_eq!(value, source_field),
                    Value::Int(value) => {
                        assert_eq!(*value as f64, source_field.parse::<f64>().unwrap())
                    }
                    Value::Float(value) => {
                        assert!((*value - source_field.parse::<f64>().unwrap()).abs() < 1e-6)
                    }
                    other => panic!("unexpected value {other:?}"),
                }
            }
        }
    }
    assert_eq!(total_rows, want["total_cells"].as_u64().unwrap() as usize);
    program.push_str(
        "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { SUM(r.c_balance) };\n",
    );
    let sum = topological::execute_bulk(&program).expect("customer balance sum");
    assert!((float(&sum.rows[0][0]) - want["customer_balance_sum"].as_f64().unwrap()).abs() < 1e-6);
}

#[test]
fn p1_payment_bulk_import_and_three_face_query_match_expected() {
    let frozen = expected();
    let want = &frozen["expected"]["dataset_b"];
    let mut program = payment_program();
    program.push_str(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { COUNT(p.tx_id), SUM(p.amount) };\n",
    );
    let output = topological::execute_bulk(&program)
        .expect("payment import query must run");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(output.stats.candidate_rows, 2000);
    assert_eq!(int(&output.rows[0][0]), 2000);
    assert_eq!(int(&output.rows[0][0]) as u64, want["payment_count"].as_u64().unwrap());
    assert!(
        (float(&output.rows[0][1]) - want["payment_amount_sum"].as_f64().unwrap()).abs() < 1e-3
    );
    let mut risk_program = payment_program();
    risk_program.push_str(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) WHERE p.risk == 1 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { COUNT(p.tx_id), SUM(p.amount) };\n",
    );
    let risk = topological::execute_bulk(&risk_program).expect("risk filter query must run");
    assert_eq!(risk.rows.len(), 1);
    assert_eq!(
        int(&risk.rows[0][0]),
        want["payment_risk_1_count"].as_i64().unwrap()
    );
    assert!(
        (float(&risk.rows[0][1]) - want["payment_risk_1_sum"].as_f64().unwrap()).abs() < 1e-3
    );
}

#[test]
fn p1_application_execute_runs_import_program_and_reports_candidates() {
    let data = data_dir();
    let countries = read_rows(&data.join("payment_countries.csv"));
    let accounts = read_rows(&data.join("payment_accounts.csv"));
    let merchants = read_rows(&data.join("payment_merchants.csv"));
    let payments = read_rows(&data.join("payment_rows.csv"));
    let mut source = schema("payment_schema.tql");
    for row in countries.iter() {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL Country({}) DISCRETE {{ country_id: {id}, code: {}, region: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            30_000_000 + id, quote(&row[1]), quote(&row[2])
        ));
    }
    for row in accounts.iter() {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL Account({}) DISCRETE {{ account_id: {id}, owner: {}, country_code: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            10_000_000 + id, quote(&row[1]), quote(&row[2])
        ));
    }
    for row in merchants.iter() {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL Merchant({}) DISCRETE {{ merchant_id: {id}, category: {}, risk_tier: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            20_000_000 + id, quote(&row[1]), row[2]
        ));
    }
    for row in payments.iter().take(2) {
        let id: u64 = row[0].parse().unwrap();
        let account: u64 = row[1].parse().unwrap();
        let merchant: u64 = row[2].parse().unwrap();
        let country: u64 = row[3].parse().unwrap();
        source.push_str(&format!(
            "INSERT HYPERCELL Payment({}) OVER BOUNDARY [Account({}), Merchant({}), Country({})] DISCRETE {{ tx_id: {id}, amount: {}, risk: {}, currency: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            40_000_000 + id, 10_000_000 + account, 20_000_000 + merchant, 30_000_000 + country,
            row[4], row[5], quote(&row[6])
        ));
    }
    source.push_str(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.tx_id, p.amount, a.account_id, m.merchant_id, c.country_id };\n",
    );
    let app = Application::new();
    let results = app
        .execute(&Request { language: "tql".into(), query: source.clone() })
        .expect("Application::execute must run the import program");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].rows.len(), 2);
    assert_eq!(results[0].stats.candidate_rows, 2);
    for (row, payment) in results[0].rows.iter().zip(payments.iter().take(2)) {
        assert_eq!(int(&row[0]), payment[0].parse::<i64>().unwrap());
        assert_eq!(int(&row[2]), payment[1].parse::<i64>().unwrap());
        assert_eq!(int(&row[3]), payment[2].parse::<i64>().unwrap());
        assert_eq!(int(&row[4]), payment[3].parse::<i64>().unwrap());
    }
    let frame = serde_json::to_vec(&serde_json::json!({"language": "tql", "query": source})).unwrap();
    let reply: Response = serde_json::from_slice(&app.handle(&frame)).expect("framed response");
    assert!(reply.ok, "{:?}", reply.error);
}

fn dataset_b_cells() -> Vec<(u8, Vec<u64>, [u8; 16], [f32; 4])> {
    let data = data_dir();
    let mut cells: Vec<(u8, Vec<u64>, [u8; 16], [f32; 4])> = Vec::new();
    let mut discrete = [0u8; 16];
    for row in read_rows(&data.join("payment_accounts.csv")) {
        let id: u64 = row[0].parse().unwrap();
        discrete[..8].copy_from_slice(&id.to_le_bytes());
        cells.push((0, Vec::new(), discrete, [1.0 + id as f32, 2.0, 3.0, 4.0]));
    }
    for row in read_rows(&data.join("payment_merchants.csv")) {
        let id: u64 = row[0].parse().unwrap();
        discrete[..8].copy_from_slice(&id.to_le_bytes());
        cells.push((0, Vec::new(), discrete, [2.0 + id as f32, 2.0, 3.0, 4.0]));
    }
    for row in read_rows(&data.join("payment_countries.csv")) {
        let id: u64 = row[0].parse().unwrap();
        discrete[..8].copy_from_slice(&id.to_le_bytes());
        cells.push((0, Vec::new(), discrete, [3.0 + id as f32, 2.0, 3.0, 4.0]));
    }
    for row in read_rows(&data.join("payment_rows.csv")) {
        let id: u64 = row[0].parse().unwrap();
        let account: u64 = row[1].parse().unwrap();
        let merchant: u64 = row[2].parse().unwrap();
        let country: u64 = row[3].parse().unwrap();
        discrete[..8].copy_from_slice(&id.to_le_bytes());
        cells.push((
            2,
            vec![account - 1, 200 + merchant - 1, 240 + country - 1],
            discrete,
            [4.0 + id as f32, 2.0, 3.0, 4.0],
        ));
    }
    cells
}

#[test]
fn p2_payment_segment_round_trips_cells_boundaries_and_stalks() {
    let cells = dataset_b_cells();
    assert_eq!(cells.len(), 2248);
    let mut builder = BcsfBuilder::new();
    for (dim, boundary, discrete, stalk) in &cells {
        builder.push_slice(*dim, boundary, discrete, stalk, &[]);
    }
    let reader = builder.finish();
    assert!(reader.resident_bytes() > 0);

    let path = std::env::temp_dir().join(format!(
        "sheaf_phase2_p2_payment_{}.bcsf",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    write_segment(&reader, &path, 11, 22).expect("write real Dataset B segment");
    assert!(std::fs::metadata(&path).expect("segment metadata").len() > 0);
    let opened = open_segment(&path).expect("open real Dataset B segment");
    assert_eq!(opened.len(), cells.len());
    assert!(opened.resident_bytes() > 0);
    for (index, (dim, boundary, discrete, stalk)) in cells.iter().enumerate() {
        assert_eq!(opened.dim(index), *dim);
        assert_eq!(opened.boundary(index), boundary.as_slice());
        assert_eq!(opened.discrete(index), discrete.as_slice());
        assert_eq!(opened.stalk(index), stalk.as_slice());
    }
    let _ = std::fs::remove_file(&path);
}
