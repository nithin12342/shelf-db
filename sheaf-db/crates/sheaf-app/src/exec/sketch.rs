// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/sketch.rs - HyperLogLog cardinality, bitmap cohort intersection,
// Bloom filter, count-min sketch, and cuckoo-style membership for G07, G39,
// and G40. Every hash is FNV-1a 64-bit over the key bytes.

/// FNV-1a 64-bit hash.
pub fn fnv1a(bytes: &[u8], seed: u64) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64 ^ seed;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// HyperLogLog sketch with `2^precision` registers (precision 4..=16).
#[derive(Clone, Debug, PartialEq)]
pub struct HyperLogLog {
    registers: Vec<u8>,
}

impl HyperLogLog {
    pub fn new(precision: u8) -> Result<Self, String> {
        if !(4..=16).contains(&precision) {
            return Err(format!("HyperLogLog precision must be 4..16, got {precision}"));
        }
        Ok(Self { registers: vec![0; 1usize << precision] })
    }

    pub fn add(&mut self, key: &[u8]) {
        let mut hash = fnv1a(key, 0);
        // SplitMix64 finalizer spreads weak short-key FNV bits across all bits.
        hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        hash ^= hash >> 31;
        let precision = self.registers.len().trailing_zeros() as u8;
        let index = (hash >> (64 - precision)) as usize;
        let remaining = (hash << precision) | (1u64 << (precision - 1));
        let rank = (remaining.leading_zeros() + 1).min(51) as u8;
        if rank > self.registers[index] {
            self.registers[index] = rank;
        }
    }

    /// Standard bias-corrected estimate over the register set.
    pub fn estimate(&self) -> u64 {
        let m = self.registers.len() as f64;
        let alpha = match self.registers.len() {
            16 => 0.673,
            32 => 0.697,
            64 => 0.709,
            _ => 0.7213 / (1.0 + 1.079 / m),
        };
        let sum: f64 = self.registers.iter().map(|r| 2f64.powi(-(*r as i32))).sum();
        let raw = alpha * m * m / sum;
        let zeros = self.registers.iter().filter(|r| **r == 0).count();
        if raw <= 2.5 * m && zeros > 0 {
            (m * (m / zeros as f64).ln()).round().max(0.0) as u64
        } else {
            raw.round().max(0.0) as u64
        }
    }

    pub fn registers(&self) -> &[u8] {
        &self.registers
    }

    pub fn from_registers(registers: Vec<u8>) -> Result<Self, String> {
        if registers.is_empty() || !registers.len().is_power_of_two() {
            return Err("HyperLogLog register count must be a power of two".into());
        }
        Ok(Self { registers })
    }
}

/// Bitmap cohort intersection count (G39).
pub fn bitmap_intersect_count(sets: &[Vec<u64>]) -> usize {
    let Some(first) = sets.first() else { return 0 };
    let mut result: Vec<u64> = first.clone();
    result.sort_unstable();
    result.dedup();
    for set in &sets[1..] {
        if set.len() <= 10_000 && set.iter().any(|v| *v > 1_000_000) {
            // Large identifiers fall back to a hash set comparison.
            let other: std::collections::HashSet<u64> = set.iter().copied().collect();
            result.retain(|value| other.contains(value));
        } else {
            result.retain(|value| set.contains(value));
        }
    }
    result.len()
}

/// Bloom filter membership state (G40).
#[derive(Clone, Debug, PartialEq)]
pub struct BloomFilter {
    bits: Vec<u8>,
    hashes: u8,
}

impl BloomFilter {
    pub fn new(bit_count: usize, hashes: u8) -> Result<Self, String> {
        if bit_count == 0 || hashes == 0 {
            return Err("Bloom filter needs positive bit count and hash count".into());
        }
        Ok(Self { bits: vec![0; bit_count.div_ceil(8)], hashes })
    }

    pub fn insert(&mut self, key: &[u8]) {
        let bit_count = self.bits.len() * 8;
        for round in 0..self.hashes as u64 {
            let hash = fnv1a(key, round);
            let bit = (hash % bit_count as u64) as usize;
            self.bits[bit / 8] |= 1 << (bit % 8);
        }
    }

    pub fn might_contain(&self, key: &[u8]) -> bool {
        let bit_count = self.bits.len() * 8;
        (0..self.hashes as u64).all(|round| {
            let bit = (fnv1a(key, round) % bit_count as u64) as usize;
            self.bits[bit / 8] & (1 << (bit % 8)) != 0
        })
    }

    pub fn bits(&self) -> &[u8] {
        &self.bits
    }
}

/// Count-min sketch state (G40).
#[derive(Clone, Debug, PartialEq)]
pub struct CountMinSketch {
    width: usize,
    depth: usize,
    counters: Vec<u64>,
}

impl CountMinSketch {
    pub fn new(width: usize, depth: usize) -> Result<Self, String> {
        if width == 0 || depth == 0 {
            return Err("count-min sketch needs positive width and depth".into());
        }
        Ok(Self { width, depth, counters: vec![0; width * depth] })
    }

    pub fn add(&mut self, key: &[u8], amount: u64) {
        for row in 0..self.depth {
            let column = (fnv1a(key, row as u64) % self.width as u64) as usize;
            self.counters[row * self.width + column] =
                self.counters[row * self.width + column].saturating_add(amount);
        }
    }

    pub fn estimate(&self, key: &[u8]) -> u64 {
        (0..self.depth)
            .map(|row| {
                let column = (fnv1a(key, row as u64) % self.width as u64) as usize;
                self.counters[row * self.width + column]
            })
            .min()
            .unwrap_or(0)
    }

    pub fn counters(&self) -> &[u64] {
        &self.counters
    }
}

/// Cuckoo-style membership table with two candidate buckets per key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CuckooFilter {
    buckets: Vec<Vec<u64>>,
    bucket_size: usize,
}

impl CuckooFilter {
    pub fn new(bucket_count: usize, bucket_size: usize) -> Result<Self, String> {
        if bucket_count == 0 || bucket_size == 0 {
            return Err("cuckoo filter needs positive bucket count and size".into());
        }
        Ok(Self { buckets: vec![Vec::new(); bucket_count], bucket_size })
    }

    fn fingerprint(key: &[u8]) -> u64 {
        fnv1a(key, 0x9e37_79b9) | 1
    }

    pub fn insert(&mut self, key: &[u8]) -> Result<(), String> {
        let fp = Self::fingerprint(key);
        let len = self.buckets.len() as u64;
        let first = (fnv1a(key, 1) % len) as usize;
        let second = ((first as u64 ^ (fp % len)) % len) as usize;
        for index in [first, second] {
            if self.buckets[index].len() < self.bucket_size {
                self.buckets[index].push(fp);
                return Ok(());
            }
        }
        Err("cuckoo filter is full for this insertion".into())
    }

    pub fn contains(&self, key: &[u8]) -> bool {
        let fp = Self::fingerprint(key);
        let len = self.buckets.len() as u64;
        let first = (fnv1a(key, 1) % len) as usize;
        let second = ((first as u64 ^ (fp % len)) % len) as usize;
        self.buckets[first].contains(&fp) || self.buckets[second].contains(&fp)
    }
}
