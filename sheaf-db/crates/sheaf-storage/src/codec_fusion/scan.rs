// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D3. Storage-side allocation-free block scan.

use super::errors::{ids, FusionError};

/// A zero-copy scan over one stored column block.
pub struct FusionScan<'a> {
    bytes: &'a [u8],
    id: u8,
    count: usize,
    emitted: usize,
    pack: &'a [u8],
    bits: u32,
    bit_pos: usize,
    base: u64,
    signed_base: i64,
    scale: f64,
    table: &'a [u8],
    strings_at: usize,
    tag: u8,
    runs_at: usize,
    run_index: usize,
    run_count: usize,
    run_remaining: usize,
    run_value: u64,
    run_bytes: &'a [u8],
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, FusionError> {
    let end = at.checked_add(4).ok_or(FusionError::Corrupt("u32 overflow"))?;
    let slice = bytes.get(at..end).ok_or(FusionError::Corrupt("truncated u32"))?;
    Ok(u32::from_le_bytes(slice.try_into().unwrap()))
}

fn i64_at(bytes: &[u8], at: usize) -> Result<i64, FusionError> {
    let end = at.checked_add(8).ok_or(FusionError::Corrupt("i64 overflow"))?;
    let slice = bytes.get(at..end).ok_or(FusionError::Corrupt("truncated i64"))?;
    Ok(i64::from_le_bytes(slice.try_into().unwrap()))
}

impl<'a> FusionScan<'a> {
    /// Bind a scanner to stored bytes. The block is not copied.
    pub fn new(id: u8, bytes: &'a [u8]) -> Result<Self, FusionError> {
        let mut scan = Self {
            bytes,
            id,
            count: 0,
            emitted: 0,
            pack: &[],
            bits: 0,
            bit_pos: 0,
            base: 0,
            signed_base: 0,
            scale: 1.0,
            table: &[],
            strings_at: 0,
            tag: 0,
            runs_at: 0,
            run_index: 0,
            run_count: 0,
            run_remaining: 0,
            run_value: 0,
            run_bytes: &[],
        };
        match id {
            ids::BITPACK => {
                scan.count = u32_at(bytes, 0)? as usize;
                scan.bits = *bytes.get(4).ok_or(FusionError::Corrupt("truncated width"))? as u32;
                if scan.bits > 64 {
                    return Err(FusionError::Corrupt("width above 64"));
                }
                scan.pack = bytes.get(5..).ok_or(FusionError::Corrupt("truncated block"))?;
            }
            ids::FOR => {
                scan.tag = *bytes.first().ok_or(FusionError::Corrupt("truncated tag"))?;
                if scan.tag > 1 {
                    return Err(FusionError::Corrupt("bad frame tag"));
                }
                scan.count = u32_at(bytes, 1)? as usize;
                scan.signed_base = i64_at(bytes, 5)?;
                scan.base = scan.signed_base as u64;
                scan.bits = *bytes.get(13).ok_or(FusionError::Corrupt("truncated width"))? as u32;
                if scan.bits > 64 {
                    return Err(FusionError::Corrupt("width above 64"));
                }
                scan.pack = bytes.get(14..).ok_or(FusionError::Corrupt("truncated frame"))?;
            }
            ids::ALP => {
                scan.count = u32_at(bytes, 0)? as usize;
                let factor = *bytes.get(4).ok_or(FusionError::Corrupt("truncated scale"))?;
                let exponent = *bytes.get(5).ok_or(FusionError::Corrupt("truncated scale"))?;
                if factor == 0 || exponent > 10 {
                    return Err(FusionError::Corrupt("bad alp scale"));
                }
                scan.signed_base = i64_at(bytes, 6)?;
                scan.bits = *bytes.get(14).ok_or(FusionError::Corrupt("truncated width"))? as u32;
                if scan.bits > 64 {
                    return Err(FusionError::Corrupt("width above 64"));
                }
                scan.scale = factor as f64 * 10f64.powi(exponent as i32);
                scan.pack = bytes.get(15..).ok_or(FusionError::Corrupt("truncated alp"))?;
            }
            ids::FSST => {
                scan.count = u32_at(bytes, 0)? as usize;
                let symbols = *bytes.get(4).ok_or(FusionError::Corrupt("truncated table"))? as usize;
                let mut at = 5usize;
                for _ in 0..symbols {
                    let len = *bytes.get(at).ok_or(FusionError::Corrupt("truncated symbol"))? as usize;
                    at = at
                        .checked_add(1 + len)
                        .ok_or(FusionError::Corrupt("table overflow"))?;
                    if at > bytes.len() {
                        return Err(FusionError::Corrupt("truncated symbol"));
                    }
                }
                scan.table = bytes.get(4..at).unwrap_or(&[]);
                scan.strings_at = at;
            }
            ids::RLE => {
                scan.tag = *bytes.first().ok_or(FusionError::Corrupt("truncated rle tag"))?;
                if scan.tag > 3 {
                    return Err(FusionError::Corrupt("bad rle tag"));
                }
                scan.count = u32_at(bytes, 1)? as usize;
                scan.run_count = u32_at(bytes, 5)? as usize;
                scan.runs_at = 9usize;
                if bytes.len() < scan.runs_at {
                    return Err(FusionError::Corrupt("truncated rle header"));
                }
            }
            other => return Err(FusionError::UnknownCodec(other)),
        }
        Ok(scan)
    }

    /// Number of values in the block.
    pub fn len(&self) -> usize {
        self.count
    }

    /// True when the block holds no value.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Values not yet emitted.
    pub fn remaining(&self) -> usize {
        self.count - self.emitted
    }

    /// The borrowed slab bytes. The pointer is the caller's buffer.
    pub fn borrowed_bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// The codec id that this scanner reads.
    pub fn codec_id(&self) -> u8 {
        self.id
    }

    /// Read `bits` bits from the packed slice without an output buffer.
    fn read_bits(&mut self) -> Result<u64, FusionError> {
        if self.bits == 0 {
            return Ok(0);
        }
        let mut value = 0u64;
        let mut held = 0u32;
        while held < self.bits {
            let index = self.bit_pos / 8;
            let offset = self.bit_pos % 8;
            let byte = *self
                .pack
                .get(index)
                .ok_or(FusionError::Corrupt("truncated packed block"))?;
            let take = ((8 - offset) as u32).min(self.bits - held);
            let mask = if take == 8 { 0xffu8 } else { (1u8 << take) - 1 };
            value |= (((byte >> offset) & mask) as u64) << held;
            self.bit_pos += take as usize;
            held += take;
        }
        Ok(value)
    }

    /// Load the next run for an RLE block.
    fn next_run(&mut self) -> Result<(), FusionError> {
        if self.run_index >= self.run_count {
            return Err(FusionError::Corrupt("runs end before the count"));
        }
        let mut at = self.runs_at + self.run_index * 12;
        let length = u32_at(self.bytes, at)? as usize;
        at += 4;
        if length == 0 || self.emitted + length > self.count {
            return Err(FusionError::Corrupt("bad run length"));
        }
        self.run_bytes = &[];
        match self.tag {
            0 | 1 => {
                let slice = self
                    .bytes
                    .get(at..at + 8)
                    .ok_or(FusionError::Corrupt("truncated run value"))?;
                self.run_value = u64::from_le_bytes(slice.try_into().unwrap());
            }
            2 => self.run_value = u32_at(self.bytes, at)? as u64,
            3 => {
                let value_len = u32_at(self.bytes, at)? as usize;
                at += 4;
                let end = at
                    .checked_add(value_len)
                    .ok_or(FusionError::Corrupt("string length overflow"))?;
                self.run_bytes = self
                    .bytes
                    .get(at..end)
                    .ok_or(FusionError::Corrupt("truncated string value"))?;
            }
            _ => return Err(FusionError::Corrupt("bad rle tag")),
        }
        self.run_index += 1;
        self.run_remaining = length;
        Ok(())
    }

    /// Yield the next u64, or `None` at the end of the block.
    pub fn next_u64(&mut self) -> Result<Option<u64>, FusionError> {
        if self.emitted >= self.count {
            return Ok(None);
        }
        let value = match self.id {
            ids::BITPACK => self.read_bits()?,
            ids::FOR => {
                let delta = self.read_bits()?;
                if self.tag == 0 {
                    self.base.wrapping_add(delta)
                } else {
                    (self.signed_base as i128 + delta as i128) as u64
                }
            }
            ids::RLE => {
                if self.run_remaining == 0 {
                    self.next_run()?;
                }
                self.run_remaining -= 1;
                match self.tag {
                    0 => self.run_value,
                    1 | 2 => return Err(FusionError::WrongType("i64 or f32 as u64")),
                    _ => return Err(FusionError::WrongType("bytes as u64")),
                }
            }
            ids::ALP => return Err(FusionError::WrongType("f32 as u64")),
            ids::FSST => return Err(FusionError::WrongType("bytes as u64")),
            other => return Err(FusionError::UnknownCodec(other)),
        };
        self.emitted += 1;
        Ok(Some(value))
    }

    /// Yield the next i64, or `None` at the end of the block.
    pub fn next_i64(&mut self) -> Result<Option<i64>, FusionError> {
        if self.emitted >= self.count {
            return Ok(None);
        }
        if self.id == ids::FOR && self.tag == 0 {
            return Err(FusionError::WrongType("u64 as i64"));
        }
        if self.id == ids::RLE && self.tag == 0 {
            return Err(FusionError::WrongType("u64 as i64"));
        }
        Ok(self.next_u64()?.map(|bits| bits as i64))
    }

    /// Yield the next f32, or `None` at the end of the block.
    pub fn next_f32(&mut self) -> Result<Option<f32>, FusionError> {
        if self.emitted >= self.count {
            return Ok(None);
        }
        let value = match self.id {
            ids::ALP => {
                let delta = self.read_bits()?;
                let digits = self.signed_base as i128 + delta as i128;
                (digits as f64 / self.scale) as f32
            }
            ids::RLE => {
                if self.tag != 2 {
                    return Err(FusionError::WrongType("non-f32 run as f32"));
                }
                if self.run_remaining == 0 {
                    self.next_run()?;
                }
                self.run_remaining -= 1;
                f32::from_bits(self.run_value as u32)
            }
            _ => return Err(FusionError::WrongType("non-f32 codec as f32")),
        };
        self.emitted += 1;
        Ok(Some(value))
    }

    /// Yield the next string into caller scratch. No buffer is allocated here.
    pub fn next_bytes<'b>(
        &mut self,
        scratch: &'b mut [u8],
    ) -> Result<Option<&'b [u8]>, FusionError> {
        if self.emitted >= self.count {
            return Ok(None);
        }
        let written = match self.id {
            ids::FSST => {
                let at = self.strings_at;
                let code_len = u32_at(self.bytes, at)? as usize;
                let codes_at = at + 4;
                let codes_end = codes_at
                    .checked_add(code_len)
                    .ok_or(FusionError::Corrupt("code length overflow"))?;
                let codes = self
                    .bytes
                    .get(codes_at..codes_end)
                    .ok_or(FusionError::Corrupt("truncated codes"))?;
                self.strings_at = codes_end;
                fsst_into(self.table, codes, scratch)?
            }
            ids::RLE => {
                if self.tag != 3 {
                    return Err(FusionError::WrongType("non-bytes run as bytes"));
                }
                if self.run_remaining == 0 {
                    self.next_run()?;
                }
                self.run_remaining -= 1;
                let value = self.run_bytes;
                if value.len() > scratch.len() {
                    return Err(FusionError::NeedsLargerScratch(value.len()));
                }
                scratch[..value.len()].copy_from_slice(value);
                value.len()
            }
            _ => return Err(FusionError::WrongType("non-string codec as bytes")),
        };
        self.emitted += 1;
        Ok(Some(&scratch[..written]))
    }
}

/// Read one borrowed symbol from a serialized FSST table.
fn fsst_symbol(table: &[u8], code: u8) -> Result<&[u8], FusionError> {
    let count = *table.first().ok_or(FusionError::Corrupt("missing table"))? as usize;
    if code as usize >= count {
        return Err(FusionError::Corrupt("code outside the table"));
    }
    let mut at = 1usize;
    for index in 0..count {
        let len = *table.get(at).ok_or(FusionError::Corrupt("truncated symbol"))? as usize;
        at += 1;
        let end = at
            .checked_add(len)
            .ok_or(FusionError::Corrupt("symbol overflow"))?;
        let bytes = table
            .get(at..end)
            .ok_or(FusionError::Corrupt("truncated symbol"))?;
        if index == code as usize {
            return Ok(bytes);
        }
        at = end;
    }
    Err(FusionError::Corrupt("code outside the table"))
}

/// Expand FSST codes into caller scratch. Escape code 255 copies one byte.
fn fsst_into(table: &[u8], codes: &[u8], scratch: &mut [u8]) -> Result<usize, FusionError> {
    let mut written = 0usize;
    let mut at = 0usize;
    while at < codes.len() {
        let code = codes[at];
        if code == 255u8 {
            let byte = *codes
                .get(at + 1)
                .ok_or(FusionError::Corrupt("dangling escape"))?;
            let end = written
                .checked_add(1)
                .ok_or(FusionError::Corrupt("output overflow"))?;
            if end > scratch.len() {
                return Err(FusionError::NeedsLargerScratch(end));
            }
            scratch[written] = byte;
            written = end;
            at += 2;
        } else {
            let symbol = fsst_symbol(table, code)?;
            let end = written
                .checked_add(symbol.len())
                .ok_or(FusionError::Corrupt("output overflow"))?;
            if end > scratch.len() {
                return Err(FusionError::NeedsLargerScratch(end));
            }
            scratch[written..end].copy_from_slice(symbol);
            written = end;
            at += 1;
        }
    }
    Ok(written)
}

