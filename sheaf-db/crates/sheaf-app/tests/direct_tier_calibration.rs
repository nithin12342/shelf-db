// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_tier_calibration.rs - DC-02 HT-02.
// Writes and verifies a real 4096-byte block on the NVMe volume through
// verify_nvme_block and checks the verified byte count.

use sheaf_runtime::hardware::calibration::verify_nvme_block;

#[test]
fn dc02_verify_nvme_block_round_trips_4096_bytes() {
    let block: Vec<u8> = (0..4096u32).map(|index| (index % 251) as u8).collect();
    let path = std::env::temp_dir().join(format!(
        "sheaf_dc02_calibration_{}.bin",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let verified = verify_nvme_block(&path, &block).expect("real block verification");
    let _ = std::fs::remove_file(&path);
    assert_eq!(verified, block.len());
    assert_eq!(verified, 4096);
}
