// Timestamp: 2026-12-06_15-34-06 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Top commit: 364e4c6d60fd4543cf812e350aa7fe9e03e56f13
//
// Execute representative corpus queries against real input rows.
//
// Each test builds a complete program with DEFINE and INSERT statements and
// calls the production `topological::execute_bulk` path. The expected value
// is derived from the input rows in the test, not from the query text.
// The corpus validation test covers the full 48-case text. This test covers
// every operator that the corpus uses: point filter, filtered count, grouped
// sum, distinct by grouping, two-face join, multi-aggregate, bounded slice,
// LAST per group, and a text join.

use sheaf_app::model::Value;
use sheaf_app::topological::execute_bulk;

fn number(value: &Value) -> f64 {
    match value {
        Value::Int(v) => *v as f64,
        Value::Float(v) => *v,
        other => panic!("a numeric value is required, found {other:?}"),
    }
}

fn text(value: &Value) -> &str {
    match value {
        Value::Text(v) => v,
        other => panic!("a text value is required, found {other:?}"),
    }
}

#[test]
fn th01_point_filter_returns_the_matching_customer() {
    let source = r#"
DEFINE CELL TYPE CustomerRow (dim: 0, discrete: { c_id: u64, c_name: string, c_segment: string }, continuous: Float32[1]);
DEFINE HYPERCELL TYPE Customer (dim: 1, discrete: { }, continuous: Float32[1]);
DEFINE MORPHISM CustomerRowToCustomer: CustomerRow -> Customer USING PROJECTION { } AND MATRIX [[1.0]];
INSERT CELL CustomerRow(1) DISCRETE { c_id: 42, c_name: "Alice", c_segment: "BUILDING" } CONTINUOUS [1.0];
INSERT CELL CustomerRow(2) DISCRETE { c_id: 43, c_name: "Bob", c_segment: "MACHINERY" } CONTINUOUS [1.0];
INSERT HYPERCELL Customer(1001) OVER BOUNDARY [CustomerRow(1)] DISCRETE { } CONTINUOUS [1.0];
INSERT HYPERCELL Customer(1002) OVER BOUNDARY [CustomerRow(2)] DISCRETE { } CONTINUOUS [1.0];
MATCH HYPERCELL c: Customer OVER (r: CustomerRow) WHERE r.c_id == 42 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_name };
"#;
    let output = execute_bulk(source).expect("TH-01 must execute");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(text(&output.rows[0][0]), "Alice");
}

#[test]
fn th03_filtered_count_matches_the_input_rows() {
    let source = r#"
DEFINE CELL TYPE LineItemRow (dim: 0, discrete: { l_id: u64, l_order: u64, l_quantity: u64, l_price: f64, l_return: string }, continuous: Float32[1]);
DEFINE HYPERCELL TYPE LineItem (dim: 1, discrete: { }, continuous: Float32[1]);
DEFINE MORPHISM LineItemRowToLineItem: LineItemRow -> LineItem USING PROJECTION { } AND MATRIX [[1.0]];
INSERT CELL LineItemRow(1) DISCRETE { l_id: 1, l_order: 10, l_quantity: 3, l_price: 1.5, l_return: "A" } CONTINUOUS [1.0];
INSERT CELL LineItemRow(2) DISCRETE { l_id: 2, l_order: 10, l_quantity: 9, l_price: 2.0, l_return: "N" } CONTINUOUS [1.0];
INSERT CELL LineItemRow(3) DISCRETE { l_id: 3, l_order: 11, l_quantity: 4, l_price: 1.0, l_return: "A" } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1001) OVER BOUNDARY [LineItemRow(1)] DISCRETE { } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1002) OVER BOUNDARY [LineItemRow(2)] DISCRETE { } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1003) OVER BOUNDARY [LineItemRow(3)] DISCRETE { } CONTINUOUS [1.0];
MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) WHERE r.l_quantity < 5 SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { COUNT(r.l_id) };
"#;
    let output = execute_bulk(source).expect("TH-03 must execute");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(output.rows[0][0], Value::Int(2), "rows 1 and 3 have quantity below 5");
}

#[test]
fn th06_grouped_sum_matches_the_per_group_arithmetic() {
    let source = r#"
DEFINE CELL TYPE LineItemRow (dim: 0, discrete: { l_id: u64, l_order: u64, l_quantity: u64, l_price: f64, l_return: string }, continuous: Float32[1]);
DEFINE HYPERCELL TYPE LineItem (dim: 1, discrete: { }, continuous: Float32[1]);
DEFINE MORPHISM LineItemRowToLineItem: LineItemRow -> LineItem USING PROJECTION { } AND MATRIX [[1.0]];
INSERT CELL LineItemRow(1) DISCRETE { l_id: 1, l_order: 10, l_quantity: 3, l_price: 1.5, l_return: "A" } CONTINUOUS [1.0];
INSERT CELL LineItemRow(2) DISCRETE { l_id: 2, l_order: 10, l_quantity: 9, l_price: 2.0, l_return: "N" } CONTINUOUS [1.0];
INSERT CELL LineItemRow(3) DISCRETE { l_id: 3, l_order: 11, l_quantity: 4, l_price: 1.0, l_return: "A" } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1001) OVER BOUNDARY [LineItemRow(1)] DISCRETE { } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1002) OVER BOUNDARY [LineItemRow(2)] DISCRETE { } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1003) OVER BOUNDARY [LineItemRow(3)] DISCRETE { } CONTINUOUS [1.0];
MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) GROUP BY r.l_return SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { r.l_return, SUM(r.l_price) };
"#;
    let output = execute_bulk(source).expect("TH-06 must execute");
    assert_eq!(output.rows.len(), 2);
    assert_eq!(text(&output.rows[0][0]), "A");
    assert!((number(&output.rows[0][1]) - 2.5).abs() < 1e-9, "A holds 1.5 + 1.0");
    assert_eq!(text(&output.rows[1][0]), "N");
    assert!((number(&output.rows[1][1]) - 2.0).abs() < 1e-9, "N holds 2.0");
}

#[test]
fn th08_grouping_one_key_returns_each_distinct_value_once() {
    let source = r#"
DEFINE CELL TYPE LineItemRow (dim: 0, discrete: { l_id: u64, l_order: u64, l_quantity: u64, l_price: f64, l_return: string }, continuous: Float32[1]);
DEFINE HYPERCELL TYPE LineItem (dim: 1, discrete: { }, continuous: Float32[1]);
DEFINE MORPHISM LineItemRowToLineItem: LineItemRow -> LineItem USING PROJECTION { } AND MATRIX [[1.0]];
INSERT CELL LineItemRow(1) DISCRETE { l_id: 1, l_order: 10, l_quantity: 3, l_price: 1.5, l_return: "A" } CONTINUOUS [1.0];
INSERT CELL LineItemRow(2) DISCRETE { l_id: 2, l_order: 10, l_quantity: 9, l_price: 2.0, l_return: "N" } CONTINUOUS [1.0];
INSERT CELL LineItemRow(3) DISCRETE { l_id: 3, l_order: 11, l_quantity: 4, l_price: 1.0, l_return: "A" } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1001) OVER BOUNDARY [LineItemRow(1)] DISCRETE { } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1002) OVER BOUNDARY [LineItemRow(2)] DISCRETE { } CONTINUOUS [1.0];
INSERT HYPERCELL LineItem(1003) OVER BOUNDARY [LineItemRow(3)] DISCRETE { } CONTINUOUS [1.0];
MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) GROUP BY r.l_return SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { r.l_return };
"#;
    let output = execute_bulk(source).expect("TH-08 must execute");
    assert_eq!(output.rows.len(), 2);
    assert_eq!(text(&output.rows[0][0]), "A");
    assert_eq!(text(&output.rows[1][0]), "N");
}

#[test]
fn th10_two_face_join_returns_the_referenced_customer() {
    let source = r#"
DEFINE CELL TYPE OrderRow (dim: 0, discrete: { o_id: u64, o_total: f64, o_customer: u64 }, continuous: Float32[1]);
DEFINE CELL TYPE CustomerRow (dim: 0, discrete: { c_id: u64, c_name: string, c_segment: string }, continuous: Float32[1]);
DEFINE HYPERCELL TYPE Order (dim: 1, discrete: { }, continuous: Float32[1]);
DEFINE MORPHISM OrderRowToOrder: OrderRow -> Order USING PROJECTION { } AND MATRIX [[1.0]];
DEFINE MORPHISM CustomerRowToOrder: CustomerRow -> Order USING PROJECTION { } AND MATRIX [[1.0]];
INSERT CELL CustomerRow(1) DISCRETE { c_id: 42, c_name: "Alice", c_segment: "BUILDING" } CONTINUOUS [1.0];
INSERT CELL OrderRow(2) DISCRETE { o_id: 7, o_total: 300000.0, o_customer: 42 } CONTINUOUS [1.0];
INSERT CELL OrderRow(3) DISCRETE { o_id: 8, o_total: 100000.0, o_customer: 42 } CONTINUOUS [1.0];
INSERT HYPERCELL Order(1001) OVER BOUNDARY [OrderRow(2), CustomerRow(1)] DISCRETE { } CONTINUOUS [1.0];
INSERT HYPERCELL Order(1002) OVER BOUNDARY [OrderRow(3), CustomerRow(1)] DISCRETE { } CONTINUOUS [1.0];
MATCH HYPERCELL o: Order OVER (r: OrderRow, c: CustomerRow) WHERE r.o_total > 250000.0 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.o_id, c.c_name };
"#;
    let output = execute_bulk(source).expect("TH-10 must execute");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(output.rows[0][0], Value::Int(7));
    assert_eq!(text(&output.rows[0][1]), "Alice");
}

const HIT_DDL: &str = "DEFINE CELL TYPE HitRow (dim: 0, discrete: { WatchID: u64, AdvEngineID: u64, ResolutionWidth: u64, UserID: u64, SearchPhrase: string, EventDate: u64, RegionID: u64, MobilePhone: u64, MobilePhoneModel: string, SearchEngineID: u64, ClientIP: u64, URL: string, Title: string, CounterID: u64, IsRefresh: u64, DontCountHits: u64, IsLink: u64, IsDownload: u64, TraficSourceID: i64, RefererHash: u64, URLHash: u64, WindowClientWidth: u64, WindowClientHeight: u64, EventTime: u64 }, continuous: Float32[1]);\n\
DEFINE HYPERCELL TYPE Hit (dim: 1, discrete: { }, continuous: Float32[1]);\n\
DEFINE MORPHISM HitRowToHit: HitRow -> Hit USING PROJECTION { } AND MATRIX [[1.0]];\n";

fn hit_row(id: u64, watch: u64, adv: u64, width: u64) -> String {
    format!(
        "INSERT CELL HitRow({id}) DISCRETE {{ WatchID: {watch}, AdvEngineID: {adv}, ResolutionWidth: {width}, UserID: 0, SearchPhrase: \"\", EventDate: 0, RegionID: 0, MobilePhone: 0, MobilePhoneModel: \"\", SearchEngineID: 0, ClientIP: 0, URL: \"\", Title: \"\", CounterID: 0, IsRefresh: 0, DontCountHits: 0, IsLink: 0, IsDownload: 0, TraficSourceID: 0, RefererHash: 0, URLHash: 0, WindowClientWidth: 0, WindowClientHeight: 0, EventTime: 0 }} CONTINUOUS [1.0];\n\
INSERT HYPERCELL Hit({hyper}) OVER BOUNDARY [HitRow({id})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
        hyper = 1000 + id
    )
}

#[test]
fn cb03_multi_aggregate_matches_the_input_arithmetic() {
    let mut source = String::from(HIT_DDL);
    source.push_str(&hit_row(1, 1, 2, 100));
    source.push_str(&hit_row(2, 2, 0, 200));
    source.push_str(&hit_row(3, 3, 4, 300));
    source.push_str("MATCH HYPERCELL h: Hit OVER (r: HitRow) SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { SUM(r.AdvEngineID), COUNT(r.WatchID), AVG(r.ResolutionWidth) };");

    let output = execute_bulk(&source).expect("CB-03 must execute");
    assert_eq!(output.rows.len(), 1);
    let row = &output.rows[0];
    assert_eq!(row[0], Value::Int(6), "2 + 0 + 4");
    assert_eq!(row[1], Value::Int(3));
    assert!((number(&row[2]) - 200.0).abs() < 1e-9, "(100 + 200 + 300) / 3");
}

#[test]
fn kdb02_bounded_slice_returns_one_aggregate_row() {
    let source = r#"
DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];
INSERT HYPERCELL Tick(1001) OVER BOUNDARY [Symbol(1)] DISCRETE { time: 900, bucket: 15, price: 10.0, size: 1 } CONTINUOUS [1.0, 0.0];
INSERT HYPERCELL Tick(1002) OVER BOUNDARY [Symbol(1)] DISCRETE { time: 1500, bucket: 25, price: 20.0, size: 2 } CONTINUOUS [1.0, 0.0];
INSERT HYPERCELL Tick(1003) OVER BOUNDARY [Symbol(1)] DISCRETE { time: 4500, bucket: 75, price: 30.0, size: 3 } CONTINUOUS [1.0, 0.0];
INSERT HYPERCELL Tick(1004) OVER BOUNDARY [Symbol(1)] DISCRETE { time: 4501, bucket: 75, price: 999.0, size: 4 } CONTINUOUS [1.0, 0.0];
MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time >= 900 AND t.time <= 4500 SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { AVG(t.price), SUM(t.size) };
"#;
    let output = execute_bulk(source).expect("KDB-02 must execute");
    assert_eq!(output.rows.len(), 1, "the q form returns one aggregate row");
    assert!((number(&output.rows[0][0]) - 20.0).abs() < 1e-9, "(10 + 20 + 30) / 3");
    assert_eq!(output.rows[0][1], Value::Int(6), "1 + 2 + 3, the 4501 row is outside");
}

#[test]
fn tsbs01_last_per_host_uses_insertion_order() {
    let source = r#"
DEFINE CELL TYPE HostRow (dim: 0, discrete: { hostname: string, region: string }, continuous: Float32[1]);
DEFINE HYPERCELL TYPE Reading (dim: 1, discrete: { time: u64, bucket: u64, usage_user: f64 }, continuous: Float32[1]);
DEFINE MORPHISM HostRowToReading: HostRow -> Reading USING PROJECTION { } AND MATRIX [[1.0]];
INSERT CELL HostRow(1) DISCRETE { hostname: "host_0", region: "us" } CONTINUOUS [1.0];
INSERT CELL HostRow(2) DISCRETE { hostname: "host_1", region: "eu" } CONTINUOUS [1.0];
INSERT HYPERCELL Reading(1001) OVER BOUNDARY [HostRow(1)] DISCRETE { time: 10, bucket: 0, usage_user: 10.0 } CONTINUOUS [1.0];
INSERT HYPERCELL Reading(1002) OVER BOUNDARY [HostRow(1)] DISCRETE { time: 20, bucket: 0, usage_user: 20.0 } CONTINUOUS [1.0];
INSERT HYPERCELL Reading(1003) OVER BOUNDARY [HostRow(2)] DISCRETE { time: 10, bucket: 0, usage_user: 30.0 } CONTINUOUS [1.0];
MATCH HYPERCELL r: Reading OVER (h: HostRow) GROUP BY h.hostname SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { h.hostname, LAST(r.time), LAST(r.usage_user) };
"#;
    let output = execute_bulk(source).expect("TSBS-01 must execute");
    assert_eq!(output.rows.len(), 2);
    assert_eq!(text(&output.rows[0][0]), "host_0");
    assert_eq!(output.rows[0][1], Value::Int(20), "the last host_0 reading is time 20");
    assert_eq!(text(&output.rows[1][0]), "host_1");
    assert_eq!(output.rows[1][1], Value::Int(10));
}

#[test]
fn ldbc03_text_join_returns_the_message_creator() {
    let source = r#"
DEFINE CELL TYPE MessageRow (dim: 0, discrete: { m_id: u64, m_content: string, m_ps_imagefile: string, m_creationdate: u64 }, continuous: Float32[1]);
DEFINE CELL TYPE PersonRow (dim: 0, discrete: { p_id: u64, p_firstname: string, p_lastname: string }, continuous: Float32[1]);
DEFINE HYPERCELL TYPE MessageWithCreator (dim: 1, discrete: { }, continuous: Float32[1]);
DEFINE MORPHISM MessageRowToMessageWithCreator: MessageRow -> MessageWithCreator USING PROJECTION { } AND MATRIX [[1.0]];
DEFINE MORPHISM PersonRowToMessageWithCreator: PersonRow -> MessageWithCreator USING PROJECTION { } AND MATRIX [[1.0]];
INSERT CELL MessageRow(1) DISCRETE { m_id: 206158431836, m_content: "hello", m_ps_imagefile: "", m_creationdate: 1000 } CONTINUOUS [1.0];
INSERT CELL PersonRow(2) DISCRETE { p_id: 42, p_firstname: "Jose", p_lastname: "Rodriguez" } CONTINUOUS [1.0];
INSERT HYPERCELL MessageWithCreator(1001) OVER BOUNDARY [MessageRow(1), PersonRow(2)] DISCRETE { } CONTINUOUS [1.0];
MATCH HYPERCELL m: MessageWithCreator OVER (r: MessageRow, p: PersonRow) WHERE r.m_id == 206158431836 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.p_id, p.p_firstname, p.p_lastname };
"#;
    let output = execute_bulk(source).expect("LDBC-03 must execute");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(output.rows[0][0], Value::Int(42));
    assert_eq!(text(&output.rows[0][1]), "Jose");
    assert_eq!(text(&output.rows[0][2]), "Rodriguez");
}
