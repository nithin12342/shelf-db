// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_tier_io.rs - DC-05 HT-05.
// Writes and reads a real 4096-byte block through verify_tier_io and checks
// the verified byte count and the named HDD capability.

use sheaf_engine::tiering::backends::verify_tier_io;
use sheaf_runtime::hardware::capability::Capability;

#[test]
fn dc05_verify_tier_io_reports_verified_bytes_and_no_hdd() {
    let block: Vec<u8> = (0..4096u32).map(|index| ((index * 7) % 253) as u8).collect();
    let path = std::env::temp_dir().join(format!(
        "sheaf_dc05_tier_{}.bin",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let report = verify_tier_io(&path, &block).expect("tier round trip");
    let _ = std::fs::remove_file(&path);

    assert_eq!(report.verified_bytes, block.len());
    assert_eq!(
        report.hdd,
        Capability::Unsupported { reason: "no HDD present".into() }
    );
}
