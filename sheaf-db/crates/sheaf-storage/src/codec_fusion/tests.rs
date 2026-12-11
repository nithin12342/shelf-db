// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D3. Storage tests with real CSV rows.

#[cfg(test)]
mod tests {
    use crate::codec_fusion::*;

    // Real rows: results/trilateral_same_env_2026-11-29_18-07-30/data_clean.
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

    fn pack(values: &[u64], bits: u32, out: &mut Vec<u8>) {
        let mut acc: u128 = 0;
        let mut held = 0u32;
        for &value in values {
            acc |= ((value & ((1u128 << bits) - 1) as u64) as u128) << held;
            held += bits;
            while held >= 8 {
                out.push(acc as u8);
                acc >>= 8;
                held -= 8;
            }
        }
        if held > 0 {
            out.push(acc as u8);
        }
    }

    #[test]
    fn stored_bitpack_and_for_blocks_scan_real_order_keys() {
        let keys: Vec<u64> = ORDERS
            .iter()
            .map(|row| row.split(',').next().unwrap().parse::<u64>().unwrap())
            .collect();
        let deltas: Vec<u64> = keys.iter().map(|&key| key - keys[0]).collect();
        let mut packed = vec![0u8; 5];
        packed[0..4].copy_from_slice(&(keys.len() as u32).to_le_bytes());
        packed[4] = 3;
        pack(&keys, 3, &mut packed);
        let mut scan = FusionScan::new(ids::BITPACK, &packed).expect("bitpack");
        for expected in &keys {
            assert_eq!(scan.next_u64().expect("value"), Some(*expected));
        }

        let mut frame = vec![0u8; 14];
        frame[0] = 0;
        frame[1..5].copy_from_slice(&(keys.len() as u32).to_le_bytes());
        frame[5..13].copy_from_slice(&keys[0].to_le_bytes());
        frame[13] = 3;
        pack(&deltas, 3, &mut frame);
        let mut scan = FusionScan::new(ids::FOR, &frame).expect("frame");
        for expected in &keys {
            assert_eq!(scan.next_u64().expect("value"), Some(*expected));
        }
    }

    #[test]
    fn stored_alp_block_scans_real_csv_prices() {
        let prices: Vec<f32> = LINEITEM
            .iter()
            .map(|row| row.split(',').nth(4).unwrap().parse::<f32>().unwrap())
            .collect();
        let digits: Vec<u64> = prices
            .iter()
            .map(|&price| (price * 100.0).round() as u64)
            .collect();
        let base = *digits.iter().min().unwrap();
        let deltas: Vec<u64> = digits.iter().map(|&digit| digit - base).collect();
        let mut block = vec![0u8; 15];
        block[0..4].copy_from_slice(&(prices.len() as u32).to_le_bytes());
        block[4] = 1;
        block[5] = 2;
        block[6..14].copy_from_slice(&(base as i64).to_le_bytes());
        let maximum = *deltas.iter().max().unwrap();
        let bits = if maximum == 0 {
            0u32
        } else {
            64 - maximum.leading_zeros()
        };
        block[14] = bits as u8;
        pack(&deltas, bits, &mut block);
        let mut scan = FusionScan::new(ids::ALP, &block).expect("alp");
        assert!(std::ptr::eq(scan.borrowed_bytes().as_ptr(), block.as_ptr()));
        assert!(std::mem::size_of_val(&scan) <= 256usize);
        for expected in &prices {
            assert_eq!(scan.next_f32().expect("value"), Some(*expected));
        }
    }

    #[test]
    fn stored_fsst_and_rle_blocks_scan_real_csv_rows() {
        // One real suffix is the table symbol; every other byte escapes.
        let symbol = b",A";
        let mut block = vec![0u8; 5];
        block[0..4].copy_from_slice(&(LINEITEM.len() as u32).to_le_bytes());
        block[4] = 1;
        block.push(symbol.len() as u8);
        block.extend_from_slice(symbol);
        for row in LINEITEM {
            let bytes = row.as_bytes();
            let mut codes = Vec::new();
            let mut at = 0usize;
            while at < bytes.len() {
                if at + symbol.len() <= bytes.len() && &bytes[at..at + symbol.len()] == symbol {
                    codes.push(0u8);
                    at += symbol.len();
                } else {
                    codes.push(255u8);
                    codes.push(bytes[at]);
                    at += 1;
                }
            }
            block.extend_from_slice(&(codes.len() as u32).to_le_bytes());
            block.extend_from_slice(&codes);
        }
        let mut scan = FusionScan::new(ids::FSST, &block).expect("fsst");
        let mut scratch = vec![0u8; 64];
        for expected in &LINEITEM {
            let got = scan.next_bytes(&mut scratch).expect("value").expect("row");
            assert_eq!(got, expected.as_bytes());
        }

        let flags: Vec<&str> = LINEITEM
            .iter()
            .map(|row| row.split(',').nth(5).unwrap())
            .collect();
        let mut runs = vec![0u8; 9];
        runs[0] = 3;
        runs[1..5].copy_from_slice(&(flags.len() as u32).to_le_bytes());
        runs[5..9].copy_from_slice(&1u32.to_le_bytes());
        runs.extend_from_slice(&(flags.len() as u32).to_le_bytes());
        runs.extend_from_slice(&1u32.to_le_bytes());
        runs.extend_from_slice(flags[0].as_bytes());
        let mut scan = FusionScan::new(ids::RLE, &runs).expect("rle");
        for expected in &flags {
            let got = scan.next_bytes(&mut scratch).expect("value").expect("flag");
            assert_eq!(got, expected.as_bytes());
        }
    }

    #[test]
    fn bad_slabs_report_named_errors() {
        assert_eq!(
            FusionScan::new(200, &[]).err(),
            Some(FusionError::UnknownCodec(200))
        );
        let mut short = vec![0u8; 5];
        short[0..4].copy_from_slice(&1u32.to_le_bytes());
        short[4] = 4;
        let mut scan = FusionScan::new(ids::BITPACK, &short).expect("header");
        assert_eq!(
            scan.next_u64(),
            Err(FusionError::Corrupt("truncated packed block"))
        );
    }
}

