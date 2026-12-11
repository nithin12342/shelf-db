// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D3. Allocation-free scan over encoded blocks.

use super::errors::{ids, FusedError};

pub struct FusedScan<'a> {
    bytes: &'a [u8],
    codec_id: u8,
    count: usize,
    emitted: usize,
    pack: &'a [u8],
    bits: u32,
    bit_pos: usize,
    base_u: u64,
    base_i: i64,
    scale: f64,
    table: &'a [u8],
    strings_at: usize,
    run_tag: u8,
    runs_at: usize,
    run_index: usize,
    run_count: usize,
    run_remaining: usize,
    run_value: u64,
    run_bytes: &'a [u8],
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, FusedError> {
    let end = at.checked_add(4).ok_or(FusedError::Corrupt("u32 overflow"))?;
    let slice = bytes.get(at..end).ok_or(FusedError::Corrupt("truncated u32"))?;
    Ok(u32::from_le_bytes(slice.try_into().unwrap()))
}

fn i64_at(bytes: &[u8], at: usize) -> Result<i64, FusedError> {
    let end = at.checked_add(8).ok_or(FusedError::Corrupt("i64 overflow"))?;
    let slice = bytes.get(at..end).ok_or(FusedError::Corrupt("truncated i64"))?;
    Ok(i64::from_le_bytes(slice.try_into().unwrap()))
}

impl<'a> FusedScan<'a> {
    /// Build a scanner over an encoded block. No value buffer is allocated.
    pub fn new(codec_id: u8, bytes: &'a [u8]) -> Result<Self, FusedError> {
        let mut scan = Self {
            bytes,
            codec_id,
            count: 0,
            emitted: 0,
            pack: &[],
            bits: 0,
            bit_pos: 0,
            base_u: 0,
            base_i: 0,
            scale: 1.0,
            table: &[],
            strings_at: 0,
            run_tag: 0,
            runs_at: 0,
            run_index: 0,
            run_count: 0,
            run_remaining: 0,
            run_value: 0,
            run_bytes: &[],
        };
        match codec_id {
            ids::BITPACK => {
                scan.count = u32_at(bytes, 0)? as usize;
                scan.bits = *bytes.get(4).ok_or(FusedError::Corrupt("truncated bit width"))? as u32;
                if scan.bits > 64 {
                    return Err(FusedError::Corrupt("bit width above 64"));
                }
                scan.pack = bytes.get(5..).ok_or(FusedError::Corrupt("truncated bitpack"))?;
            }
            ids::FOR => {
                scan.run_tag = *bytes.first().ok_or(FusedError::Corrupt("truncated frame tag"))?;
                if scan.run_tag > 1 {
                    return Err(FusedError::Corrupt("bad frame tag"));
                }
                scan.count = u32_at(bytes, 1)? as usize;
                scan.base_i = i64_at(bytes, 5)?;
                scan.base_u = scan.base_i as u64;
                scan.bits = *bytes.get(13).ok_or(FusedError::Corrupt("truncated bit width"))? as u32;
                if scan.bits > 64 {
                    return Err(FusedError::Corrupt("bit width above 64"));
                }
                scan.pack = bytes.get(14..).ok_or(FusedError::Corrupt("truncated frame"))?;
            }
            ids::ALP => {
                scan.count = u32_at(bytes, 0)? as usize;
                let factor = *bytes.get(4).ok_or(FusedError::Corrupt("truncated alp scale"))?;
                let exponent = *bytes.get(5).ok_or(FusedError::Corrupt("truncated alp scale"))?;
                if factor == 0 || exponent > 10 {
                    return Err(FusedError::Corrupt("bad alp scale"));
                }
                scan.base_i = i64_at(bytes, 6)?;
                scan.bits = *bytes.get(14).ok_or(FusedError::Corrupt("truncated bit width"))? as u32;
                if scan.bits > 64 {
                    return Err(FusedError::Corrupt("bit width above 64"));
                }
                scan.scale = factor as f64 * 10f64.powi(exponent as i32);
                scan.pack = bytes.get(15..).ok_or(FusedError::Corrupt("truncated alp block"))?;
            }
            ids::FSST => {
                scan.count = u32_at(bytes, 0)? as usize;
                let symbols = *bytes.get(4).ok_or(FusedError::Corrupt("truncated fsst table"))? as usize;
                let mut at = 5usize;
                for _ in 0..symbols {
                    let len = *bytes.get(at).ok_or(FusedError::Corrupt("truncated fsst symbol"))? as usize;
                    at = at
                        .checked_add(1 + len)
                        .ok_or(FusedError::Corrupt("fsst table overflow"))?;
                    if at > bytes.len() {
                        return Err(FusedError::Corrupt("truncated fsst symbol"));
                    }
                }
                scan.table = bytes.get(4..at).unwrap_or(&[]);
                scan.strings_at = at;
            }
            ids::RLE => {
                scan.run_tag = *bytes.first().ok_or(FusedError::Corrupt("truncated rle tag"))?;
                if scan.run_tag > 3 {
                    return Err(FusedError::Corrupt("bad rle type tag"));
                }
                scan.count = u32_at(bytes, 1)? as usize;
                scan.run_count = u32_at(bytes, 5)? as usize;
                scan.runs_at = 9usize;
                if bytes.len() < scan.runs_at {
                    return Err(FusedError::Corrupt("truncated rle header"));
                }
            }
            other => return Err(FusedError::UnknownCodec(other)),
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

    /// Number of values not yet emitted.
    pub fn remaining(&self) -> usize {
        self.count - self.emitted
    }

    /// The borrowed encoded bytes. The pointer is the caller's buffer.
    pub fn borrowed_bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// The codec id that this scanner reads.
    pub fn codec_id(&self) -> u8 {
        self.codec_id
    }

    /// Read the next `bits` bits from the packed slice at `bit_pos`.
    fn read_bits(&mut self) -> Result<u64, FusedError> {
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
                .ok_or(FusedError::Corrupt("truncated packed block"))?;
            let shifted = byte >> offset;
            let take = (8 - offset) as u32;
            let take = take.min(self.bits - held);
            let mask = if take == 8 { 0xffu8 } else { (1u8 << take) - 1 };
            value |= ((shifted & mask) as u64) << held;
            self.bit_pos += take as usize;
            held += take;
        }
        Ok(value)
    }

    /// Load the next RLE run. Call only when `run_remaining` is zero.
    fn next_run(&mut self) -> Result<(), FusedError> {
        if self.run_index >= self.run_count {
            return Err(FusedError::Corrupt("rle runs end before the count"));
        }
        let mut at = self.runs_at + self.run_index * 12;
        let length = u32_at(self.bytes, at)? as usize;
        at += 4;
        if length == 0 || self.emitted + length > self.count {
            return Err(FusedError::Corrupt("bad rle run length"));
        }
        self.run_bytes = &[];
        match self.run_tag {
            0 => {
                self.run_value = u64::from_le_bytes(
                    self.bytes
                        .get(at..at + 8)
                        .ok_or(FusedError::Corrupt("truncated rle u64 value"))?
                        .try_into()
                        .unwrap(),
                );
            }
            1 => {
                self.run_value = i64::from_le_bytes(
                    self.bytes
                        .get(at..at + 8)
                        .ok_or(FusedError::Corrupt("truncated rle i64 value"))?
                        .try_into()
                        .unwrap(),
                ) as u64;
            }
            2 => {
                self.run_value = u32_at(self.bytes, at)? as u64;
            }
            3 => {
                let value_len = u32_at(self.bytes, at)? as usize;
                at += 4;
                let end = at
                    .checked_add(value_len)
                    .ok_or(FusedError::Corrupt("rle string length overflow"))?;
                self.run_bytes = self
                    .bytes
                    .get(at..end)
                    .ok_or(FusedError::Corrupt("truncated rle string value"))?;
            }
            _ => return Err(FusedError::Corrupt("bad rle type tag")),
        }
        self.run_index += 1;
        self.run_remaining = length;
        Ok(())
    }

    /// Yield the next u64, or `None` at the end of the block.
    pub fn next_u64(&mut self) -> Result<Option<u64>, FusedError> {
        if self.emitted >= self.count {
            return Ok(None);
        }
        let value = match self.codec_id {
            ids::BITPACK => self.read_bits()?,
            ids::FOR => {
                let delta = self.read_bits()?;
                if self.run_tag == 0 {
                    self.base_u.wrapping_add(delta)
                } else {
                    (self.base_i as i128 + delta as i128) as u64
                }
            }
            ids::RLE => {
                if self.run_remaining == 0 {
                    self.next_run()?;
                }
                self.run_remaining -= 1;
                match self.run_tag {
                    0 => self.run_value,
                    1 | 2 => return Err(FusedError::WrongType("i64 or f32 as u64")),
                    _ => return Err(FusedError::WrongType("bytes as u64")),
                }
            }
            ids::ALP => return Err(FusedError::WrongType("f32 as u64")),
            ids::FSST => return Err(FusedError::WrongType("bytes as u64")),
            other => return Err(FusedError::UnknownCodec(other)),
        };
        self.emitted += 1;
        Ok(Some(value))
    }

    /// Yield the next i64, or `None` at the end of the block.
    pub fn next_i64(&mut self) -> Result<Option<i64>, FusedError> {
        if self.emitted >= self.count {
            return Ok(None);
        }
        if self.codec_id == ids::FOR && self.run_tag == 0 {
            return Err(FusedError::WrongType("u64 as i64"));
        }
        if self.codec_id == ids::RLE && self.run_tag == 0 {
            return Err(FusedError::WrongType("u64 as i64"));
        }
        let value = self.next_u64()?;
        Ok(value.map(|bits| bits as i64))
    }

    /// Yield the next f32, or `None` at the end of the block.
    pub fn next_f32(&mut self) -> Result<Option<f32>, FusedError> {
        if self.emitted >= self.count {
            return Ok(None);
        }
        let value = match self.codec_id {
            ids::ALP => {
                let delta = self.read_bits()?;
                let digits = self.base_i as i128 + delta as i128;
                (digits as f64 / self.scale) as f32
            }
            ids::RLE => {
                if self.run_tag != 2 {
                    return Err(FusedError::WrongType("non-f32 run as f32"));
                }
                if self.run_remaining == 0 {
                    self.next_run()?;
                }
                self.run_remaining -= 1;
                f32::from_bits(self.run_value as u32)
            }
            _ => return Err(FusedError::WrongType("non-f32 codec as f32")),
        };
        self.emitted += 1;
        Ok(Some(value))
    }

    /// Yield the next byte string into caller scratch, or `None` at the end.
    ///
    /// The scratch buffer belongs to the caller. This scan never allocates a
    /// decompression buffer of its own.
    pub fn next_bytes<'b>(
        &mut self,
        scratch: &'b mut [u8],
    ) -> Result<Option<&'b [u8]>, FusedError> {
        if self.emitted >= self.count {
            return Ok(None);
        }
        let written = match self.codec_id {
            ids::FSST => {
                let at = self.strings_at;
                let code_len = u32_at(self.bytes, at)? as usize;
                let codes_at = at + 4;
                let codes_end = codes_at
                    .checked_add(code_len)
                    .ok_or(FusedError::Corrupt("fsst code length overflow"))?;
                let codes = self
                    .bytes
                    .get(codes_at..codes_end)
                    .ok_or(FusedError::Corrupt("truncated fsst codes"))?;
                self.strings_at = codes_end;
                decode_fsst_into(self.table, codes, scratch)?
            }
            ids::RLE => {
                if self.run_tag != 3 {
                    return Err(FusedError::WrongType("non-bytes run as bytes"));
                }
                if self.run_remaining == 0 {
                    self.next_run()?;
                }
                self.run_remaining -= 1;
                let value = self.run_bytes;
                if value.len() > scratch.len() {
                    return Err(FusedError::NeedsLargerScratch(value.len()));
                }
                scratch[..value.len()].copy_from_slice(value);
                value.len()
            }
            _ => return Err(FusedError::WrongType("non-string codec as bytes")),
        };
        self.emitted += 1;
        Ok(Some(&scratch[..written]))
    }

}

/// Read one borrowed FSST symbol from the serialized table.
fn fsst_symbol(table: &[u8], code: u8) -> Result<&[u8], FusedError> {
    let count = *table.first().ok_or(FusedError::Corrupt("missing fsst table"))? as usize;
    if code as usize >= count {
        return Err(FusedError::Corrupt("fsst code outside the table"));
    }
    let mut at = 1usize;
    for index in 0..count {
        let len = *table.get(at).ok_or(FusedError::Corrupt("truncated fsst symbol"))? as usize;
        at += 1;
        let end = at
            .checked_add(len)
            .ok_or(FusedError::Corrupt("fsst symbol overflow"))?;
        let bytes = table
            .get(at..end)
            .ok_or(FusedError::Corrupt("truncated fsst symbol"))?;
        if index == code as usize {
            return Ok(bytes);
        }
        at = end;
    }
    Err(FusedError::Corrupt("fsst code outside the table"))
}

/// Expand FSST codes into caller scratch. Escape code 255 copies one byte.
fn decode_fsst_into(
    table: &[u8],
    codes: &[u8],
    scratch: &mut [u8],
) -> Result<usize, FusedError> {
    let mut written = 0usize;
    let mut at = 0usize;
    while at < codes.len() {
        let code = codes[at];
        if code == 255u8 {
            let byte = *codes
                .get(at + 1)
                .ok_or(FusedError::Corrupt("dangling fsst escape"))?;
            let end = written
                .checked_add(1)
                .ok_or(FusedError::Corrupt("fsst output overflow"))?;
            if end > scratch.len() {
                return Err(FusedError::NeedsLargerScratch(end));
            }
            scratch[written] = byte;
            written = end;
            at += 2;
        } else {
            let symbol = fsst_symbol(table, code)?;
            let end = written
                .checked_add(symbol.len())
                .ok_or(FusedError::Corrupt("fsst output overflow"))?;
            if end > scratch.len() {
                return Err(FusedError::NeedsLargerScratch(end));
            }
            scratch[written..end].copy_from_slice(symbol);
            written = end;
            at += 1;
        }
    }
    Ok(written)
}

