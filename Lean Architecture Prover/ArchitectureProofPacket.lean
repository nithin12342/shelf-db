-- Timestamp: 2026-12-22_21-40-21 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Master proof packet for the parameterized cost-model work.
--
-- The packet joins four results:
--   1. Every operation family from the master list is covered.
--   2. The dense point lookup and update separate from the named B-tree
--      lower bound in Word-RAM time and external-memory I/O.
--   3. The four-bucket space model separates for one metadata copy and does
--      not separate for two metadata copies on the small payload.
--   4. The three cost monads return the exact cost equations used in the
--      separation theorems.

import ArchitectureCoverage
import ArchitecturePointLookup

namespace ArchitectureProver

/-- Exact cost equations of the three monads for the dense point lookup. -/
theorem proof_packet_three_models
    (dims : SheafDims) (wordBytes blockBytes n boundaryCells schemaBits
      placementBytes metadataCopies : Nat) (payload : List Nat) :
    (shelfPointLookupTM dims wordBytes payload).time =
      shelfPointLookupTime dims wordBytes ∧
    (shelfPointLookupIOM dims blockBytes payload).reads =
      shelfPointLookupIO dims blockBytes ∧
    (shelfPointLookupSpace dims n boundaryCells schemaBits placementBytes
      metadataCopies wordBytes).peakWords =
      denseIndexWords n placementBytes wordBytes := by
  exact ⟨shelfPointLookupTM_time dims wordBytes payload,
    shelfPointLookupIOM_reads dims blockBytes payload,
    shelfPointLookupSpace_peak dims n boundaryCells schemaBits placementBytes
      metadataCopies wordBytes⟩

/-- Parameterized time and I/O separation for the dense point lookup and
update, together with the 27-family coverage check. -/
theorem proof_packet_cost_master
    (dims : SheafDims) (wordBytes blockBytes capacity n height : Nat)
    (hcap : 0 < capacity) (hcover : n ≤ capacity ^ height)
    (hread : capacity ^ shelfPointLookupTime dims wordBytes < n)
    (hio : capacity ^ shelfPointLookupIO dims blockBytes < n)
    (hupdate : capacity ^ shelfPointUpdateIO dims blockBytes < n) :
    allFamilies.length = 27 ∧
    (∀ op, op ∈ allFamilies) ∧
    shelfPointLookupTime dims wordBytes < btreeLookupTimeLower height ∧
    shelfPointLookupIO dims blockBytes < btreeLookupIOLower height ∧
    shelfPointUpdateIO dims blockBytes < btreeUpdateIOLower height := by
  refine ⟨allFamilies_length, ?_, ?_, ?_, ?_⟩
  · intro op
    exact allFamilies_complete op
  · exact point_lookup_time_gap dims wordBytes capacity n height hcap hcover hread
  · exact point_lookup_io_gap dims blockBytes capacity n height hcap hcover hio
  · exact point_update_io_gap dims blockBytes capacity n height hcap hcover hupdate

/-- Four-bucket space separation and the adversarial two-copy counterexample. -/
theorem proof_packet_space_master
    (n placementBytes copies pages : Nat)
    (hcopies : 0 < copies)
    (hpages : btreePagesLower spaceRows spaceCapacity spaceFillNum spaceFillDen ≤ pages) :
    (shelfBuckets sampleDims spaceRows 0 0 spacePlacementBytes 1).totalBits <
      btreeBits pages spacePageBytes ∧
    ¬ ((shelfBuckets sampleDims spaceRows 0 0 spacePlacementBytes 2).totalBits <
      btreeBits (btreePagesLower spaceRows spaceCapacity spaceFillNum spaceFillDen)
        spacePageBytes) ∧
    n * placementBytes * 8 ≤ copies * (n + 1) * placementBytes * 8 := by
  refine ⟨space_one_copy_wins pages hpages, space_two_copies_no_win, ?_⟩
  exact direct_index_ram_grows n placementBytes copies hcopies

/-- The full proof packet holds as one theorem. -/
theorem proof_packet_master
    (dims : SheafDims) (wordBytes blockBytes capacity n height : Nat)
    (boundaryCells schemaBits placementBytes metadataCopies : Nat)
    (payload : List Nat)
    (hcap : 0 < capacity) (hcover : n ≤ capacity ^ height)
    (hread : capacity ^ shelfPointLookupTime dims wordBytes < n)
    (hio : capacity ^ shelfPointLookupIO dims blockBytes < n)
    (hupdate : capacity ^ shelfPointUpdateIO dims blockBytes < n)
    (copies pages : Nat) (hcopies : 0 < copies)
    (hpages : btreePagesLower spaceRows spaceCapacity spaceFillNum spaceFillDen ≤ pages) :
    ((shelfPointLookupTM dims wordBytes payload).time =
        shelfPointLookupTime dims wordBytes ∧
      (shelfPointLookupIOM dims blockBytes payload).reads =
        shelfPointLookupIO dims blockBytes ∧
      (shelfPointLookupSpace dims n boundaryCells schemaBits placementBytes
        metadataCopies wordBytes).peakWords =
        denseIndexWords n placementBytes wordBytes) ∧
    (allFamilies.length = 27 ∧
      (∀ op, op ∈ allFamilies) ∧
      shelfPointLookupTime dims wordBytes < btreeLookupTimeLower height ∧
      shelfPointLookupIO dims blockBytes < btreeLookupIOLower height ∧
      shelfPointUpdateIO dims blockBytes < btreeUpdateIOLower height) ∧
    ((shelfBuckets sampleDims spaceRows 0 0 spacePlacementBytes 1).totalBits <
        btreeBits pages spacePageBytes ∧
      ¬ ((shelfBuckets sampleDims spaceRows 0 0 spacePlacementBytes 2).totalBits <
        btreeBits (btreePagesLower spaceRows spaceCapacity spaceFillNum spaceFillDen)
          spacePageBytes) ∧
      n * placementBytes * 8 ≤ copies * (n + 1) * placementBytes * 8) := by
  exact ⟨proof_packet_three_models dims wordBytes blockBytes n boundaryCells
      schemaBits placementBytes metadataCopies payload,
    proof_packet_cost_master dims wordBytes blockBytes capacity n height
      hcap hcover hread hio hupdate,
    proof_packet_space_master n placementBytes copies pages hcopies hpages⟩

end ArchitectureProver
