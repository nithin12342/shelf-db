// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D4. Monotonic temporal one-cell stalk.
//
// A temporal one-cell is one (timestamp, key, value) fact. Cells arrive in
// non-decreasing timestamp order. Cells are grouped into fixed-count slabs so
// LATEST ON, ASOF JOIN, and SAMPLE BY can prune whole slabs. The CSV fixtures
// used by the tests have no timestamp column, so the real order key is the
// monotonic time value and the real price or total is the measured value.
//
// Traceability: REQ-D4 -> SPEC-D4 -> FILE-D4 -> MONOTONIC_TEMPORAL_STALK -> VERIFY-D4.

use std::collections::HashMap;
use std::fmt;

/// Default number of one-cells in a slab.
pub const DEFAULT_SLAB_CELLS: usize = 16usize;

/// A named failure in a temporal stalk operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemporalError {
    /// A timestamp moved backwards.
    NonMonotonic { previous: u64, attempted: u64 },
    /// A sample interval of zero cannot form a bucket.
    ZeroInterval,
    /// A CSV row did not have the expected field.
    MalformedRow(&'static str),
}

impl fmt::Display for TemporalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemporalError::NonMonotonic { previous, attempted } => {
                write!(f, "timestamp {attempted} precedes {previous}")
            }
            TemporalError::ZeroInterval => write!(f, "sample interval is zero"),
            TemporalError::MalformedRow(reason) => write!(f, "malformed CSV row: {reason}"),
        }
    }
}

impl std::error::Error for TemporalError {}

/// One temporal one-cell fact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TemporalCell {
    /// Monotonic time value. Equal values are allowed.
    pub timestamp: u64,
    /// Entity key, for example an order key.
    pub key: u64,
    /// Measured value, for example a price.
    pub value: f64,
}

impl TemporalCell {
    /// Build one temporal cell.
    pub const fn new(timestamp: u64, key: u64, value: f64) -> Self {
        Self { timestamp, key, value }
    }
}

/// Aggregation used by SAMPLE BY.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleAgg {
    /// First value in the bucket.
    First,
    /// Last value in the bucket.
    Last,
    /// Smallest value in the bucket.
    Min,
    /// Largest value in the bucket.
    Max,
    /// Sum of values in the bucket.
    Sum,
    /// Number of values in the bucket.
    Count,
}

/// One downsampled time bucket.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Inclusive left edge of the bucket.
    pub bucket: u64,
    /// Aggregated value.
    pub value: f64,
    /// Number of source cells in the bucket.
    pub count: u64,
}

/// One ASOF JOIN result row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AsOfPair {
    /// Join key.
    pub key: u64,
    /// Latest left value at or before the time.
    pub left: Option<TemporalCell>,
    /// Latest right value at or before the time.
    pub right: Option<TemporalCell>,
}

/// An append-only stalk of temporal one-cells with slab indexes.
#[derive(Clone, Debug, PartialEq)]
pub struct MonotonicTemporalStalk {
    cells: Vec<TemporalCell>,
    slab_starts: Vec<u32>,
    slab_max_ts: Vec<u64>,
    slab_cells: usize,
    /// Cell positions per key. Each position list is timestamp-sorted.
    key_index: HashMap<u64, Vec<usize>>,
}

impl MonotonicTemporalStalk {
    /// Build an empty stalk with the default slab size.
    pub fn new() -> Self {
        Self::with_slab_cells(DEFAULT_SLAB_CELLS)
    }

    /// Build an empty stalk with a given slab size.
    pub fn with_slab_cells(slab_cells: usize) -> Self {
        Self {
            cells: Vec::new(),
            slab_starts: Vec::new(),
            slab_max_ts: Vec::new(),
            slab_cells: slab_cells.max(1),
            key_index: HashMap::new(),
        }
    }

    /// Number of temporal cells.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// True when the stalk holds no cell.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// All cells in append order.
    pub fn cells(&self) -> &[TemporalCell] {
        &self.cells
    }

    /// Last timestamp, or `None` when empty.
    pub fn last_timestamp(&self) -> Option<u64> {
        self.cells.last().map(|cell| cell.timestamp)
    }

    /// Number of slabs.
    pub fn slab_count(&self) -> usize {
        self.slab_starts.len()
    }

    /// Half-open cell range of one slab.
    pub fn slab_range(&self, slab: usize) -> Option<(usize, usize)> {
        let start = *self.slab_starts.get(slab)? as usize;
        let end = (start + self.slab_cells).min(self.cells.len());
        Some((start, end))
    }

    /// Greatest timestamp in one slab.
    pub fn slab_max_timestamp(&self, slab: usize) -> Option<u64> {
        self.slab_max_ts.get(slab).copied()
    }

    /// Append one temporal one-cell. Equal timestamps retain append order.
    pub fn append_temporal_1cell(
        &mut self,
        timestamp: u64,
        key: u64,
        value: f64,
    ) -> Result<(), TemporalError> {
        if let Some(previous) = self.last_timestamp() {
            if timestamp < previous {
                return Err(TemporalError::NonMonotonic { previous, attempted: timestamp });
            }
        }
        if self.cells.len() % self.slab_cells == 0 {
            self.slab_starts.push(self.cells.len() as u32);
            self.slab_max_ts.push(timestamp);
        } else if let Some(last) = self.slab_max_ts.last_mut() {
            *last = timestamp;
        }
        self.key_index.entry(key).or_default().push(self.cells.len());
        self.cells.push(TemporalCell::new(timestamp, key, value));
        Ok(())
    }

    /// LATEST ON: newest cell for `key` at or before `time`.
    ///
    /// The per-key index holds one position per version, in slab order. A
    /// binary search over those positions finds the latest version at or
    /// before `time`. Slab pruning alone would skip an older version of a
    /// key that lives in an early slab.
    pub fn latest_on(&self, key: u64, time: u64) -> Option<&TemporalCell> {
        let positions = self.key_index.get(&key)?;
        let valid = positions.partition_point(|&at| self.cells[at].timestamp <= time);
        if valid == 0 {
            None
        } else {
            Some(&self.cells[positions[valid - 1]])
        }
    }

    /// ASOF JOIN: newest left and right values for each key at or before `time`.
    pub fn asof_join(&self, other: &Self, time: u64) -> Vec<AsOfPair> {
        let mut pairs: Vec<AsOfPair> = Vec::new();
        for cell in self.cells.iter().chain(other.cells.iter()) {
            if pairs.iter().any(|pair| pair.key == cell.key) {
                continue;
            }
            pairs.push(AsOfPair {
                key: cell.key,
                left: self.latest_on(cell.key, time).copied(),
                right: other.latest_on(cell.key, time).copied(),
            });
        }
        pairs
    }

    /// SAMPLE BY: downsample the slabs into fixed time buckets.
    pub fn sample_by(&self, interval: u64, agg: SampleAgg) -> Result<Vec<Sample>, TemporalError> {
        if interval == 0 {
            return Err(TemporalError::ZeroInterval);
        }
        let mut samples: Vec<Sample> = Vec::new();
        for slab in 0..self.slab_count() {
            let Some((start, end)) = self.slab_range(slab) else {
                continue;
            };
            for cell in &self.cells[start..end] {
                let bucket = cell.timestamp / interval * interval;
                match samples.last_mut() {
                    Some(sample) if sample.bucket == bucket => {
                        sample.count += 1;
                        apply_agg(&mut sample.value, agg, cell.value, sample.count);
                    }
                    _ => {
                        let value = match agg {
                            SampleAgg::Count => 1.0,
                            _ => cell.value,
                        };
                        samples.push(Sample { bucket, value, count: 1u64 });
                    }
                }
            }
        }
        Ok(samples)
    }
}

/// Apply one aggregation to a running bucket value.
fn apply_agg(value: &mut f64, agg: SampleAgg, incoming: f64, count: u64) {
    match agg {
        SampleAgg::First => {}
        SampleAgg::Last => *value = incoming,
        SampleAgg::Min => *value = value.min(incoming),
        SampleAgg::Max => *value = value.max(incoming),
        SampleAgg::Sum => *value += incoming,
        SampleAgg::Count => *value = count as f64,
    }
}

/// Parse one real lineitem CSV row into a temporal one-cell.
///
/// The source columns are order key, part key, supplier key, quantity,
/// extended price, and flag. Order key is the time value; price is the value.
pub fn parse_lineitem_row(row: &str) -> Result<TemporalCell, TemporalError> {
    let fields: Vec<&str> = row.trim().split(',').collect();
    if fields.len() != 6 {
        return Err(TemporalError::MalformedRow("lineitem needs six fields"));
    }
    let order_key = fields[0]
        .parse::<u64>()
        .map_err(|_| TemporalError::MalformedRow("lineitem order key"))?;
    let price = fields[4]
        .parse::<f64>()
        .map_err(|_| TemporalError::MalformedRow("lineitem extended price"))?;
    Ok(TemporalCell::new(order_key, order_key, price))
}

/// Parse one real orders CSV row into a temporal one-cell.
///
/// The source columns are order key, customer key, order status, and total.
/// Order key is the time value; total is the value.
pub fn parse_orders_row(row: &str) -> Result<TemporalCell, TemporalError> {
    let fields: Vec<&str> = row.trim().split(',').collect();
    if fields.len() != 4 {
        return Err(TemporalError::MalformedRow("orders needs four fields"));
    }
    let order_key = fields[0]
        .parse::<u64>()
        .map_err(|_| TemporalError::MalformedRow("orders order key"))?;
    let total = fields[3]
        .parse::<f64>()
        .map_err(|_| TemporalError::MalformedRow("orders total"))?;
    Ok(TemporalCell::new(order_key, order_key, total))
}

impl Default for MonotonicTemporalStalk {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Real rows from results/trilateral_same_env_2026-11-29_18-07-30/data_clean.
    const LINEITEM: [&str; 6] = [
        "1,92,75,9.0,568.00,A",
        "2,189,80,46.0,50.00,A",
        "3,129,28,12.0,103.00,A",
        "4,173,66,4.0,82.00,A",
        "5,76,126,46.0,801.00,A",
        "6,313,6,47.0,233.00,A",
    ];
    const ORDERS: [&str; 6] = [
        "1,25,F,199418.00",
        "2,6,O,251375.00",
        "3,45,P,237896.00",
        "4,58,O,175817.00",
        "5,62,P,316461.00",
        "6,2,P,227183.00",
    ];

    fn lineitem_stalk() -> MonotonicTemporalStalk {
        let mut stalk = MonotonicTemporalStalk::with_slab_cells(2);
        for row in LINEITEM {
            let cell = parse_lineitem_row(row).expect("real lineitem row");
            stalk.append_temporal_1cell(cell.timestamp, cell.key, cell.value).expect("append");
        }
        stalk
    }

    fn orders_stalk() -> MonotonicTemporalStalk {
        let mut stalk = MonotonicTemporalStalk::with_slab_cells(2);
        for row in ORDERS {
            let cell = parse_orders_row(row).expect("real orders row");
            stalk.append_temporal_1cell(cell.timestamp, cell.key, cell.value).expect("append");
        }
        stalk
    }

    fn price_at(row: &str) -> f64 {
        row.split(',').nth(4).unwrap().parse::<f64>().unwrap()
    }

    fn total_at(row: &str) -> f64 {
        row.split(',').nth(3).unwrap().parse::<f64>().unwrap()
    }

    #[test]
    fn real_csv_rows_append_monotonically_into_slabs() {
        let stalk = lineitem_stalk();
        assert_eq!(stalk.len(), LINEITEM.len());
        assert_eq!(stalk.slab_count(), 3);
        assert_eq!(stalk.slab_range(0), Some((0usize, 2usize)));
        assert_eq!(stalk.slab_range(2), Some((4usize, 6usize)));
        assert_eq!(stalk.slab_max_timestamp(2), Some(6u64));
        assert_eq!(stalk.cells()[2].value, price_at(LINEITEM[2]));
    }

    #[test]
    fn a_backward_timestamp_reports_its_two_values() {
        let mut stalk = lineitem_stalk();
        assert_eq!(
            stalk.append_temporal_1cell(2u64, 2u64, 50.0),
            Err(TemporalError::NonMonotonic { previous: 6u64, attempted: 2u64 })
        );
        assert_eq!(stalk.len(), LINEITEM.len());
        assert_eq!(stalk.append_temporal_1cell(6u64, 6u64, 1.0), Ok(()));
    }

    #[test]
    fn latest_on_returns_the_real_price_at_or_before_the_time() {
        let stalk = lineitem_stalk();
        for (index, row) in LINEITEM.iter().enumerate() {
            let key = (index + 1) as u64;
            let got = stalk.latest_on(key, key).expect("cell");
            assert_eq!(got.value, price_at(row));
            // Each key has one version, so a time before its own key has none.
            assert!(stalk.latest_on(key, key - 1).is_none());
        }
        assert!(stalk.latest_on(99u64, 6u64).is_none());
    }

    #[test]
    fn latest_on_returns_the_newest_real_version_of_a_repeated_key() {
        let mut stalk = MonotonicTemporalStalk::with_slab_cells(2);
        for index in [0usize, 2usize, 4usize] {
            let cell = parse_lineitem_row(LINEITEM[index]).expect("real row");
            stalk
                .append_temporal_1cell(cell.timestamp, 1u64, cell.value)
                .expect("append");
        }
        assert_eq!(stalk.latest_on(1u64, 1u64).unwrap().value, price_at(LINEITEM[0]));
        assert_eq!(stalk.latest_on(1u64, 3u64).unwrap().value, price_at(LINEITEM[2]));
        assert_eq!(stalk.latest_on(1u64, 5u64).unwrap().value, price_at(LINEITEM[4]));
        assert_eq!(stalk.latest_on(1u64, 4u64).unwrap().value, price_at(LINEITEM[2]));
    }

    #[test]
    fn asof_join_pairs_real_lineitem_and_orders_rows() {
        let left = lineitem_stalk();
        let right = orders_stalk();
        let pairs = left.asof_join(&right, 4u64);
        assert_eq!(pairs.len(), LINEITEM.len());
        for (index, pair) in pairs.iter().enumerate() {
            assert_eq!(pair.key, (index + 1) as u64);
            if index < 4 {
                assert_eq!(pair.left.expect("left cell").value, price_at(LINEITEM[index]));
                assert_eq!(pair.right.expect("right cell").value, total_at(ORDERS[index]));
            } else {
                // Keys five and six arrive after time four on both sides.
                assert!(pair.left.is_none());
                assert!(pair.right.is_none());
            }
        }
    }

    #[test]
    fn sample_by_last_downsamples_over_one_cell_slabs() {
        let stalk = lineitem_stalk();
        let samples = stalk.sample_by(2u64, SampleAgg::Last).expect("sample");
        assert_eq!(samples.len(), 4);
        assert_eq!(samples[0].bucket, 0u64);
        assert_eq!(samples[0].value, price_at(LINEITEM[0]));
        assert_eq!(samples[1].bucket, 2u64);
        assert_eq!(samples[1].value, price_at(LINEITEM[2]));
        assert_eq!(samples[2].bucket, 4u64);
        assert_eq!(samples[2].value, price_at(LINEITEM[4]));
        assert_eq!(samples[3].bucket, 6u64);
        assert_eq!(samples[3].value, price_at(LINEITEM[5]));
        assert_eq!(samples[0].count, 1u64);
        assert_eq!(samples[1].count, 2u64);
        assert_eq!(samples[2].count, 2u64);
        assert_eq!(samples[3].count, 1u64);
        let counts = stalk.sample_by(2u64, SampleAgg::Count).expect("count");
        assert_eq!(counts[0].value, 1.0f64);
        assert_eq!(counts[1].value, 2.0f64);
        assert_eq!(stalk.sample_by(0u64, SampleAgg::Sum), Err(TemporalError::ZeroInterval));
    }

    #[test]
    fn malformed_rows_report_the_missing_field() {
        assert_eq!(
            parse_lineitem_row("1,92,75,9.0,568.00"),
            Err(TemporalError::MalformedRow("lineitem needs six fields"))
        );
        assert_eq!(
            parse_orders_row("1,25,F,not-a-number"),
            Err(TemporalError::MalformedRow("orders total"))
        );
    }
}
