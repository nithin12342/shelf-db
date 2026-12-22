-- Timestamp: 2026-12-22_21-29-51 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Four-bucket space accounting for the ShelfDB proof packet.
--
-- The four buckets are payload bits, framing bits, slack bits, and auxiliary
-- random-access memory bits. Payload bits include incompressible random data.
-- Framing bits include schema, restriction maps, and boundary copies. Slack
-- bits include padding, tombstones, and page waste. Auxiliary RAM bits include
-- the direct metadata index and any extra metadata copies.
--
-- The concrete separation uses the published 69 percent random B-tree page
-- fill. The model is a named reference model, not a product measurement.

import ArchitectureOptimality
import ArchitectureCostModels

namespace ArchitectureProver

/-- Parameters of the cellular sheaf layout. -/
structure SheafDims where
  stalkDim : Nat
  cellMax : Nat
  nerveDegree : Nat
  elementBytes : Nat
  boundaryIdBytes : Nat
  deriving Repr, DecidableEq

/-- Payload bytes for one cell: stalk dimension times max cell size times
element size. -/
def SheafDims.payloadBytes (dims : SheafDims) : Nat :=
  dims.stalkDim * dims.cellMax * dims.elementBytes

/-- Boundary-copy bytes for `boundaryCells` cells. Nerve degree and max cell
size are explicit, so the hidden dimension cannot drop out. -/
def SheafDims.boundaryCopyBytes (dims : SheafDims) (boundaryCells : Nat) : Nat :=
  boundaryCells * dims.nerveDegree * dims.cellMax * dims.boundaryIdBytes

/-- The four space buckets. -/
structure SpaceBuckets where
  payloadBits : Nat
  framingBits : Nat
  slackBits : Nat
  auxRamBits : Nat
  deriving Repr, DecidableEq

/-- Serialized bits are payload plus framing plus slack. -/
def SpaceBuckets.serializedBits (b : SpaceBuckets) : Nat :=
  b.payloadBits + b.framingBits + b.slackBits

/-- Total bits are serialized bits plus auxiliary RAM bits. -/
def SpaceBuckets.totalBits (b : SpaceBuckets) : Nat :=
  b.serializedBits + b.auxRamBits

/-- Space buckets for a packed dense arena with `n` cells and `metadataCopies`
copies of the placement metadata. A packed arena has zero page slack. -/
def shelfBuckets (dims : SheafDims) (n boundaryCells schemaBits placementBytes
    metadataCopies : Nat) : SpaceBuckets :=
  { payloadBits := n * dims.payloadBytes * 8
    framingBits := schemaBits + dims.boundaryCopyBytes boundaryCells * 8
    slackBits := 0
    auxRamBits := metadataCopies * (n + 1) * placementBytes * 8 }

/-- The concrete sheaf dimensions used by the point-lookup witness. -/
def sampleDims : SheafDims :=
  { stalkDim := 1
    cellMax := 16
    nerveDegree := 1
    elementBytes := 1
    boundaryIdBytes := 8 }

/-- The four buckets of the concrete ShelfDB layout. -/
def sampleSpaceBuckets (n : Nat) : SpaceBuckets :=
  shelfBuckets sampleDims n 0 0 40 1

/-- A named reference B-tree model. Each page has `pageBytes` bytes, each node
holds at most `capacity` entries, and average fill is at most
`fillNum / fillDen`. -/
def btreePagesLower (n capacity fillNum fillDen : Nat) : Nat :=
  wordsFor (n * fillDen) (capacity * fillNum)

/-- Bits in `pages` B-tree pages. -/
def btreeBits (pages pageBytes : Nat) : Nat :=
  pages * pageBytes * 8

/-- B-tree capacity from the page size and the bytes per entry. -/
def btreeCapacity (pageBytes payloadBytes placementBytes : Nat) : Nat :=
  pageBytes / (payloadBytes + placementBytes)

/-- A larger payload adds the same bits to both sides. The space comparison
therefore depends only on the overhead. -/
theorem space_gap_iff_overhead (payload shelfOverhead baseOverhead : Nat) :
    payload + shelfOverhead < payload + baseOverhead ↔
      shelfOverhead < baseOverhead := by
  omega

/-- If the reference overhead is no larger than the ShelfDB overhead, the
reference layout uses no more total bits. -/
theorem space_no_win_when_overhead_ge (payload shelfOverhead baseOverhead : Nat)
    (h : baseOverhead ≤ shelfOverhead) :
    ¬ (payload + shelfOverhead < payload + baseOverhead) := by
  omega

/-- If the ShelfDB layout is smaller than the page lower bound, it is smaller
than every B-tree layout that respects the fill model. -/
theorem space_separation_from_pages (shelfBits pageBytes pages floorPages : Nat)
    (hpages : floorPages ≤ pages)
    (hgap : shelfBits < btreeBits floorPages pageBytes) :
    shelfBits < btreeBits pages pageBytes := by
  unfold btreeBits at hgap ⊢
  have h1 : floorPages * pageBytes ≤ pages * pageBytes :=
    Nat.mul_le_mul_right pageBytes hpages
  have h2 : floorPages * pageBytes * 8 ≤ pages * pageBytes * 8 :=
    Nat.mul_le_mul_right 8 h1
  omega

/-- The concrete reference size: one million rows, 69 percent fill, 4096 byte
pages, and the measured 32 byte placement record. -/
def spaceRows : Nat := 1000000
def spaceFillNum : Nat := 69
def spaceFillDen : Nat := 100
def spacePageBytes : Nat := 4096
def spacePlacementBytes : Nat := 32

/-- Capacity for the sample layout: 4096 / (16 + 32) = 85 entries per page. -/
def spaceCapacity : Nat :=
  btreeCapacity spacePageBytes sampleDims.payloadBytes spacePlacementBytes

/-- The exact page lower bound for the sample layout is 17051 pages. -/
theorem space_floor_pages_eq :
    btreePagesLower spaceRows spaceCapacity spaceFillNum spaceFillDen = 17051 := by
  unfold btreePagesLower wordsFor spaceRows spaceCapacity btreeCapacity
    spacePageBytes sampleDims SheafDims.payloadBytes spacePlacementBytes
    spaceFillNum spaceFillDen
  apply Nat.div_eq_of_lt_le
  · decide
  · decide

/-- One metadata copy at 69 percent fill is smaller than the page lower bound
for the named model. -/
theorem space_one_copy_wins (pages : Nat)
    (hpages : btreePagesLower spaceRows spaceCapacity spaceFillNum spaceFillDen ≤ pages) :
    (shelfBuckets sampleDims spaceRows 0 0 spacePlacementBytes 1).totalBits <
      btreeBits pages spacePageBytes := by
  apply space_separation_from_pages
  · exact hpages
  · rw [space_floor_pages_eq]
    unfold btreeBits
    decide

/-- Two metadata copies do not beat the page lower bound at 69 percent fill
for the small 16 byte payload. This is the adversarial accounting result:
duplicate metadata removes the space win. -/
theorem space_two_copies_no_win :
    ¬ ((shelfBuckets sampleDims spaceRows 0 0 spacePlacementBytes 2).totalBits <
      btreeBits (btreePagesLower spaceRows spaceCapacity spaceFillNum spaceFillDen)
        spacePageBytes) := by
  rw [space_floor_pages_eq]
  unfold btreeBits
  decide

/-- A larger stalk dimension gives a 256 byte payload. With this payload, one
metadata copy still wins at 69 percent fill. -/
def largeDims : SheafDims :=
  { sampleDims with stalkDim := 16 }

def largeCapacity : Nat :=
  btreeCapacity spacePageBytes largeDims.payloadBytes spacePlacementBytes

/-- The exact page lower bound for the large payload is 103520 pages. -/
theorem space_floor_pages_large_eq :
    btreePagesLower spaceRows largeCapacity spaceFillNum spaceFillDen = 103520 := by
  unfold btreePagesLower wordsFor spaceRows largeCapacity btreeCapacity
    spacePageBytes largeDims sampleDims SheafDims.payloadBytes
    spacePlacementBytes spaceFillNum spaceFillDen
  apply Nat.div_eq_of_lt_le
  · decide
  · decide

theorem space_one_copy_wins_large_payload (pages : Nat)
    (hpages : btreePagesLower spaceRows largeCapacity spaceFillNum spaceFillDen ≤ pages) :
    (shelfBuckets largeDims spaceRows 0 0 spacePlacementBytes 1).totalBits <
      btreeBits pages spacePageBytes := by
  apply space_separation_from_pages
  · exact hpages
  · rw [space_floor_pages_large_eq]
    unfold btreeBits
    decide

/-- With the 256 byte payload, even two metadata copies beat the page lower
bound at 69 percent fill. The payload term is explicit and cancels from both
sides, so the win comes from the reference page slack. -/
theorem space_two_copies_wins_large_payload :
    (shelfBuckets largeDims spaceRows 0 0 spacePlacementBytes 2).totalBits <
      btreeBits (btreePagesLower spaceRows largeCapacity spaceFillNum spaceFillDen)
        spacePageBytes := by
  rw [space_floor_pages_large_eq]
  unfold btreeBits
  decide

/-- Serialized bits are the sum of payload, framing, and slack. -/
theorem shelfBuckets_serialized (dims : SheafDims) (n boundaryCells schemaBits
    placementBytes metadataCopies : Nat) :
    (shelfBuckets dims n boundaryCells schemaBits placementBytes metadataCopies).serializedBits =
      n * dims.payloadBytes * 8 +
      (schemaBits + dims.boundaryCopyBytes boundaryCells * 8) := by
  simp [shelfBuckets, SpaceBuckets.serializedBits]

/-- Auxiliary RAM bits grow linearly with the number of dense keys. -/
theorem aux_ram_grows (n placementBytes copies : Nat)
    (hcopies : 0 < copies) :
    n * placementBytes * 8 ≤
      copies * (n + 1) * placementBytes * 8 := by
  have h1 : 1 ≤ copies := hcopies
  have h2 : n ≤ n + 1 := by omega
  have h3 : n ≤ copies * (n + 1) := by
    have h4 : n ≤ copies * n := by
      have h5 := Nat.mul_le_mul_right n h1
      rw [Nat.one_mul] at h5
      exact h5
    have h6 : copies * n ≤ copies * (n + 1) := Nat.mul_le_mul_left copies h2
    omega
  have h5 : n * placementBytes ≤ copies * (n + 1) * placementBytes :=
    Nat.mul_le_mul_right placementBytes h3
  have h6 := Nat.mul_le_mul_right 8 h5
  omega

/-- The hidden dimension is explicit in the payload term. -/
theorem payload_depends_on_dims (dims : SheafDims) (n : Nat) :
    (shelfBuckets dims n 0 0 32 1).payloadBits =
      n * (dims.stalkDim * dims.cellMax * dims.elementBytes) * 8 := rfl

end ArchitectureProver
