// 2026-12-12_19-56-03
// Rust Arrow/Parquet conversion engine. No Python or PyArrow is used here.
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Provenance commit at task start: 40ff61d9bf7fdaa98d15cf1f21971c9735ea4a5d

use arrow::array::{ArrayRef, Float64Builder, Int64Builder, StringBuilder};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use flate2::read::GzDecoder;
use parquet::arrow::ArrowWriter;
use parquet::basic::{Compression, ZstdLevel};
use parquet::file::properties::WriterProperties;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::spec::{ColType, Column, Kind, TableSpec};

const ROW_GROUP_SIZE: usize = 250_000;
const ZSTD_LEVEL: i32 = 7;

#[derive(Clone, Debug)]
pub struct ConvResult {
    pub source: String,
    pub output: String,
    pub format: String,
    pub source_bytes: u64,
    pub parquet_bytes: u64,
    pub source_rows: u64,
    pub parquet_rows: u64,
    pub columns: Vec<String>,
    pub warnings: u64,
    pub status: String,
}

enum Builder {
    I(Int64Builder),
    F(Float64Builder),
    S(StringBuilder),
}

impl Builder {
    fn new(ty: ColType) -> Self {
        match ty {
            ColType::I64 => Self::I(Int64Builder::new()),
            ColType::F64 => Self::F(Float64Builder::new()),
            ColType::Text => Self::S(StringBuilder::new()),
        }
    }

    fn push_null(&mut self) {
        match self {
            Self::I(b) => b.append_null(),
            Self::F(b) => b.append_null(),
            Self::S(b) => b.append_null(),
        }
    }

    fn push(&mut self, raw: &str, nullish: bool) -> Result<(), String> {
        let value = raw.trim_end_matches('\r');
        let is_null = if nullish {
            value.is_empty() || value == "\\N" || value.eq_ignore_ascii_case("nan")
        } else {
            value == "\\N"
        };
        if is_null {
            self.push_null();
            return Ok(());
        }
        match self {
            Self::I(b) => {
                let parsed = value
                    .parse::<i64>()
                    .map_err(|e| format!("i64 parse of '{value}': {e}"))?;
                b.append_value(parsed);
            }
            Self::F(b) => {
                let parsed = value
                    .parse::<f64>()
                    .map_err(|e| format!("f64 parse of '{value}': {e}"))?;
                b.append_value(parsed);
            }
            Self::S(b) => b.append_value(value),
        }
        Ok(())
    }

    fn finish(self) -> ArrayRef {
        match self {
            Self::I(mut b) => Arc::new(b.finish()),
            Self::F(mut b) => Arc::new(b.finish()),
            Self::S(mut b) => Arc::new(b.finish()),
        }
    }
}

struct Sink {
    path: PathBuf,
    types: Vec<ColType>,
    builders: Vec<Builder>,
    schema: Arc<Schema>,
    writer: ArrowWriter<File>,
    rows: u64,
    warnings: u64,
    nullish: bool,
}

impl Sink {
    fn new(path: &Path, columns: &[Column], nullish: bool) -> Result<Self, String> {
        let fields: Vec<Field> = columns
            .iter()
            .map(|c| {
                let ty = match c.ty {
                    ColType::I64 => DataType::Int64,
                    ColType::F64 => DataType::Float64,
                    ColType::Text => DataType::Utf8,
                };
                Field::new(&c.name, ty, true)
            })
            .collect();
        let schema = Arc::new(Schema::new(fields));
        let level = ZstdLevel::try_new(ZSTD_LEVEL).map_err(|e| e.to_string())?;
        let props = WriterProperties::builder()
            .set_compression(Compression::ZSTD(level))
            .set_dictionary_enabled(true)
            .build();
        let writer = ArrowWriter::try_new(File::create(path).map_err(|e| e.to_string())?, schema.clone(), Some(props))
            .map_err(|e| e.to_string())?;
        Ok(Self {
            path: path.to_path_buf(),
            types: columns.iter().map(|c| c.ty).collect(),
            builders: columns.iter().map(|c| Builder::new(c.ty)).collect(),
            schema,
            writer,
            rows: 0,
            warnings: 0,
            nullish,
        })
    }

    fn push_row(&mut self, values: &[&str]) -> Result<(), String> {
        let width = self.types.len();
        if values.len() != width {
            self.warnings += 1;
        }
        for index in 0..width {
            let value = values.get(index).copied().unwrap_or("");
            if let Err(_error) = self.builders[index].push(value, self.nullish) {
                self.warnings += 1;
                self.builders[index].push_null();
            }
        }
        self.rows += 1;
        if self.rows % ROW_GROUP_SIZE as u64 == 0 {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), String> {
        let fresh = self.types.iter().map(|ty| Builder::new(*ty)).collect();
        let used = std::mem::replace(&mut self.builders, fresh);
        let arrays: Vec<ArrayRef> = used.into_iter().map(|b| b.finish()).collect();
        if arrays.iter().any(|a| a.is_empty()) {
            return Ok(());
        }
        let batch = RecordBatch::try_new(self.schema.clone(), arrays).map_err(|e| e.to_string())?;
        self.writer.write(&batch).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn finish(mut self) -> Result<(u64, u64, u64, u64), String> {
        self.flush()?;
        let meta = self.writer.close().map_err(|e| e.to_string())?;
        let bytes = fs::metadata(&self.path).map_err(|e| e.to_string())?.len();
        Ok((
            self.rows,
            meta.file_metadata().num_rows() as u64,
            bytes,
            self.warnings,
        ))
    }
}

fn open_reader(path: &Path) -> Result<Box<dyn BufRead>, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if path.extension().and_then(|v| v.to_str()) == Some("gz") {
        Ok(Box::new(BufReader::new(GzDecoder::new(file))))
    } else {
        Ok(Box::new(BufReader::new(file)))
    }
}

fn csv_reader(reader: Box<dyn BufRead>, spec: &TableSpec) -> csv::Reader<Box<dyn BufRead>> {
    csv::ReaderBuilder::new()
        .delimiter(spec.delimiter)
        .has_headers(spec.has_header)
        .quoting(true)
        .flexible(true)
        .from_reader(reader)
}

fn infer_type(values: &[&str], null_token: Option<&str>) -> ColType {
    let mut seen = false;
    let mut all_i = true;
    let mut all_f = true;
    for raw in values {
        let value = raw.trim();
        if value.is_empty() || value == "\\N" || Some(value) == null_token {
            continue;
        }
        seen = true;
        if value.parse::<i64>().is_err() {
            all_i = false;
        }
        if value.parse::<f64>().is_err() {
            all_f = false;
        }
    }
    if seen && all_i {
        ColType::I64
    } else if seen && all_f {
        ColType::F64
    } else {
        ColType::Text
    }
}

fn infer_delimited(source: &Path, spec: &TableSpec) -> Result<Vec<Column>, String> {
    let mut reader = csv_reader(open_reader(source)?, spec);
    let header: Vec<String> = if spec.has_header {
        reader
            .headers()
            .map_err(|e| e.to_string())?
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if v.is_empty() {
                    format!("col_{}", i + 1)
                } else {
                    v.to_string()
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    let mut samples: Vec<csv::StringRecord> = Vec::new();
    if spec.has_header {
        for record in reader.records().take(1000) {
            samples.push(record.map_err(|e| e.to_string())?);
        }
    } else {
        // Headerless tables need a full scan to find the widest row.
        for record in reader.records() {
            samples.push(record.map_err(|e| e.to_string())?);
        }
    }
    if samples.is_empty() {
        return Err(format!("no data rows in {}", source.display()));
    }
    let width = samples.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut names = header;
    while names.len() < width {
        names.push(format!("col_{}", names.len() + 1));
    }
    names.truncate(width);
    let mut seen_names: Vec<String> = Vec::new();
    for name in names.iter_mut() {
        let base = name.clone();
        let mut candidate = base.clone();
        let mut suffix = 2;
        while seen_names.contains(&candidate) {
            candidate = format!("{base}_{suffix}");
            suffix += 1;
        }
        seen_names.push(candidate.clone());
        *name = candidate;
    }
    let mut columns = Vec::with_capacity(width);
    for index in 0..width {
        let values: Vec<&str> = samples.iter().filter_map(|r| r.get(index)).collect();
        columns.push(Column::new(&names[index], infer_type(&values, spec.null_token)));
    }
    Ok(columns)
}

fn format_name(spec: &TableSpec) -> String {
    let file = spec.source.to_string_lossy().replace('\\', "/");
    if file.ends_with(".tsv.gz") {
        "tsv.gz".to_string()
    } else if file.ends_with(".txt.gz") {
        "edge.gz".to_string()
    } else if let Some(ext) = spec.source.extension().and_then(|v| v.to_str()) {
        ext.to_string()
    } else {
        "unknown".to_string()
    }
}

pub fn convert_spec(spec: &TableSpec, raw: &Path, out: &Path) -> Result<ConvResult, String> {
    let source = raw.join(&spec.source);
    if !source.is_file() {
        return Err(format!("missing source: {}", source.display()));
    }
    let source_bytes = fs::metadata(&source).map_err(|e| e.to_string())?.len();
    let columns = if spec.columns.is_empty() {
        infer_delimited(&source, spec)?
    } else {
        spec.columns.clone()
    };
    let output_path = out.join(format!("{}.parquet", spec.output));
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut sink = Sink::new(&output_path, &columns, spec.kind == Kind::Delimited)?;

    match spec.kind {
        Kind::Delimited => {
            let mut reader = csv_reader(open_reader(&source)?, spec);
            for record in reader.records() {
                let record = record.map_err(|e| e.to_string())?;
                let values: Vec<&str> = record.iter().collect();
                sink.push_row(&values)?;
            }
        }
        Kind::Tbl => {
            let reader = open_reader(&source)?;
            for line in reader.lines() {
                let line = line.map_err(|e| e.to_string())?;
                let line = line.trim_end_matches('\r');
                if line.is_empty() {
                    continue;
                }
                let body = line.strip_suffix('|').unwrap_or(line);
                let values: Vec<&str> = body.split('|').collect();
                sink.push_row(&values)?;
            }
        }
        Kind::Edge => {
            let reader = open_reader(&source)?;
            for line in reader.lines() {
                let line = line.map_err(|e| e.to_string())?;
                if line.starts_with('#') || line.trim().is_empty() {
                    continue;
                }
                let values: Vec<&str> = line.split_whitespace().collect();
                sink.push_row(&values)?;
            }
        }
    }

    let (source_rows, parquet_rows, parquet_bytes, warnings) = sink.finish()?;
    let status = if source_rows == parquet_rows && source_rows > 0 {
        "verified"
    } else {
        "ROW_MISMATCH"
    };
    Ok(ConvResult {
        source: spec.source.to_string_lossy().replace('\\', "/"),
        output: format!("{}.parquet", spec.output),
        format: format_name(spec),
        source_bytes,
        parquet_bytes,
        source_rows,
        parquet_rows,
        columns: columns.iter().map(|c| c.name.clone()).collect(),
        warnings,
        status: status.to_string(),
    })
}
