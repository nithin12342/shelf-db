// 2026-12-12_19-56-03
// Dataset specification registry for the Rust Arrow/Parquet converter.
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Provenance commit at task start: 40ff61d9bf7fdaa98d15cf1f21971c9735ea4a5d
//
// This module declares every tabular dataset that the converter must read.
// It holds no conversion logic. The convert module consumes these records.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColType {
    I64,
    F64,
    Text,
}

#[derive(Clone, Debug)]
pub struct Column {
    pub name: String,
    pub ty: ColType,
}

impl Column {
    pub fn new(name: &str, ty: ColType) -> Self {
        Self {
            name: name.to_string(),
            ty,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Delimited,
    Tbl,
    Edge,
}

#[derive(Clone, Debug)]
pub struct TableSpec {
    pub source: PathBuf,
    pub output: String,
    pub kind: Kind,
    pub delimiter: u8,
    pub has_header: bool,
    pub null_token: Option<&'static str>,
    // An empty column list means infer names and types from the source.
    pub columns: Vec<Column>,
}

fn cols(defs: &[(&str, ColType)]) -> Vec<Column> {
    defs.iter().map(|(n, t)| Column::new(n, *t)).collect()
}

pub fn tpch_columns(stem: &str) -> Option<Vec<Column>> {
    use ColType::*;
    let defs: &[(&str, ColType)] = match stem {
        "customer" | "customer_measure" => &[
            ("c_custkey", I64),
            ("c_name", Text),
            ("c_address", Text),
            ("c_nationkey", I64),
            ("c_phone", Text),
            ("c_acctbal", F64),
            ("c_mktsegment", Text),
            ("c_comment", Text),
        ],
        "lineitem" => &[
            ("l_orderkey", I64),
            ("l_partkey", I64),
            ("l_suppkey", I64),
            ("l_linenumber", I64),
            ("l_quantity", F64),
            ("l_extendedprice", F64),
            ("l_discount", F64),
            ("l_tax", F64),
            ("l_returnflag", Text),
            ("l_linestatus", Text),
            ("l_shipdate", Text),
            ("l_commitdate", Text),
            ("l_receiptdate", Text),
            ("l_shipinstruct", Text),
            ("l_shipmode", Text),
            ("l_comment", Text),
        ],
        "nation" => &[
            ("n_nationkey", I64),
            ("n_name", Text),
            ("n_regionkey", I64),
            ("n_comment", Text),
        ],
        "orders" => &[
            ("o_orderkey", I64),
            ("o_custkey", I64),
            ("o_orderstatus", Text),
            ("o_totalprice", F64),
            ("o_orderdate", Text),
            ("o_orderpriority", Text),
            ("o_clerk", Text),
            ("o_shippriority", I64),
            ("o_comment", Text),
        ],
        "part" => &[
            ("p_partkey", I64),
            ("p_name", Text),
            ("p_mfgr", Text),
            ("p_brand", Text),
            ("p_type", Text),
            ("p_size", I64),
            ("p_container", Text),
            ("p_retailprice", F64),
            ("p_comment", Text),
        ],
        "partsupp" => &[
            ("ps_partkey", I64),
            ("ps_suppkey", I64),
            ("ps_availqty", I64),
            ("ps_supplycost", F64),
            ("ps_comment", Text),
        ],
        "region" => &[
            ("r_regionkey", I64),
            ("r_name", Text),
            ("r_comment", Text),
        ],
        "supplier" => &[
            ("s_suppkey", I64),
            ("s_name", Text),
            ("s_address", Text),
            ("s_nationkey", I64),
            ("s_phone", Text),
            ("s_acctbal", F64),
            ("s_comment", Text),
        ],
        _ => return None,
    };
    Some(cols(defs))
}

fn sorted_files(dir: &Path, suffix: &str, raw: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let name = path.file_name().and_then(|v| v.to_str()).unwrap_or("");
                if name.ends_with(suffix) {
                    out.push(PathBuf::from(rel_string(&path, raw)));
                }
            }
        }
    }
    out.sort();
    out
}

fn strip_suffixes(name: &str, suffixes: &[&str]) -> String {
    let mut value = name.to_string();
    for suffix in suffixes {
        if value.ends_with(suffix) {
            value.truncate(value.len() - suffix.len());
        }
    }
    value
}

fn rel_string(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn collect_ldbc_csv(dir: &Path, base: &Path, raw: &Path, specs: &mut Vec<TableSpec>) {
    let mut entries = Vec::new();
    if let Ok(read) = fs::read_dir(dir) {
        for entry in read.flatten() {
            entries.push(entry.path());
        }
    }
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_ldbc_csv(&path, base, raw, specs);
        } else if path.extension().and_then(|v| v.to_str()) == Some("csv") {
            let rel = rel_string(&path, base);
            let output = format!("ldbc/{}", strip_suffixes(&rel, &[".csv"]));
            // LDBC update streams have no header row. Other test tables do.
            let has_header = !rel.contains("/update_streams/");
            specs.push(TableSpec {
                source: PathBuf::from(rel_string(&path, raw)),
                output,
                kind: Kind::Delimited,
                delimiter: b'|',
                has_header,
                null_token: None,
                columns: Vec::new(),
            });
        }
    }
}

pub fn build_specs(raw: &Path) -> Vec<TableSpec> {
    let main = raw.join("shelf_db_all_datasets");
    let attached = raw.join("attached_datasets_full_2026-11-29_18-43-00");
    let nested = raw.join("nested");
    let mut specs = Vec::new();

    for path in sorted_files(&main.join("ieee_fraud"), ".csv", raw) {
        let stem = strip_suffixes(&path.file_name().unwrap().to_string_lossy(), &[".csv"]);
        specs.push(TableSpec {
            source: path,
            output: format!("ieee_fraud/{stem}"),
            kind: Kind::Delimited,
            delimiter: b',',
            has_header: true,
            null_token: None,
            columns: Vec::new(),
        });
    }

    for path in sorted_files(&main.join("imdb"), ".tsv.gz", raw) {
        let stem = strip_suffixes(&path.file_name().unwrap().to_string_lossy(), &[".tsv.gz"]);
        specs.push(TableSpec {
            source: path,
            output: format!("imdb/{stem}"),
            kind: Kind::Delimited,
            delimiter: b'\t',
            has_header: true,
            null_token: Some("\\N"),
            columns: Vec::new(),
        });
    }

    for path in sorted_files(&main.join("tpch/sf1_tbl"), ".tbl", raw) {
        let stem = strip_suffixes(&path.file_name().unwrap().to_string_lossy(), &[".tbl"]);
        specs.push(TableSpec {
            source: path,
            output: format!("tpch_sf1/{stem}"),
            kind: Kind::Tbl,
            delimiter: b'|',
            has_header: false,
            null_token: None,
            columns: tpch_columns(&stem).unwrap_or_default(),
        });
    }

    for folder in ["graph", "graph_production"] {
        for path in sorted_files(&main.join(folder), ".txt.gz", raw) {
            let stem = strip_suffixes(&path.file_name().unwrap().to_string_lossy(), &[".txt.gz"]);
            specs.push(TableSpec {
                source: path,
                output: format!("graph/{stem}"),
                kind: Kind::Edge,
                delimiter: b' ',
                has_header: false,
                null_token: None,
                columns: cols(&[("src", ColType::I64), ("dst", ColType::I64)]),
            });
        }
    }

    let measure = attached.join("tpch/sf1_tbl/customer_measure.tbl");
    if measure.is_file() {
        specs.push(TableSpec {
            source: PathBuf::from(rel_string(&measure, raw)),
            output: "tpch_sf1/customer_measure".to_string(),
            kind: Kind::Tbl,
            delimiter: b'|',
            has_header: false,
            null_token: None,
            columns: tpch_columns("customer_measure").unwrap_or_default(),
        });
    }

    let benchbase = nested.join("benchbase/benchbase-main/data/tpch-sf0.01");
    for path in sorted_files(&benchbase, ".tbl", raw) {
        let stem = strip_suffixes(&path.file_name().unwrap().to_string_lossy(), &[".tbl"]);
        specs.push(TableSpec {
            source: path,
            output: format!("benchbase_tpch_sf0_01/{stem}"),
            kind: Kind::Tbl,
            delimiter: b'|',
            has_header: false,
            null_token: None,
            columns: tpch_columns(&stem).unwrap_or_default(),
        });
    }

    let ldbc = nested.join("ldbc/ldbc_snb_interactive_v1_impls-main");
    if ldbc.is_dir() {
        collect_ldbc_csv(&ldbc, &ldbc, raw, &mut specs);
    }

    specs
}
