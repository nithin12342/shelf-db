-- Timestamp: 2026-12-22_21-29-51 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Flagship operation: dense point lookup on the ShelfDB sequential arena.
--
-- Data layout from `sequential_layout.rs`:
--   1. `SequentialArena` stores payload bytes in one contiguous buffer.
--   2. `Placement` records key, tier, offset, length, and priority.
--   3. `DenseMetadataIndex` stores one direct slot for every dense key.
--   4. A dense lookup resolves one slot, then reads the payload at the offset.
--
-- The three cost models are paired with a named reference B-tree model.
-- The theorems expose n, payload bytes, word size, block size, capacity,
-- stalk dimension, max cell size, and nerve degree.

import ArchitectureCostModels
import ArchitectureSpaceAccounting

namespace ArchitectureProver

/-! ## 1. ShelfDB point-lookup costs -/

/-- Payload words for one cell. The payload size exposes stalk dimension,
max cell size, and element size. -/
def payloadWords (dims : SheafDims) (wordBytes : Nat) : Nat :=
  wordsFor dims.payloadBytes wordBytes

/-- A dense direct metadata resolve reads one slot word. -/
def denseResolveTime : Nat := 1

/-- Word-RAM steps for a materialized point lookup: one direct metadata slot
read plus payload word reads. -/
def shelfPointLookupTime (dims : SheafDims) (wordBytes : Nat) : Nat :=
  denseResolveTime + payloadWords dims wordBytes

/-- Zero-copy slice lookup: one metadata slot read plus one bounds check. -/
def shelfSliceLookupTime : Nat := 2

/-- Block transfers for `bytes` bytes with block size `blockBytes`. -/
def blockReads (bytes blockBytes : Nat) : Nat :=
  wordsFor bytes blockBytes

/-- External-memory block reads for a dense point lookup. The direct index
lives in RAM, so only the payload transfer counts. -/
def shelfPointLookupIO (dims : SheafDims) (blockBytes : Nat) : Nat :=
  blockReads dims.payloadBytes blockBytes

/-- External-memory block writes for a point update. The metadata slot update
is one RAM word; the payload write is counted in blocks. -/
def shelfPointUpdateIO (dims : SheafDims) (blockBytes : Nat) : Nat :=
  blockReads dims.payloadBytes blockBytes

/-- Auxiliary RAM words for the dense direct index. -/
def denseIndexWords (n placementBytes wordBytes : Nat) : Nat :=
  wordsFor ((n + 1) * placementBytes) wordBytes

/-- The direct index fits in RAM when its word count is at most the budget. -/
def DenseIndexFitsRam (n placementBytes wordBytes ramWords : Nat) : Prop :=
  denseIndexWords n placementBytes wordBytes ≤ ramWords

/-! ## 2. Exact TimeM, IOM, and SpaceM models -/

/-- TimeM model of a materialized dense point lookup. -/
def shelfPointLookupTM (dims : SheafDims) (wordBytes : Nat) (payload : List Nat) :
    TimeM (List Nat) :=
  TimeM.bind (TimeM.step () denseResolveTime)
    (fun _ => TimeM.step payload (payloadWords dims wordBytes))

theorem shelfPointLookupTM_time (dims : SheafDims) (wordBytes : Nat)
    (payload : List Nat) :
    (shelfPointLookupTM dims wordBytes payload).time =
      shelfPointLookupTime dims wordBytes := rfl

/-- IOM model of a dense point lookup. -/
def shelfPointLookupIOM (dims : SheafDims) (blockBytes : Nat) (payload : List Nat) :
    IOM (List Nat) :=
  IOM.readBlocks (shelfPointLookupIO dims blockBytes) payload

theorem shelfPointLookupIOM_reads (dims : SheafDims) (blockBytes : Nat)
    (payload : List Nat) :
    (shelfPointLookupIOM dims blockBytes payload).reads =
      shelfPointLookupIO dims blockBytes := rfl

theorem shelfPointLookupIOM_writes (dims : SheafDims) (blockBytes : Nat)
    (payload : List Nat) :
    (shelfPointLookupIOM dims blockBytes payload).writes = 0 := rfl

/-- IOM model of a dense point update. -/
def shelfPointUpdateIOM (dims : SheafDims) (blockBytes : Nat) (payload : List Nat) :
    IOM (List Nat) :=
  IOM.writeBlocks (shelfPointUpdateIO dims blockBytes) payload

theorem shelfPointUpdateIOM_writes (dims : SheafDims) (blockBytes : Nat)
    (payload : List Nat) :
    (shelfPointUpdateIOM dims blockBytes payload).writes =
      shelfPointUpdateIO dims blockBytes := rfl

/-- SpaceM model of the dense point-lookup layout. Peak RAM words are the
direct index words. Serialized bits are the four-bucket total. -/
def shelfPointLookupSpace (dims : SheafDims) (n boundaryCells schemaBits
    placementBytes metadataCopies wordBytes : Nat) : SpaceM Nat :=
  SpaceM.observe (denseIndexWords n placementBytes wordBytes)
    (denseIndexWords n placementBytes wordBytes)
    (shelfBuckets dims n boundaryCells schemaBits placementBytes metadataCopies).totalBits

theorem shelfPointLookupSpace_peak (dims : SheafDims) (n boundaryCells schemaBits
    placementBytes metadataCopies wordBytes : Nat) :
    (shelfPointLookupSpace dims n boundaryCells schemaBits placementBytes
      metadataCopies wordBytes).peakWords =
      denseIndexWords n placementBytes wordBytes := rfl

theorem shelfPointLookupSpace_bits (dims : SheafDims) (n boundaryCells schemaBits
    placementBytes metadataCopies wordBytes : Nat) :
    (shelfPointLookupSpace dims n boundaryCells schemaBits placementBytes
      metadataCopies wordBytes).serializedBits =
      (shelfBuckets dims n boundaryCells schemaBits placementBytes
        metadataCopies).totalBits := rfl

/-! ## 3. Named reference B-tree model -/

/-- A correct B-tree with node capacity `capacity` and height `height` covers
at most `capacity ^ height` keys. -/
def BtreeCovers (n capacity height : Nat) : Prop :=
  n ≤ capacity ^ height

/-- Word-RAM lower bound for a B-tree lookup: one word read per level. -/
def btreeLookupTimeLower (height : Nat) : Nat := height

/-- I/O lower bound for a B-tree lookup: one block read per level. -/
def btreeLookupIOLower (height : Nat) : Nat := height

/-- I/O lower bound for a B-tree update: one node write per level. -/
def btreeUpdateIOLower (height : Nat) : Nat := height

/-- If a capacity-`capacity` tree covers `n` keys and `capacity ^ k < n`, then
its height is strictly greater than `k`. -/
theorem btree_height_gt_of_pow_lt (capacity n height k : Nat)
    (hcap : 0 < capacity) (hcover : n ≤ capacity ^ height)
    (hbig : capacity ^ k < n) : k < height := by
  by_cases hlt : k < height
  · exact hlt
  · exfalso
    have hle : height ≤ k := by omega
    have hpow : capacity ^ height ≤ capacity ^ k :=
      Nat.pow_le_pow_right hcap hle
    omega

/-! ## 4. Exact small-payload lemmas -/

theorem wordsFor_eq_one (bytes wordBytes : Nat) (hpos : 0 < bytes)
    (hfit : bytes ≤ wordBytes) : wordsFor bytes wordBytes = 1 := by
  have hw : 0 < wordBytes := by omega
  have hle : wordsFor bytes wordBytes ≤ 1 :=
    wordsFor_min bytes wordBytes 1 hw (by omega)
  have hcap := wordsFor_capacity bytes wordBytes hw
  have hne : wordsFor bytes wordBytes ≠ 0 := by
    intro hzero
    rw [hzero] at hcap
    simp at hcap
    omega
  omega

theorem payloadWords_eq_one (dims : SheafDims) (wordBytes : Nat)
    (hpos : 0 < dims.payloadBytes) (hfit : dims.payloadBytes ≤ wordBytes) :
    payloadWords dims wordBytes = 1 :=
  wordsFor_eq_one dims.payloadBytes wordBytes hpos hfit

theorem blockReads_eq_one (bytes blockBytes : Nat) (hpos : 0 < bytes)
    (hfit : bytes ≤ blockBytes) : blockReads bytes blockBytes = 1 :=
  wordsFor_eq_one bytes blockBytes hpos hfit

theorem shelfPointLookupTime_two (dims : SheafDims) (wordBytes : Nat)
    (hpos : 0 < dims.payloadBytes) (hfit : dims.payloadBytes ≤ wordBytes) :
    shelfPointLookupTime dims wordBytes = 2 := by
  unfold shelfPointLookupTime denseResolveTime
  rw [payloadWords_eq_one dims wordBytes hpos hfit]

theorem shelfPointLookupIO_one (dims : SheafDims) (blockBytes : Nat)
    (hpos : 0 < dims.payloadBytes) (hfit : dims.payloadBytes ≤ blockBytes) :
    shelfPointLookupIO dims blockBytes = 1 :=
  blockReads_eq_one dims.payloadBytes blockBytes hpos hfit

/-! ## 5. Separation theorems in all three models -/

/-- Word-RAM separation: the ShelfDB lookup cost is strictly below the B-tree
level lower bound when the B-tree capacity power stays below the key count. -/
theorem point_lookup_time_gap (dims : SheafDims) (wordBytes capacity n height : Nat)
    (hcap : 0 < capacity) (hcover : n ≤ capacity ^ height)
    (hbig : capacity ^ shelfPointLookupTime dims wordBytes < n) :
    shelfPointLookupTime dims wordBytes < btreeLookupTimeLower height :=
  btree_height_gt_of_pow_lt capacity n height
    (shelfPointLookupTime dims wordBytes) hcap hcover hbig

/-- External-memory separation: one payload block transfer is below the B-tree
level lower bound under the same capacity condition. -/
theorem point_lookup_io_gap (dims : SheafDims) (blockBytes capacity n height : Nat)
    (hcap : 0 < capacity) (hcover : n ≤ capacity ^ height)
    (hbig : capacity ^ shelfPointLookupIO dims blockBytes < n) :
    shelfPointLookupIO dims blockBytes < btreeLookupIOLower height :=
  btree_height_gt_of_pow_lt capacity n height
    (shelfPointLookupIO dims blockBytes) hcap hcover hbig

/-- External-memory update separation: one payload block write is below the
B-tree node-write lower bound under the same capacity condition. -/
theorem point_update_io_gap (dims : SheafDims) (blockBytes capacity n height : Nat)
    (hcap : 0 < capacity) (hcover : n ≤ capacity ^ height)
    (hbig : capacity ^ shelfPointUpdateIO dims blockBytes < n) :
    shelfPointUpdateIO dims blockBytes < btreeUpdateIOLower height :=
  btree_height_gt_of_pow_lt capacity n height
    (shelfPointUpdateIO dims blockBytes) hcap hcover hbig

/-- Zero-copy slice lookup separation: the two-step slice lookup is below the
B-tree level lower bound when `capacity ^ 2 < n`. -/
theorem slice_lookup_time_gap (capacity n height : Nat)
    (hcap : 0 < capacity) (hcover : n ≤ capacity ^ height)
    (hbig : capacity ^ 2 < n) :
    shelfSliceLookupTime < btreeLookupTimeLower height := by
  have hlt := btree_height_gt_of_pow_lt capacity n height 2 hcap hcover hbig
  unfold shelfSliceLookupTime btreeLookupTimeLower
  omega

/-- The direct index is not free in the RUM tradeoff. It uses auxiliary RAM
that grows with `n`. -/
theorem direct_index_ram_grows (n placementBytes copies : Nat) (hcopies : 0 < copies) :
    n * placementBytes * 8 ≤
      copies * (n + 1) * placementBytes * 8 :=
  aux_ram_grows n placementBytes copies hcopies

/-- Both read and update beat the B-tree lower bound under the named model.
This is the RUM tradeoff: the direct index lowers R and U while raising M. -/
theorem point_lookup_update_both_win (dims : SheafDims) (wordBytes blockBytes capacity n height : Nat)
    (hcap : 0 < capacity) (hcover : n ≤ capacity ^ height)
    (hread : capacity ^ shelfPointLookupTime dims wordBytes < n)
    (hwrite : capacity ^ shelfPointUpdateIO dims blockBytes < n) :
    shelfPointLookupTime dims wordBytes < btreeLookupTimeLower height ∧
    shelfPointUpdateIO dims blockBytes < btreeUpdateIOLower height :=
  ⟨point_lookup_time_gap dims wordBytes capacity n height hcap hcover hread,
   point_update_io_gap dims blockBytes capacity n height hcap hcover hwrite⟩

/-! ## 6. Concrete witness at one million keys -/

def lookupRows : Nat := 1000000

theorem sample_payload_words : payloadWords sampleDims 8 = 2 := by decide

theorem sample_lookup_time : shelfPointLookupTime sampleDims 8 = 3 := by decide

theorem sample_lookup_io : shelfPointLookupIO sampleDims 4096 = 1 := by decide

theorem sample_update_io : shelfPointUpdateIO sampleDims 4096 = 1 := by decide

theorem sample_power_50_3 : 50 ^ 3 < lookupRows := by decide

theorem sample_power_100_1 : 100 ^ 1 < lookupRows := by decide

/-- At one million keys, a 50-entry-node B-tree needs height at least four.
The ShelfDB word-RAM lookup needs three steps. -/
theorem sample_point_lookup_time_gap (height : Nat)
    (hcover : lookupRows ≤ 50 ^ height) :
    shelfPointLookupTime sampleDims 8 < btreeLookupTimeLower height := by
  apply point_lookup_time_gap sampleDims 8 50 lookupRows height (by decide) hcover
  rw [sample_lookup_time]
  exact sample_power_50_3

/-- At one million keys, a 100-entry-node B-tree needs height at least three.
The ShelfDB payload read needs one 4096-byte block. -/
theorem sample_point_lookup_io_gap (height : Nat)
    (hcover : lookupRows ≤ 100 ^ height) :
    shelfPointLookupIO sampleDims 4096 < btreeLookupIOLower height := by
  apply point_lookup_io_gap sampleDims 4096 100 lookupRows height (by decide) hcover
  rw [sample_lookup_io]
  exact sample_power_100_1

/-- The same separation holds for the payload block write. -/
theorem sample_point_update_io_gap (height : Nat)
    (hcover : lookupRows ≤ 100 ^ height) :
    shelfPointUpdateIO sampleDims 4096 < btreeUpdateIOLower height := by
  apply point_update_io_gap sampleDims 4096 100 lookupRows height (by decide) hcover
  rw [sample_update_io]
  exact sample_power_100_1

/-- The zero-copy slice lookup costs two steps. A 50-entry-node B-tree with
height three covers only 125000 keys, so height is at least four. -/
theorem sample_slice_time_gap (height : Nat)
    (hcover : lookupRows ≤ 50 ^ height) :
    shelfSliceLookupTime < btreeLookupTimeLower height := by
  apply slice_lookup_time_gap 50 lookupRows height (by decide) hcover
  decide

end ArchitectureProver
