// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D3. Tests with real CSV rows.

#[cfg(test)]
mod tests {
    use crate::fused::*;
    use crate::alp::AlpCodec;
    use crate::bitpack::BitPackCodec;
    use crate::for_::FrameOfReferenceCodec;
    use crate::fsst::FsstCodec;
    use crate::rle::RunLengthCodec;
    use crate::select::select;
    use crate::traits::{ColumnCodec, ColumnData};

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

    #[test]
    fn alp_scan_yields_real_csv_prices_without_a_buffer() {
        let prices: Vec<f32> = LINEITEM
            .iter()
            .map(|row| row.split(',').nth(4).unwrap().parse::<f32>().unwrap())
            .collect();
        let choice = select(&ColumnData::F32(&prices)).expect("select");
        let mut scan = FusedScan::new(choice.codec_id, &choice.encoded).expect("scan");
        assert_eq!(choice.codec_name, "alp");
        assert!(std::ptr::eq(scan.borrowed_bytes().as_ptr(), choice.encoded.as_ptr()));
        assert!(std::mem::size_of_val(&scan) <= 256usize);
        assert_eq!(scan.len(), prices.len());
        for expected in &prices {
            assert_eq!(scan.next_f32().expect("value"), Some(*expected));
        }
        assert_eq!(scan.remaining(), 0usize);
        assert_eq!(scan.next_f32().expect("end"), None);
    }

    #[test]
    fn for_and_bitpack_scan_real_order_keys() {
        let keys: Vec<u64> = ORDERS
            .iter()
            .map(|row| row.split(',').next().unwrap().parse::<u64>().unwrap())
            .collect();
        let frame = FrameOfReferenceCodec;
        let encoded = frame.encode(&ColumnData::U64(&keys)).expect("encode");
        let mut scan = FusedScan::new(ids::FOR, &encoded).expect("scan");
        for expected in &keys {
            assert_eq!(scan.next_u64().expect("value"), Some(*expected));
        }

        let packed = BitPackCodec;
        let encoded = packed.encode(&ColumnData::U64(&keys)).expect("encode");
        let mut scan = FusedScan::new(ids::BITPACK, &encoded).expect("scan");
        for expected in &keys {
            assert_eq!(scan.next_u64().expect("value"), Some(*expected));
        }
    }

    #[test]
    fn fsst_and_rle_scan_real_csv_rows_into_caller_scratch() {
        let rows: Vec<Vec<u8>> = LINEITEM.iter().map(|row| row.as_bytes().to_vec()).collect();
        let table = FsstCodec;
        let encoded = table.encode(&ColumnData::Bytes(&rows)).expect("encode");
        let mut scan = FusedScan::new(ids::FSST, &encoded).expect("scan");
        let mut scratch = vec![0u8; 64];
        for expected in &rows {
            let got = scan.next_bytes(&mut scratch).expect("value").expect("row");
            assert_eq!(got, expected.as_slice());
        }

        let flags: Vec<Vec<u8>> = LINEITEM
            .iter()
            .map(|row| row.split(',').nth(5).unwrap().as_bytes().to_vec())
            .collect();
        let runs = RunLengthCodec;
        let encoded = runs.encode(&ColumnData::Bytes(&flags)).expect("encode");
        let mut scan = FusedScan::new(ids::RLE, &encoded).expect("scan");
        for expected in &flags {
            let got = scan.next_bytes(&mut scratch).expect("value").expect("flag");
            assert_eq!(got, expected.as_slice());
        }
    }

    #[test]
    fn errors_are_named_and_scratch_is_checked() {
        assert_eq!(
            FusedScan::new(200, &[]).err(),
            Some(FusedError::UnknownCodec(200))
        );
        let codec = AlpCodec;
        let prices = [1.25f32, 2.5f32];
        let encoded = codec.encode(&ColumnData::F32(&prices)).expect("encode");
        let mut scan = FusedScan::new(ids::ALP, &encoded[..15]).expect("header");
        assert_eq!(scan.next_f32(), Err(FusedError::Corrupt("truncated packed block")));

        let rows: Vec<Vec<u8>> = LINEITEM.iter().map(|r| r.as_bytes().to_vec()).collect();
        let encoded = FsstCodec.encode(&ColumnData::Bytes(&rows)).expect("encode");
        let mut scan = FusedScan::new(ids::FSST, &encoded).expect("scan");
        let mut small = [0u8; 2];
        assert!(matches!(
            scan.next_bytes(&mut small),
            Err(FusedError::NeedsLargerScratch(_))
        ));
    }
}

