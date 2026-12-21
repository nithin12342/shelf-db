// Timestamp: 2026-12-21_11-07-34 +05:30
// Hardware chain checklist test on a real frozen CSV file.

use sheaf_runtime::checklist::hardware_chain::*;
use std::path::Path;

fn real_file() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/verification_2026-12-21_08-48-39/data/payment_rows.csv")
}

#[test]
fn hardware_chain_reports_measured_bytes_and_named_blocked_causes() {
    let path = real_file();
    let expected_bytes = std::fs::read(&path).expect("read real file").len() as u64;
    assert!(expected_bytes > 0);

    let tiers = report_storage_tiers();
    assert_eq!(tiers.len(), 2);
    assert_eq!(tiers[0].tier, "hard drive");
    assert_eq!(tiers[0].status, TierStatus::Blocked);
    assert_eq!(tiers[0].cause, Some(NO_HARD_DRIVE));
    assert_eq!(tiers[1].tier, "solid state drive");
    assert_eq!(tiers[1].status, TierStatus::Blocked);
    assert_eq!(tiers[1].cause, Some(NO_SOLID_STATE_TIER));

    let transfer = transfer_storage_to_ram(&path).expect("storage to random access memory");
    assert_eq!(transfer.status, TierStatus::Pass);
    assert_eq!(transfer.bytes, expected_bytes);

    let bytes = std::fs::read(&path).expect("read real file again");
    let placed = place_in_level_three(&bytes);
    assert_eq!(placed.status, TierStatus::Pass);
    assert_eq!(placed.bytes, expected_bytes);

    let chain = report_cache_chain();
    assert_eq!(chain.status, TierStatus::Blocked);
    assert_eq!(chain.cause, Some(NO_TRANSFER_COUNTER));

    let all = report_all(&path).expect("all tier reports");
    assert_eq!(all.len(), 5);
}
