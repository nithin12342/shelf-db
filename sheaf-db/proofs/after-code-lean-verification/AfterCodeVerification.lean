-- Timestamp: 2026-12-11_19-53-30 +05:30
-- Remote: origin https:--github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: 2d70a0887206790bdf1de5b0b0a87c9b6942fea5
--
-- AfterCodeVerification.lean - root of the post-code formal verification
-- project. Every theorem here models a pure Rust function in
-- crates/sheaf-verif-extract.

import AfterCodeVerification.Proofs.Offsets
import AfterCodeVerification.Proofs.Mask
import AfterCodeVerification.Proofs.Gluing
import AfterCodeVerification.Proofs.Cayley
import AfterCodeVerification.Proofs.Generated
import AfterCodeVerification.Contracts
import AfterCodeVerification.Proofs.QueryPath
import AfterCodeVerification.Proofs.FiberBridge
import AfterCodeVerification.Proofs.StorageWal
import AfterCodeVerification.Proofs.ShardingGluing
import AfterCodeVerification.Proofs.TierPlacement
import AfterCodeVerification.Proofs.DirectIndex

#check AfterCodeVerification.Offsets.cell_offset_no_overflow
#check AfterCodeVerification.Offsets.temporal_offset_no_overflow
#check AfterCodeVerification.Mask.intersect_matches_spec
#check AfterCodeVerification.Gluing.residual_zero_iff_equal
#check AfterCodeVerification.Cayley.denominator_ne_zero_of_pos
#check AfterCodeVerification.Proofs.QueryPath.tql_request_valid_iff
#check AfterCodeVerification.Proofs.FiberBridge.plan_fits_monotone
#check AfterCodeVerification.Proofs.StorageWal.wal_next_sequence_applies
#check AfterCodeVerification.Proofs.ShardingGluing.equal_of_residual_zero
#check AfterCodeVerification.Proofs.TierPlacement.two_equal_tiles_cover
