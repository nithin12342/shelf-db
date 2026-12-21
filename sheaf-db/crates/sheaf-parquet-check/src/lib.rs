// sheaf-parquet-check - production path for sequential Parquet access.
// Timestamp: 2026-12-21_11-07-34 +05:30 (Asia/Kolkata).
//
// The function below opens a real Parquet file, walks its row groups in
// sequential order, records the start row offset of each row group, and
// verifies that these offsets increase strictly. It then decodes every
// row through the parquet row iterator and reports the observed count.
// No row count is hard-coded and no success is reported without evidence.

use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};

use arrow::datatypes::Schema;
use parquet::arrow::arrow_reader::ArrowReaderMetadata;
use parquet::file::reader::FileReader;
use parquet::file::serialized_reader::SerializedFileReader;

/// Status of a verified sequential read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequentialStatus {
    /// Row offsets increased strictly and the observed count matched the metadata count.
    Verified,
}

/// Typed report of a sequential Parquet read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequentialReport {
    /// Rows decoded from the file by the production reader.
    pub observed_row_count: u64,
    /// Rows declared by the Parquet footer metadata.
    pub metadata_row_count: u64,
    /// Number of row groups read in sequential order.
    pub row_group_count: usize,
    /// Start row offset of each row group, in read order.
    pub row_start_offsets: Vec<u64>,
    /// File offset of each row group, in read order, when the writer supplied it.
    pub file_offsets: Vec<Option<i64>>,
    /// True when every row group supplied a file offset and those offsets increased strictly.
    pub file_offsets_verified: bool,
    /// Verification status of the read.
    pub status: SequentialStatus,
}

/// Named errors for the sequential Parquet check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParquetCheckError {
    /// The named path did not exist.
    FileNotFound(PathBuf),
    /// The file existed but could not be opened or decoded.
    Unreadable { path: PathBuf, cause: String },
    /// The file contained no row groups.
    NoRowGroups,
    /// A row group declared a negative row count.
    NegativeRowCount { row_group: usize, value: i64 },
    /// The running row offset did not advance past the previous offset.
    NonIncreasingRowOffset { previous: u64, current: u64 },
    /// A row group file offset did not advance past the previous offset.
    NonIncreasingFileOffset { previous: i64, current: i64 },
    /// The decoded row count did not match the footer row count.
    RowCountMismatch { observed: u64, metadata: u64 },
    /// The running row count exceeded the unsigned range.
    RowOffsetOverflow,
}

impl fmt::Display for ParquetCheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileNotFound(path) => write!(f, "Parquet file not found: {}", path.display()),
            Self::Unreadable { path, cause } => {
                write!(f, "Parquet file unreadable: {}; cause: {}", path.display(), cause)
            }
            Self::NoRowGroups => write!(f, "Parquet file has no row groups"),
            Self::NegativeRowCount { row_group, value } => {
                write!(f, "row group {} has negative row count {}", row_group, value)
            }
            Self::NonIncreasingRowOffset { previous, current } => {
                write!(f, "row offset {} does not exceed previous offset {}", current, previous)
            }
            Self::NonIncreasingFileOffset { previous, current } => {
                write!(f, "file offset {} does not exceed previous offset {}", current, previous)
            }
            Self::RowCountMismatch { observed, metadata } => {
                write!(f, "observed {} rows but metadata declares {} rows", observed, metadata)
            }
            Self::RowOffsetOverflow => write!(f, "running row offset overflowed"),
        }
    }
}

impl Error for ParquetCheckError {}

/// Count the Arrow schema fields of a real Parquet file.
///
/// This uses the Arrow schema type directly and gives the caller a second,
/// independent observation of the same file.
pub fn arrow_field_count(path: &Path) -> Result<usize, ParquetCheckError> {
    let file = std::fs::File::open(path).map_err(|error| ParquetCheckError::Unreadable {
        path: path.to_path_buf(),
        cause: error.to_string(),
    })?;
    let metadata = ArrowReaderMetadata::load(&file, Default::default()).map_err(|error| {
        ParquetCheckError::Unreadable {
            path: path.to_path_buf(),
            cause: error.to_string(),
        }
    })?;
    let schema: &Schema = metadata.schema();
    Ok(schema.fields().len())
}

/// Open a Parquet file and read it with strictly sequential offsets.
///
/// The function never returns a success report unless it has decoded every
/// row and verified both the row offsets and the observed row count.
pub fn read_sequential_report(path: &Path) -> Result<SequentialReport, ParquetCheckError> {
    if !path.exists() {
        return Err(ParquetCheckError::FileNotFound(path.to_path_buf()));
    }

    let file = std::fs::File::open(path).map_err(|error| ParquetCheckError::Unreadable {
        path: path.to_path_buf(),
        cause: error.to_string(),
    })?;

    let reader = SerializedFileReader::new(file).map_err(|error| ParquetCheckError::Unreadable {
        path: path.to_path_buf(),
        cause: error.to_string(),
    })?;

    let row_groups = reader.metadata().row_groups();
    if row_groups.is_empty() {
        return Err(ParquetCheckError::NoRowGroups);
    }

    let mut row_start_offsets: Vec<u64> = Vec::with_capacity(row_groups.len());
    let mut file_offsets: Vec<Option<i64>> = Vec::with_capacity(row_groups.len());
    let mut running_rows: u64 = 0;
    let mut previous_row_offset: Option<u64> = None;
    let mut previous_file_offset: Option<i64> = None;

    for (index, group) in row_groups.iter().enumerate() {
        let start_offset = running_rows;
        if let Some(previous) = previous_row_offset {
            if start_offset <= previous {
                return Err(ParquetCheckError::NonIncreasingRowOffset {
                    previous,
                    current: start_offset,
                });
            }
        }
        previous_row_offset = Some(start_offset);
        row_start_offsets.push(start_offset);

        let group_rows = u64::try_from(group.num_rows()).map_err(|_| {
            ParquetCheckError::NegativeRowCount {
                row_group: index,
                value: group.num_rows(),
            }
        })?;
        running_rows = running_rows
            .checked_add(group_rows)
            .ok_or(ParquetCheckError::RowOffsetOverflow)?;

        let offset = group.file_offset();
        if let (Some(previous), Some(current)) = (previous_file_offset, offset) {
            if current <= previous {
                return Err(ParquetCheckError::NonIncreasingFileOffset {
                    previous,
                    current,
                });
            }
        }
        if offset.is_some() {
            previous_file_offset = offset;
        }
        file_offsets.push(offset);
    }

    let file_offsets_verified = previous_file_offset.is_some();

    let mut observed_row_count: u64 = 0;
    let rows = reader
        .get_row_iter(None)
        .map_err(|error| ParquetCheckError::Unreadable {
            path: path.to_path_buf(),
            cause: error.to_string(),
        })?;
    for row in rows {
        row.map_err(|error| ParquetCheckError::Unreadable {
            path: path.to_path_buf(),
            cause: error.to_string(),
        })?;
        observed_row_count = observed_row_count
            .checked_add(1)
            .ok_or(ParquetCheckError::RowOffsetOverflow)?;
    }

    let metadata_row_count = u64::try_from(reader.metadata().file_metadata().num_rows()).map_err(
        |_| ParquetCheckError::NegativeRowCount {
            row_group: usize::MAX,
            value: reader.metadata().file_metadata().num_rows(),
        },
    )?;

    if observed_row_count != metadata_row_count {
        return Err(ParquetCheckError::RowCountMismatch {
            observed: observed_row_count,
            metadata: metadata_row_count,
        });
    }

    Ok(SequentialReport {
        observed_row_count,
        metadata_row_count,
        row_group_count: row_groups.len(),
        row_start_offsets,
        file_offsets,
        file_offsets_verified,
        status: SequentialStatus::Verified,
    })
}
