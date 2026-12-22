-- Timestamp: 2026-12-22_21-29-51 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Three exact cost-counting monads for the ShelfDB proof packet.
--
-- TimeM counts abstract machine steps in the Word-RAM model.
-- IOM counts contiguous block reads and writes in the external-memory model.
-- SpaceM tracks peak live words and total serialized bits.
--
-- The monads carry an exact counter with the return value. Bind adds the
-- sequential costs, so a theorem about the counter is a theorem about the
-- whole operation.

namespace ArchitectureProver

/-! ## 1. TimeM: Word-RAM step counter -/

/-- A return value with an exact count of abstract machine steps. -/
structure TimeM (α : Type) where
  ret : α
  time : Nat
  deriving Repr

/-- A zero-step result. -/
def TimeM.pure {α : Type} (x : α) : TimeM α :=
  { ret := x, time := 0 }

/-- Sequence two time-counted operations. -/
def TimeM.bind {α β : Type} (m : TimeM α) (f : α → TimeM β) : TimeM β :=
  let next := f m.ret
  { ret := next.ret, time := m.time + next.time }

/-- A result with an exact step cost. -/
def TimeM.step {α : Type} (x : α) (cost : Nat) : TimeM α :=
  { ret := x, time := cost }

theorem timeM_pure_time {α : Type} (x : α) : (TimeM.pure x).time = 0 := rfl

theorem timeM_step_time {α : Type} (x : α) (cost : Nat) :
    (TimeM.step x cost).time = cost := rfl

theorem timeM_bind_time {α β : Type} (m : TimeM α) (f : α → TimeM β) :
    (TimeM.bind m f).time = m.time + (f m.ret).time := rfl

/-- Bind with a zero-cost result preserves the first cost. -/
theorem timeM_bind_pure {α : Type} (m : TimeM α) (f : α → β) :
    (TimeM.bind m (fun x => TimeM.pure (f x))).time = m.time := by
  simp [TimeM.bind, TimeM.pure]

/-! ## 2. IOM: external-memory block counter -/

/-- A return value with exact counts of block reads and block writes. -/
structure IOM (α : Type) where
  ret : α
  reads : Nat
  writes : Nat
  deriving Repr

/-- A zero-I/O result. -/
def IOM.pure {α : Type} (x : α) : IOM α :=
  { ret := x, reads := 0, writes := 0 }

/-- Sequence two I/O-counted operations. -/
def IOM.bind {α β : Type} (m : IOM α) (f : α → IOM β) : IOM β :=
  let next := f m.ret
  { ret := next.ret
    reads := m.reads + next.reads
    writes := m.writes + next.writes }

/-- A result that reads `count` contiguous blocks. -/
def IOM.readBlocks {α : Type} (count : Nat) (x : α) : IOM α :=
  { ret := x, reads := count, writes := 0 }

/-- A result that writes `count` contiguous blocks. -/
def IOM.writeBlocks {α : Type} (count : Nat) (x : α) : IOM α :=
  { ret := x, reads := 0, writes := count }

/-- Total block transfers. -/
def IOM.total {α : Type} (m : IOM α) : Nat :=
  m.reads + m.writes

theorem iom_pure_reads {α : Type} (x : α) : (IOM.pure x).reads = 0 := rfl

theorem iom_pure_writes {α : Type} (x : α) : (IOM.pure x).writes = 0 := rfl

theorem iom_bind_reads {α β : Type} (m : IOM α) (f : α → IOM β) :
    (IOM.bind m f).reads = m.reads + (f m.ret).reads := rfl

theorem iom_bind_writes {α β : Type} (m : IOM α) (f : α → IOM β) :
    (IOM.bind m f).writes = m.writes + (f m.ret).writes := rfl

theorem iom_bind_total {α β : Type} (m : IOM α) (f : α → IOM β) :
    (IOM.bind m f).total = m.total + (f m.ret).total := by
  simp [IOM.total, IOM.bind]
  omega

theorem iom_readBlocks_reads {α : Type} (count : Nat) (x : α) :
    (IOM.readBlocks count x).reads = count := rfl

theorem iom_writeBlocks_writes {α : Type} (count : Nat) (x : α) :
    (IOM.writeBlocks count x).writes = count := rfl

theorem iom_readBlocks_total {α : Type} (count : Nat) (x : α) :
    (IOM.readBlocks count x).total = count := by
  simp [IOM.total, IOM.readBlocks]

theorem iom_writeBlocks_total {α : Type} (count : Nat) (x : α) :
    (IOM.writeBlocks count x).total = count := by
  simp [IOM.total, IOM.writeBlocks]

/-! ## 3. SpaceM: peak words and serialized bits -/

/-- A return value with peak live words and total serialized bits. -/
structure SpaceM (α : Type) where
  ret : α
  liveWords : Nat
  peakWords : Nat
  serializedBits : Nat
  deriving Repr

/-- A zero-space result. -/
def SpaceM.pure {α : Type} (x : α) : SpaceM α :=
  { ret := x, liveWords := 0, peakWords := 0, serializedBits := 0 }

/-- Sequence two space-counted operations. The first allocation stays live
while the second operation runs. -/
def SpaceM.bind {α β : Type} (m : SpaceM α) (f : α → SpaceM β) : SpaceM β :=
  let next := f m.ret
  { ret := next.ret
    liveWords := m.liveWords + next.liveWords
    peakWords := max m.peakWords (m.liveWords + next.peakWords)
    serializedBits := m.serializedBits + next.serializedBits }

/-- A result that keeps `words` live words, peaks at those words, and writes
`bits` serialized bits. -/
def SpaceM.account {α : Type} (x : α) (words bits : Nat) : SpaceM α :=
  { ret := x, liveWords := words, peakWords := words, serializedBits := bits }

/-- A result that observes peak words and serialized bits without retaining
live words after the operation. -/
def SpaceM.observe {α : Type} (x : α) (peakWords bits : Nat) : SpaceM α :=
  { ret := x, liveWords := 0, peakWords := peakWords, serializedBits := bits }

theorem spaceM_pure_peak {α : Type} (x : α) : (SpaceM.pure x).peakWords = 0 := rfl

theorem spaceM_pure_bits {α : Type} (x : α) : (SpaceM.pure x).serializedBits = 0 := rfl

theorem spaceM_bind_live {α β : Type} (m : SpaceM α) (f : α → SpaceM β) :
    (SpaceM.bind m f).liveWords = m.liveWords + (f m.ret).liveWords := rfl

theorem spaceM_bind_peak {α β : Type} (m : SpaceM α) (f : α → SpaceM β) :
    (SpaceM.bind m f).peakWords =
      max m.peakWords (m.liveWords + (f m.ret).peakWords) := rfl

theorem spaceM_bind_bits {α β : Type} (m : SpaceM α) (f : α → SpaceM β) :
    (SpaceM.bind m f).serializedBits =
      m.serializedBits + (f m.ret).serializedBits := rfl

theorem spaceM_account_peak {α : Type} (x : α) (words bits : Nat) :
    (SpaceM.account x words bits).peakWords = words := rfl

theorem spaceM_account_bits {α : Type} (x : α) (words bits : Nat) :
    (SpaceM.account x words bits).serializedBits = bits := rfl

theorem spaceM_observe_peak {α : Type} (x : α) (peakWords bits : Nat) :
    (SpaceM.observe x peakWords bits).peakWords = peakWords := rfl

theorem spaceM_observe_bits {α : Type} (x : α) (peakWords bits : Nat) :
    (SpaceM.observe x peakWords bits).serializedBits = bits := rfl

/-- Peak words never decrease under bind. -/
theorem spaceM_bind_peak_ge_first {α β : Type} (m : SpaceM α)
    (f : α → SpaceM β) :
    m.peakWords ≤ (SpaceM.bind m f).peakWords := by
  simp only [SpaceM.bind]
  exact Nat.le_max_left _ _

/-- Serialized bits add under bind. -/
theorem spaceM_bind_bits_ge_first {α β : Type} (m : SpaceM α)
    (f : α → SpaceM β) :
    m.serializedBits ≤ (SpaceM.bind m f).serializedBits := by
  simp only [SpaceM.bind]
  omega

/-- A combined exact cost record for one operation. -/
structure CombinedCost where
  timeSteps : Nat
  blockReads : Nat
  blockWrites : Nat
  peakRamWords : Nat
  serializedBits : Nat
  deriving Repr, DecidableEq

/-- Build a combined cost record from the three monads. -/
def combinedCost {α : Type} (t : TimeM α) (io : IOM α) (sp : SpaceM α) :
    CombinedCost :=
  { timeSteps := t.time
    blockReads := io.reads
    blockWrites := io.writes
    peakRamWords := sp.peakWords
    serializedBits := sp.serializedBits }

theorem combinedCost_time {α : Type} (t : TimeM α) (io : IOM α) (sp : SpaceM α) :
    (combinedCost t io sp).timeSteps = t.time := rfl

theorem combinedCost_reads {α : Type} (t : TimeM α) (io : IOM α) (sp : SpaceM α) :
    (combinedCost t io sp).blockReads = io.reads := rfl

theorem combinedCost_writes {α : Type} (t : TimeM α) (io : IOM α) (sp : SpaceM α) :
    (combinedCost t io sp).blockWrites = io.writes := rfl

end ArchitectureProver
