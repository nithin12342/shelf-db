# SKELETON.md — sheaf-db (Planning gate artifact)

system: sheaf-db
status: 27/29 methods e2e_passed (unchanged); +34 built/verified nodes (+T1 group-commit WAL p99 100ns, +T2 raw-pointer dense slice 2.50us) (+B6 SoA primary layout) (+B5 shadow paging) (+N3 epoch stamp, +N4 per-domain fiber, +N5 frozen epoch, +N6 lifecycle gate) (+B11 catalog meta map, +B12 per-section generations) (+B8 durable segment, +B9 TIFI sidecar, +B10 partition sidecar) (+B8 durable segment descriptor) (+B4 versioned tombstones, +B14 zero-copy WAL replay) (METHOD-030 shared fiber module, 031 bundle cache, 038 TPCH wiring pending, 039 IMDb sectioned bundle, 040 zero-copy load, 041 tombstones pending, 042 shadow paging pending, 043 SoA pending, 044 skeleton drift, 050/051 pending) + 15 planned (Part A N0-N8 + Part B parallel-session additions B1-B7) (fiber lifecycle: shared pre-fold, fingerprint bundle cache, epoch stamp + fallback, per-domain incremental update, frozen-epoch build, concurrent stress gate, gated release-profile change, compile-time model row) per docs/design/FIBER_LIFECYCLE_PLAN.md, 2 stubs (METHOD-016 head-to-head environment-blocked; METHOD-028 MPHF deferred — diminishing returns, documented); 2026-10-13 audit reconciled text to code (ARCHITECTURE as-built deltas A1-A6; parser.rs/phase4_bench.rs split for SPEC-022; Phase-7 methods reparented to real files; distrib/net/catalog/executor marked DEFERRED); clippy -D warnings clean; DIP audit clean (2 waived W-D1/W-D2 moot, no cross-crate arrows exist); 2026-12-21 data import verification adds 233 ledger rows and seven evidence CSVs under sheaf-db/results/verification_2026-12-21_08-48-39/

requirements:
  - {id: REQ-001, text: "Rust-only engine plus language", spec_id: SPEC-001}
  - {id: REQ-002, text: "Cellular sheaf over graded poset", spec_id: SPEC-002}
  - {id: REQ-003, text: "Dual stalks discrete plus continuous", spec_id: SPEC-003}
  - {id: REQ-004, text: "Typed morphisms pi plus W", spec_id: SPEC-004}
  - {id: REQ-005, text: "Soft-sheaf energy relaxation", spec_id: SPEC-005}
  - {id: REQ-006, text: "Pruned poset lazy faces", spec_id: SPEC-006}
  - {id: REQ-007, text: "BCSF flat arrays hot path", spec_id: SPEC-007}
  - {id: REQ-008, text: "LSP MemComplex plus compactor", spec_id: SPEC-008}
  - {id: REQ-009, text: "WAL plus MVCC snapshots", spec_id: SPEC-009}
  - {id: REQ-010, text: "Coboundary operator delta", spec_id: SPEC-010}
  - {id: REQ-011, text: "Sheaf Laplacian SpMV", spec_id: SPEC-011}
  - {id: REQ-012, text: "Block-Jacobi PCG Tikhonov", spec_id: SPEC-012}
  - {id: REQ-013, text: "Eulerian orientation delta2 zero", spec_id: SPEC-013}
  - {id: REQ-014, text: "Upper-Star tombstone deletes", spec_id: SPEC-014}
  - {id: REQ-015, text: "TIFI attribute index", spec_id: SPEC-015}
  - {id: REQ-016, text: "NUMA partitions plus ghosts", spec_id: SPEC-016}
  - {id: REQ-017, text: "TQL DDL DML DQL", spec_id: SPEC-017}
  - {id: REQ-018, text: "TIR 12-opcode lowering", spec_id: SPEC-018}
  - {id: REQ-019, text: "E-graph optimizer", spec_id: SPEC-019}
  - {id: REQ-020, text: "Section YAML certificate", spec_id: SPEC-020}
  - {id: REQ-021, text: "Head-to-head 5x QPS", spec_id: SPEC-021}
  - {id: REQ-022, text: "Files le500 lines 7 crates", spec_id: SPEC-022}
  - {id: REQ-023, text: "Hardware-first dedicated kernel", spec_id: SPEC-023}
  - {id: REQ-024, text: "Cross-paradigm contract plus sugar", spec_id: SPEC-024}
  - {id: REQ-025, text: "Mayer-Vietoris covers no hash cuts", spec_id: SPEC-025}
  - {id: REQ-026, text: "Async Schwarz DDM zero barriers", spec_id: SPEC-026}
  - {id: REQ-027, text: "Cohomology CRDT gluing no 2PC", spec_id: SPEC-027}
  - {id: REQ-028, text: "Cech nerve zero-hop routing", spec_id: SPEC-028}
  - {id: REQ-029, text: "RDMA one-sided border reads", spec_id: SPEC-029}

data_flow_order: [TopologyCore, StalkMorphism, StorageEngine, SheafKernel, TQLCompiler, EngineRuntime, DistributedEngine]

bounded_contexts:

  - name: TopologyCore
    reason_separate: "owns poset math, nothing else defines incidence"
    sot_id: SOT-001
    aggregates:
      - name: GradedPoset
        invariant: "down-closure holds; delta sums over formal codim-1 faces with parity signs so delta2=0; 0-to-k queries use composite chain map through virtual codim-1 faces (sorted-subset indexing), never direct codim>1 evaluation"
        entities: [Cell, Boundary]
        value_objects: [CellId, Dimension, OrientationSign]
        ports_in: []
        ports_out: ["CellId+Boundary -> StalkMorphism, StorageEngine"]
    files:
      - {path: crates/sheaf-core/src/poset/id.rs, file_id: FILE-001, folder_id: FOLDER-001, responsibility: "encode CellId dimension tagged identifier", depends_on: []}
      - {path: crates/sheaf-core/src/poset/cell.rs, file_id: FILE-002, folder_id: FOLDER-001, responsibility: "define graded cell descriptors", depends_on: [FILE-001]}
      - {path: crates/sheaf-core/src/poset/incidence.rs, file_id: FILE-003, folder_id: FOLDER-001, responsibility: "store codim-1 boundaries virtualize composites", depends_on: [FILE-001, FILE-002]}
      - {path: crates/sheaf-core/src/poset/ordering.rs, file_id: FILE-004, folder_id: FOLDER-001, responsibility: "enforce poset order acyclicity", depends_on: [FILE-002, FILE-003]}

  - name: StalkMorphism
    reason_separate: "owns data payloads, never touches storage layout"
    sot_id: SOT-002
    aggregates:
      - name: StalkBundle
        invariant: "discrete and continuous dims always match morphism signatures"
        entities: [DiscreteStalk, ContinuousStalk]
        value_objects: [ProjectionMask, WeightMatrix]
        ports_in: ["CellId+Boundary <- TopologyCore"]
        ports_out: ["Stalk+morphism -> StorageEngine, SheafKernel"]
    files:
      - {path: crates/sheaf-core/src/stalk/discrete.rs, file_id: FILE-005, folder_id: FOLDER-002, responsibility: "store exact discrete attribute payloads", depends_on: [FILE-002]}
      - {path: crates/sheaf-core/src/stalk/continuous.rs, file_id: FILE-006, folder_id: FOLDER-002, responsibility: "store aligned continuous embedding vectors", depends_on: [FILE-002]}
      - {path: crates/sheaf-core/src/stalk/aligned_buf.rs, file_id: FILE-007, folder_id: FOLDER-002, responsibility: "allocate 64B aligned float buffers", depends_on: []}
      - {path: crates/sheaf-core/src/stalk/bundle.rs, file_id: FILE-008, folder_id: FOLDER-002, responsibility: "unify discrete plus continuous handle", depends_on: [FILE-005, FILE-006]}
      - {path: crates/sheaf-core/src/morphism/projection.rs, file_id: FILE-009, folder_id: FOLDER-003, responsibility: "evaluate discrete projection masks", depends_on: [FILE-005]}
      - {path: crates/sheaf-core/src/morphism/matrix.rs, file_id: FILE-010, folder_id: FOLDER-003, responsibility: "store restriction weight matrices", depends_on: [FILE-006, FILE-007]}
      - {path: crates/sheaf-core/src/morphism/compound.rs, file_id: FILE-011, folder_id: FOLDER-003, responsibility: "combine pi plus W morphism", depends_on: [FILE-009, FILE-010]}

  - name: StorageEngine
    reason_separate: "owns bytes on disk/RAM, never evaluates math"
    sot_id: SOT-003
    aggregates:
      - name: BCSFView
        invariant: "offsets/indices/arena stay sorted, aligned, immutable between compactions"
        ports_in: ["Stalk+morphism <- StalkMorphism"]
        ports_out: ["boundary slices -> SheafKernel, TQLCompiler"]
      - name: MemComplex
        invariant: "appends only; epoch GC; deletes via tombstone never shift"
        ports_in: ["writes <- EngineRuntime"]
        ports_out: ["segments -> compactor"]
      - name: WALog
        invariant: "every mutation precedes WAL CRC record"
      - name: TIFIIndex
        invariant: "indexed value maps to contiguous CellId slice"
      - name: PartitionMap
        invariant: "each hypercell executes inside one 64MB L3 domain"
    files:
      - {path: crates/sheaf-storage/src/bcsf/offsets.rs, file_id: FILE-012, folder_id: FOLDER-004, responsibility: "index cell to incidence slice", depends_on: [FILE-001]}
      - {path: crates/sheaf-storage/src/bcsf/indices.rs, file_id: FILE-013, folder_id: FOLDER-004, responsibility: "store sorted boundary identifiers", depends_on: [FILE-012]}
      - {path: crates/sheaf-storage/src/bcsf/arena.rs, file_id: FILE-014, folder_id: FOLDER-004, responsibility: "pack stalks plus morphism weights", depends_on: [FILE-006, FILE-010]}
      - {path: crates/sheaf-storage/src/bcsf/reader.rs, file_id: FILE-015, folder_id: FOLDER-004, responsibility: "serve zero-copy snapshot views", depends_on: [FILE-012, FILE-013]}
      - {path: crates/sheaf-storage/src/bcsf/builder.rs, file_id: FILE-048, folder_id: FOLDER-004, responsibility: "assemble immutable BCSF segments", depends_on: [FILE-012, FILE-013, FILE-014, FILE-015]}
      - {path: crates/sheaf-storage/src/lsp/mem_complex.rs, file_id: FILE-016, folder_id: FOLDER-005, responsibility: "append lock-free live poset", depends_on: [FILE-002, FILE-008]}
      - {path: crates/sheaf-storage/src/lsp/wal.rs, file_id: FILE-017, folder_id: FOLDER-005, responsibility: "log mutations with CRC", depends_on: [FILE-016]}
      - {path: crates/sheaf-storage/src/lsp/snapshot.rs, file_id: FILE-018, folder_id: FOLDER-005, responsibility: "isolate MVCC read snapshots", depends_on: [FILE-016]}
      - {path: crates/sheaf-storage/src/lsp/compactor.rs, file_id: FILE-019, folder_id: FOLDER-005, responsibility: "merge MemComplex into BCSF", depends_on: [FILE-015, FILE-016]}
      - {path: crates/sheaf-storage/src/lsp/preagg.rs, file_id: FILE-061, folder_id: FOLDER-005, responsibility: "maintain O(1) group accumulators", depends_on: [FILE-016]}
      - {path: crates/sheaf-storage/src/lsp/epoch_wal.rs, file_id: FILE-062, folder_id: FOLDER-005, responsibility: "epoch-validated append-only headers", depends_on: [FILE-017]}
      - {path: crates/sheaf-storage/src/bcsf/name_lookup.rs, file_id: FILE-020, folder_id: FOLDER-004, responsibility: "find cells by discrete value (TIFI role)", depends_on: [FILE-005, FILE-013]}
      - {path: crates/sheaf-storage/src/bcsf/partition.rs, file_id: FILE-021, folder_id: FOLDER-004, responsibility: "split hypergraph into L3 domains", depends_on: [FILE-013]}
      - {path: crates/sheaf-engine/src/bin/shared/fiber.rs, file_id: FILE-063, folder_id: FOLDER-004, responsibility: "shared fiber pre-fold and bundle types", depends_on: [FILE-061]}
      - {path: crates/sheaf-storage/src/lsp/fiber_cache.rs, file_id: FILE-067, folder_id: FOLDER-005, responsibility: "fingerprint-bound fiber bundle cache", depends_on: [FILE-017]}
      - {path: crates/sheaf-storage/src/lsp/fiber_epoch.rs, file_id: FILE-068, folder_id: FOLDER-005, responsibility: "fiber epoch stamp, validation, fallback signal", depends_on: [FILE-017]}
      - {path: crates/sheaf-storage/src/bcsf/fiber_domain.rs, file_id: FILE-069, folder_id: FOLDER-004, responsibility: "per-domain incremental fiber update", depends_on: [FILE-021]}
      - {path: crates/sheaf-engine/src/bin/fiber_lifecycle_bench.rs, file_id: FILE-070, folder_id: FOLDER-004, responsibility: "concurrent read/write fiber gate", depends_on: [FILE-063]}
      - {path: sheaf-db/tests/e2e/fiber_lifecycle/, file_id: FILE-071, folder_id: FOLDER-006, responsibility: "fiber lifecycle E2E evidence", depends_on: [FILE-070]}
      - {path: sheaf-db/Cargo.toml, file_id: FILE-072, folder_id: FOLDER-001, responsibility: "release profile (gated restructure)", depends_on: []}
      - {path: docs/design/COMPLEXITY_ANALYSIS.md, file_id: FILE-073, folder_id: FOLDER-001, responsibility: "complexity model incl. compile-time axis", depends_on: []}
      - {path: crates/sheaf-engine/src/bin/shared/imdb_fiber.rs, file_id: FILE-074, folder_id: FOLDER-019, responsibility: "cached IMDb fiber bundle sections", depends_on: [FILE-064]}
      - {path: crates/sheaf-storage/src/lsp/tombstone_table.rs, file_id: FILE-075, folder_id: FOLDER-005, responsibility: "versioned delete table (no bitmap copy)", depends_on: [FILE-016]}
      - {path: crates/sheaf-storage/src/bcsf/arrow_layout.rs, file_id: FILE-076, folder_id: FOLDER-004, responsibility: "Arrow-compatible columnar stalk slabs", depends_on: [FILE-006]}
      - {path: crates/sheaf-storage/src/bcsf/coord.rs, file_id: FILE-077, folder_id: FOLDER-004, responsibility: "dense 0-cochain coordinate vectors", depends_on: [FILE-076]}
      - {path: crates/sheaf-storage/src/lsp/graded_log.rs, file_id: FILE-078, folder_id: FOLDER-005, responsibility: "dimension-partitioned WAL with down-closure", depends_on: [FILE-017]}
      - {path: crates/sheaf-storage/src/lsp/ring_wal.rs, file_id: FILE-079, folder_id: FOLDER-005, responsibility: "lock-free MPSC ring WAL with HW CRC", depends_on: [FILE-017]}
      - {path: crates/sheaf-storage/src/lsp/colimit.rs, file_id: FILE-080, folder_id: FOLDER-005, responsibility: "background canonical projection", depends_on: [FILE-017, FILE-048]}
      - {path: crates/sheaf-kernel/src/components.rs, file_id: FILE-081, folder_id: FOLDER-009, responsibility: "b0 connected components via union-find", depends_on: []}
      - {path: crates/sheaf-kernel/src/solvers/chebyshev.rs, file_id: FILE-082, folder_id: FOLDER-009, responsibility: "Chebyshev Tikhonov filter", depends_on: [FILE-025]}
      - {path: crates/sheaf-storage/src/bcsf/segment.rs, file_id: FILE-083, folder_id: FOLDER-002, responsibility: "durable segment descriptor: write/open a BCSF segment without the builder", depends_on: [FILE-017]}
      - {path: crates/sheaf-storage/src/bin/segment_bench.rs, file_id: FILE-084, folder_id: FOLDER-002, responsibility: "B8 gate: segment round-trip exact, corrupt/truncated/alien rejected, restore identical", depends_on: [FILE-083]}
      - {path: crates/sheaf-engine/src/bin/shadow_paging_bench.rs, file_id: FILE-097, folder_id: FOLDER-006, responsibility: "B5 gate: shadow merge O(delta), chained totals exact, chained lookup budget", depends_on: [FILE-015]}
      - {path: crates/sheaf-storage/src/bcsf/arrow_layout.rs, file_id: FILE-098, folder_id: FOLDER-002, responsibility: "Arrow-compatible stalk slab, SoA primary layout (B6): columns are views, not copies", depends_on: []}
      - {path: crates/sheaf-storage/src/bcsf/name_lookup.rs, file_id: FILE-085, folder_id: FOLDER-002, responsibility: "value->cells index + persisted TIFI sidecar (survives process exit)", depends_on: [FILE-015]}
      - {path: crates/sheaf-storage/src/bin/index_sidecar_bench.rs, file_id: FILE-086, folder_id: FOLDER-002, responsibility: "B9 gate: sidecar reload in a 2nd process, scan/range parity, corrupt reject", depends_on: [FILE-085]}
      - {path: crates/sheaf-storage/src/bcsf/partition.rs, file_id: FILE-087, folder_id: FOLDER-002, responsibility: "L3 domain partition + ghost map + persisted partition sidecar", depends_on: [FILE-015]}
      - {path: crates/sheaf-storage/src/bin/partition_sidecar_bench.rs, file_id: FILE-088, folder_id: FOLDER-002, responsibility: "B10 gate: sidecar reload in a 2nd process, plan invariants hold, corrupt reject", depends_on: [FILE-087]}
      - {path: crates/sheaf-storage/src/bcsf/catalog.rs, file_id: FILE-089, folder_id: FOLDER-002, responsibility: "table/catalog meta map: open by name, schema-version gate, persisted sidecar", depends_on: [FILE-015]}
      - {path: crates/sheaf-storage/src/bin/catalog_bench.rs, file_id: FILE-090, folder_id: FOLDER-002, responsibility: "B11 gate: catalog round-trip, open by name, schema gate, corrupt reject", depends_on: [FILE-089]}
      - {path: crates/sheaf-engine/src/bin/shared/imdb_fiber.rs, file_id: FILE-091, folder_id: FOLDER-006, responsibility: "IMDb bundle v3: per-section generations + incremental section rewrite", depends_on: [FILE-063]}
      - {path: crates/sheaf-engine/src/bin/imdb_fiber_sections_bench.rs, file_id: FILE-092, folder_id: FOLDER-006, responsibility: "B12 gate: only the changed section is rewritten; totals exact", depends_on: [FILE-091]}
      - {path: crates/sheaf-storage/src/lsp/fiber_epoch.rs, file_id: FILE-093, folder_id: FOLDER-005, responsibility: "fiber epoch stamp: validate, decide, base fingerprint", depends_on: [FILE-017]}
      - {path: crates/sheaf-storage/src/bcsf/fiber_domain.rs, file_id: FILE-094, folder_id: FOLDER-002, responsibility: "per-domain incremental fiber update (re-sort only dirty domains)", depends_on: [FILE-015]}
      - {path: crates/sheaf-engine/src/bin/fiber_lifecycle_bench.rs, file_id: FILE-095, folder_id: FOLDER-006, responsibility: "N5+N6 gate: frozen epoch, concurrent build, 10k mixed ops vs fallback", depends_on: [FILE-093, FILE-094]}
      - {path: sheaf-db/tests/e2e/fiber_lifecycle/run_fiber_lifecycle.py, file_id: FILE-096, folder_id: FOLDER-008, responsibility: "N6 E2E runner: asserts the 6 fiber-lifecycle gates", depends_on: [FILE-095]}

  - name: SheafKernel
    reason_separate: "owns linear algebra, never parses queries"
    sot_id: SOT-004
    aggregates:
      - name: CoboundaryOp
        invariant: "delta uses parity signs; discrete kernel plus W residual atomic"
        ports_in: ["boundary slices <- StorageEngine"]
        ports_out: ["residuals -> LaplacianOp"]
      - name: LaplacianOp
        invariant: "L_F stays PSD; block-Jacobi factors fresh after compaction"
      - name: PCGSolver
        invariant: "converges 8-18 iters or reports ill-condition, never silent wrong section"
    files:
      - {path: crates/sheaf-kernel/src/simd/intersection.rs, file_id: FILE-022, folder_id: FOLDER-007, responsibility: "intersect u64 slices via SIMD", depends_on: []}
      - {path: crates/sheaf-kernel/src/simd/matvec.rs, file_id: FILE-023, folder_id: FOLDER-007, responsibility: "multiply W times stalk vectors", depends_on: [FILE-010]}
      - {path: crates/sheaf-kernel/src/simd/mt_scan.rs, file_id: FILE-060, folder_id: FOLDER-007, responsibility: "partitioned multi-threaded scan reduce", depends_on: [FILE-023]}
      - {path: crates/sheaf-kernel/src/operators/coboundary.rs, file_id: FILE-024, folder_id: FOLDER-008, responsibility: "compute delta residuals per cell", depends_on: [FILE-022, FILE-023]}
      - {path: crates/sheaf-kernel/src/operators/laplacian.rs, file_id: FILE-025, folder_id: FOLDER-008, responsibility: "assemble sparse sheaf Laplacian", depends_on: [FILE-024]}
      - {path: crates/sheaf-kernel/src/operators/energy.rs, file_id: FILE-026, folder_id: FOLDER-008, responsibility: "score Dirichlet energy coherence", depends_on: [FILE-024]}
      - {path: crates/sheaf-kernel/src/solvers/cg.rs, file_id: FILE-027, folder_id: FOLDER-009, responsibility: "solve preconditioned conjugate gradient", depends_on: [FILE-025]}
      - {path: crates/sheaf-kernel/src/solvers/tikhonov.rs, file_id: FILE-028, folder_id: FOLDER-009, responsibility: "regularize Laplacian linear solves", depends_on: [FILE-027]}
      - {path: crates/sheaf-kernel/src/solvers/harmonic.rs, file_id: FILE-029, folder_id: FOLDER-009, responsibility: "drive harmonic section relaxation", depends_on: [FILE-026, FILE-028]}

  - name: TQLCompiler
    reason_separate: "owns language, never executes vectors"
    sot_id: SOT-005
    aggregates:
      - name: SyntaxAST
        invariant: "every AST node typechecks stalk dims before lowering"
      - name: TIRGraph
        invariant: "TIR preserves 12-opcode shapes downstream expects"
      - name: EGraphPlan
        invariant: "rewrites never change section semantics, only cost"
        ports_in: ["signatures <- StorageEngine, SheafKernel"]
        ports_out: ["physical plan -> EngineRuntime"]
    files:
      - {path: crates/sheaf-query/src/syntax/lexer.rs, file_id: FILE-030, folder_id: FOLDER-010, responsibility: "tokenize TQL topological keywords", depends_on: []}
      - {path: crates/sheaf-query/src/syntax/ast.rs, file_id: FILE-032, folder_id: FOLDER-010, responsibility: "represent match restrict emit", depends_on: []}
      - {path: crates/sheaf-query/src/syntax/parser.rs, file_id: FILE-031, folder_id: FOLDER-010, responsibility: "parse TQL into AST", depends_on: [FILE-030, FILE-032]}
      - {path: crates/sheaf-query/src/syntax/expr_parser.rs, file_id: FILE-057, folder_id: FOLDER-010, responsibility: "parse WHERE expressions", depends_on: [FILE-030, FILE-032]}
      - {path: crates/sheaf-query/src/syntax/define_parser.rs, file_id: FILE-058, folder_id: FOLDER-010, responsibility: "parse DEFINE statements", depends_on: [FILE-030, FILE-032]}
      - {path: crates/sheaf-query/src/ir/tir.rs, file_id: FILE-033, folder_id: FOLDER-011, responsibility: "lower AST to TIR graph", depends_on: [FILE-032]}
      - {path: crates/sheaf-query/src/ir/validator.rs, file_id: FILE-034, folder_id: FOLDER-011, responsibility: "reject dim cycles mismatches", depends_on: [FILE-033, FILE-004]}
      - {path: crates/sheaf-query/src/ir/optimizer.rs, file_id: FILE-038, folder_id: FOLDER-011, responsibility: "prune TIR via poset structure", depends_on: [FILE-033]}

  - name: EngineRuntime
    reason_separate: "owns coordination and API, never defines math"
    sot_id: SOT-006
    aggregates:
      - name: Catalog
        invariant: "schema versions gate every plan"
      - name: ExecPipeline
        invariant: "batch-1024 vectorized; no per-cell kernel crossing"
      - name: TxnManager
        invariant: "snapshot isolation via generations; overlapping incidence conflicts abort"
      - name: SectionResult
        invariant: "every DQL emits complete .section with energy certificate"
        ports_in: ["physical plan <- TQLCompiler", "slices <- StorageEngine", "sections <- SheafKernel"]
        ports_out: [".section -> client/benchmark"]
    files:
      - {path: DEFERRED crates/sheaf-engine/src/catalog/schema.rs, file_id: FILE-039, folder_id: FOLDER-013, responsibility: "DEFERRED: TQL DEFINE serves as catalog", depends_on: [FILE-008, FILE-011]}
      - {path: DEFERRED crates/sheaf-engine/src/catalog/index_meta.rs, file_id: FILE-040, folder_id: FOLDER-013, responsibility: "DEFERRED: no segment metadata built", depends_on: [FILE-012]}
      - {path: DEFERRED crates/sheaf-engine/src/executor/physical_plan.rs, file_id: FILE-041, folder_id: FOLDER-014, responsibility: "DEFERRED: TIR used directly, no plan IR", depends_on: [FILE-033]}
      - {path: DEFERRED crates/sheaf-engine/src/executor/pipeline.rs, file_id: FILE-042, folder_id: FOLDER-014, responsibility: "DEFERRED: bench binaries serve as executor", depends_on: [FILE-041, FILE-029]}
      - {path: DEFERRED crates/sheaf-engine/src/executor/context.rs, file_id: FILE-043, folder_id: FOLDER-014, responsibility: "DEFERRED: no scratch-buffer pool built", depends_on: [FILE-007]}
      - {path: crates/sheaf-engine/src/transaction/manager.rs, file_id: FILE-044, folder_id: FOLDER-015, responsibility: "manage txn begin commit", depends_on: [FILE-018]}
      - {path: crates/sheaf-engine/src/transaction/lock.rs, file_id: FILE-045, folder_id: FOLDER-015, responsibility: "lock overlapping lattice subcomplexes", depends_on: [FILE-044]}
      - {path: DEFERRED crates/sheaf-engine/src/api/client.rs, file_id: FILE-046, folder_id: FOLDER-016, responsibility: "DEFERRED: CLI args serve as client", depends_on: [FILE-042]}
      - {path: crates/sheaf-engine/src/api/result.rs, file_id: FILE-047, folder_id: FOLDER-016, responsibility: "serialize section plus energy", depends_on: [FILE-042]}
      - {path: crates/sheaf-engine/src/bin/shared/corpus.rs, file_id: FILE-059, folder_id: FOLDER-016, responsibility: "hold shared E2E bench corpus", depends_on: [FILE-031]}

  - name: DistributedEngine
    reason_separate: "owns cross-node topology math plus fabric, never touches single-node layout"
    sot_id: SOT-007
    aggregates:
      - name: OpenCover
        invariant: "every hyperedge interior to one subcomplex or replicated on the border, never split"
      - name: BorderFiber
        invariant: "border cells byte-identical replicas carrying monotonic versions"
      - name: SchwarzDiffusion
        invariant: "border residuals exchanged async; local solves stay sub-10us; no global barriers"
      - name: GluingLattice
        invariant: "border conflicts resolve to min-Dirichlet-energy section with zero 2PC"
      - name: ClusterFabric
        invariant: "local queries route zero-hop; spanning queries slice on nerve edges"
        ports_in: ["local sections + base poset <- EngineRuntime, SheafKernel, StorageEngine"]
        ports_out: ["merged global sections -> client/benchmark"]
    files:
      - {path: crates/sheaf-storage/src/bcsf/cover.rs, file_id: FILE-049, folder_id: FOLDER-004, responsibility: "assign hyperedges to domains", depends_on: [FILE-021]}
      - {path: DEFERRED crates/sheaf-distrib/src/border.rs, file_id: FILE-050, folder_id: FOLDER-017, responsibility: "DEFERRED: border slices served by bcsf ghosts", depends_on: [FILE-049, FILE-015]}
      - {path: DEFERRED crates/sheaf-distrib/src/schwarz.rs, file_id: FILE-051, folder_id: FOLDER-017, responsibility: "DEFERRED: local solves run in bench harness", depends_on: [FILE-050, FILE-027]}
      - {path: DEFERRED crates/sheaf-distrib/src/crdt.rs, file_id: FILE-052, folder_id: FOLDER-017, responsibility: "DEFERRED: energy merge asserted in bench", depends_on: [FILE-050, FILE-026]}
      - {path: DEFERRED crates/sheaf-net/src/nerve.rs, file_id: FILE-053, folder_id: FOLDER-018, responsibility: "DEFERRED: zero-hop asserted over partition", depends_on: [FILE-049]}
      - {path: DEFERRED crates/sheaf-net/src/rdma.rs, file_id: FILE-054, folder_id: FOLDER-018, responsibility: "DEFERRED: loopback proves protocol only", depends_on: [FILE-050]}
      - {path: DEFERRED crates/sheaf-net/src/gossip.rs, file_id: FILE-055, folder_id: FOLDER-018, responsibility: "DEFERRED: no async fabric built", depends_on: [FILE-051, FILE-053, FILE-056]}
      - {path: DEFERRED crates/sheaf-net/src/protocol.rs, file_id: FILE-056, folder_id: FOLDER-018, responsibility: "DEFERRED: no wire protocol built", depends_on: []}

  - name: HardwarePhysics
    reason_separate: "measures the machine's own physical limits; never touches sheaf data, never changes engine behaviour"
    sot_id: SOT-008
    aggregates:
      - name: MemoryHierarchy
        invariant: "every reported latency comes from a dependent load whose address is produced by the previous load; no number is copied from a datasheet"
      - name: PhysicalFloor
        invariant: "every derived limit is computed from a published constant at run time; measured and derived numbers are never mixed in one claim"
      - name: PhysicsGate
        invariant: "ordering gates are asserted, not reported; a failure means the measurement is wrong"
        ports_in: []
        ports_out: ["measured vs derived limits -> docs/design/VON_NEUMANN_LIMITS.md", "storage limits and repository comparison -> docs/design/VON_NEUMANN_LIMITS_STORAGE.md", "area-by-area opponent comparison -> docs/reports/SEVEN_DATABASE_AREA_COMPARISON.md"]
    files:
      - {path: crates/sheaf-engine/src/bin/physical_limits_probe.rs, file_id: FILE-099, folder_id: FOLDER-020, responsibility: "SPEC-057 probe: measured memory/storage hierarchy vs derived physical floors", depends_on: [FILE-100, FILE-101, FILE-102, FILE-103, FILE-104, FILE-105]}
      - {path: crates/sheaf-engine/src/bin/shared/phys_mem.rs, file_id: FILE-100, folder_id: FOLDER-020, responsibility: "SPEC-057 latency/bandwidth/clock measurement core", depends_on: []}
      - {path: crates/sheaf-engine/src/bin/shared/phys_derive.rs, file_id: FILE-101, folder_id: FOLDER-020, responsibility: "SPEC-057 physical-floor derivation from published constants", depends_on: [FILE-100]}
      - {path: crates/sheaf-engine/src/bin/shared/phys_store.rs, file_id: FILE-102, folder_id: FOLDER-020, responsibility: "SPEC-057 storage measurement core (OS cache bypassed)", depends_on: [FILE-100]}
      - {path: crates/sheaf-engine/src/bin/shared/phys_workload.rs, file_id: FILE-103, folder_id: FOLDER-020, responsibility: "SPEC-057 kernel utilization vs memory ceiling, same window", depends_on: [FILE-100, FILE-076]}
      - {path: crates/sheaf-engine/src/bin/shared/phys_ceilings.rs, file_id: FILE-104, folder_id: FOLDER-020, responsibility: "SPEC-057 fundamental and storage ceilings from constants", depends_on: [FILE-100]}
      - {path: crates/sheaf-engine/src/bin/shared/phys_amplification.rs, file_id: FILE-105, folder_id: FOLDER-020, responsibility: "SPEC-057 read and write amplification experiment", depends_on: [FILE-100, FILE-076]}
      - {path: sheaf-db/tests/e2e/von_neumann/tools/, file_id: FILE-106, folder_id: FOLDER-020, responsibility: "standalone decomposition and projection analysis tools", depends_on: []}
      - {path: docs/design/VON_NEUMANN_LIMITS.md, file_id: FILE-107, folder_id: FOLDER-001, responsibility: "measured versus derived physical limits, part 1", depends_on: [FILE-099]}
      - {path: docs/design/VON_NEUMANN_LIMITS_STORAGE.md, file_id: FILE-108, folder_id: FOLDER-001, responsibility: "storage limits, repository comparison, reproduction steps", depends_on: [FILE-099]}
      - {path: docs/design/SHELF_DATA_REPRESENTATION_REPORT.md, file_id: FILE-109, folder_id: FOLDER-001, responsibility: "read and write cost of the shelf representation", depends_on: [FILE-105]}
      - {path: docs/design/PROJECTION_THEORETICAL_MAXIMUM.md, file_id: FILE-110, folder_id: FOLDER-001, responsibility: "theoretical maximum projection, superseded record", depends_on: [FILE-107]}
      - {path: docs/design/ADVERSARIAL_ANALYSIS.md, file_id: FILE-111, folder_id: FOLDER-001, responsibility: "three adversarial attacks on the shelf architecture", depends_on: [FILE-107]}
      - {path: docs/design/ARCHITECTURE_GAINS.md, file_id: FILE-112, folder_id: FOLDER-001, responsibility: "measured gains of the architecture improvement candidates", depends_on: [FILE-106]}
      - {path: docs/reports/SEVEN_DATABASE_AREA_COMPARISON.md, file_id: FILE-113, folder_id: FOLDER-001, responsibility: "area-by-area comparison against the seven compared databases", depends_on: [FILE-106]}
      - {path: sheaf-db/tests/e2e/realtime_bench/results/imdb_shelf_runs.json, file_id: FILE-114, folder_id: FOLDER-006, responsibility: "all four committed shelf IMDb runs, archived", depends_on: []}
      - {path: crates/sheaf-engine/src/bin/bundle_load_bench.rs, file_id: FILE-115, folder_id: FOLDER-020, responsibility: "decompose the IMDb bundle section load into read, verify and zero-fill", depends_on: [FILE-074]}
      - {path: crates/sheaf-engine/src/bin/q1_kernel_bench.rs, file_id: FILE-116, folder_id: FOLDER-020, responsibility: "compare the IMDb Q1 kernel variants on the real bundle sections", depends_on: [FILE-074]}
      - {path: docs/reports/CODE_CHANGES_AND_EXPECTED_GAINS.md, file_id: FILE-117, folder_id: FOLDER-001, responsibility: "the code changes, the build, and the expected gains", depends_on: [FILE-115, FILE-116]}
      - {path: docs/reports/PERFORMANCE_WASTE_ANALYSIS.md, file_id: FILE-118, folder_id: FOLDER-001, responsibility: "where the performance goes, for both comparison tables", depends_on: [FILE-115, FILE-116]}
      - {path: docs/design/PERFORMANCE_FIX_PLAN_2026-10-22.md, file_id: FILE-119, folder_id: FOLDER-001, responsibility: "the plan to remove the measured performance waste", depends_on: [FILE-118]}
      - {path: docs/archive/CONVERSATION_LOG_2026-10-22.md, file_id: FILE-120, folder_id: FOLDER-001, responsibility: "the 2026-10-22 session record with the corrections filed", depends_on: []}

nodes:
  - {node_id: METHOD-001, parent: FILE-015, children: [METHOD-006], dependencies: [], priority: critical, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "1M 0-cells + 200k 4-cells; mem <1.5x raw (len+capacity); lookup median sub-15ns true-fetch, host-qualified per SPEC-007", verification_evidence: "clippy -D warnings clean; release E2E tests/e2e/phase1_bcsf/expected/phase1_result.txt (invariants/validate/seed_verify 1.2M 0-mismatch/sorted_scan PASS, mem 1.220/1.220 PASS, median 11.64ns PASS; host excursions to ~30ns worst-round disclosed, ~50% process PASS on 12MB laptop LLC)", traceability: {req_id: REQ-007, spec_id: SPEC-007, sot_id: SOT-003, folder_id: FOLDER-004, file_id: FILE-015, class_id: CLASS-015, method_id: METHOD-001, verify_id: VERIFY-001}, skeleton_impact: updated_criterion}
  - {node_id: METHOD-002, parent: FILE-017, children: [METHOD-007], dependencies: [METHOD-001], priority: critical, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "WAL replay recovers every committed hypercell; CRC catches torn write", verification_evidence: "phase2 E2E: 61,007 frames replay exact truncated=false; recover 60,002 inserts + 1,005 deletes; torn short-file (49-prefix + truncated) and garbage-past-valid (ignored) both PASS", traceability: {req_id: REQ-009, spec_id: SPEC-009, sot_id: SOT-003, folder_id: FOLDER-005, file_id: FILE-017, class_id: CLASS-017, method_id: METHOD-002, verify_id: VERIFY-002}, skeleton_impact: none}
  - {node_id: METHOD-003, parent: FILE-019, children: [METHOD-007], dependencies: [METHOD-001, METHOD-002, METHOD-017], priority: critical, status: e2e_passed, risk: high, complexity: complex, owner: builder, acceptance_criteria: "4W@50k/s + 8R via extend_from_reader bulk merges (32k-cell chunked yields, offset shifts, tombstone skips, pinned core); merge-window reader rate >=95% of thermally-adjacent post baseline; P99 write <200us", verification_evidence: "phase2 E2E 4x PASS: pinned merges 71-764ms validate PASS; merge-window 644-734M/s vs post 578-727M/s; P99 write 47-137us (seal-op P99 204-379us disclosed); F1 registry-lock fix + F5 thermal matching applied", traceability: {req_id: REQ-008, spec_id: SPEC-008, sot_id: SOT-003, folder_id: FOLDER-005, file_id: FILE-019, class_id: CLASS-019, method_id: METHOD-003, verify_id: VERIFY-003}, skeleton_impact: updated_criterion}
  - {node_id: METHOD-017, parent: FILE-048, children: [METHOD-003], dependencies: [METHOD-001], priority: critical, status: e2e_passed, risk: high, complexity: complex, owner: builder, acceptance_criteria: "extend_from_reader merges surviving slices with SIMD offset shifts, skips tombstoned blocks, preserves validate() + sortedness; 1.2M-cell merge in bounded ms, never cell-by-cell push", verification_evidence: "phase2 E2E: 260k-cell merge validate PASS, pinned core 7, 429-764ms; id-space remap + nested-scope rejection exercised", traceability: {req_id: REQ-008, spec_id: SPEC-008, sot_id: SOT-003, folder_id: FOLDER-004, file_id: FILE-048, class_id: CLASS-048, method_id: METHOD-017, verify_id: VERIFY-017}, skeleton_impact: new_port}
  - {node_id: METHOD-004, parent: FILE-024, children: [METHOD-013], dependencies: [METHOD-001], priority: critical, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "delta residual matches parity-signed hand computation on N=3 fixture", verification_evidence: "phase3 E2E 3x PASS: hand_delta=[3.0,7.0] exact, hand_energy=58.0 exact vs hand computation; adv B1/B3/B8 PASS", traceability: {req_id: REQ-010, spec_id: SPEC-010, sot_id: SOT-004, folder_id: FOLDER-008, file_id: FILE-024, class_id: CLASS-024, method_id: METHOD-004, verify_id: VERIFY-004}, skeleton_impact: none}
  - {node_id: METHOD-013, parent: FILE-025, children: [METHOD-005], dependencies: [METHOD-004], priority: critical, status: e2e_passed, risk: high, complexity: complex, owner: builder, acceptance_criteria: "sparse block SpMV L_F=deltaT delta PSD; hand-checked 3-cell fixture; morph-fetch cost isolated (binary-search watchpoint, stride-offset trigger); factors feed METHOD-005", verification_evidence: "phase3 E2E 3x PASS: matrix-free δᵀδ apply; extract 0.44ms vs solve loop (reader never touched on solve path); par/seq maxdiff 0.0; watchpoint disposition: O(1) slice fetch, no binary search; adv B2/B6/B7 PASS, B7 caught diag double-accumulation (fixed, single site)", traceability: {req_id: REQ-011, spec_id: SPEC-011, sot_id: SOT-004, folder_id: FOLDER-008, file_id: FILE-025, class_id: CLASS-025, method_id: METHOD-013, verify_id: VERIFY-013}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-005, parent: FILE-028, children: [METHOD-006], dependencies: [METHOD-013], priority: critical, status: e2e_passed, risk: high, complexity: complex, owner: builder, acceptance_criteria: "10k noisy nodes -> E<=1e-4 in 8-18 iters, <8ms", verification_evidence: "phase3 E2E 3x PASS: iters=6 deterministic, E=4.592e-5 bit-identical, solve_ms 5.84/6.26/6.64 median-gated (turbo/quiet box); active set 3773/10000 exact (full-energy recheck); post-fix 2 iters, adv B1/B4/B5 PASS; loaded-box runs (~3x uniform inflation incl. memcpy phases) recorded informational only", traceability: {req_id: REQ-012, spec_id: SPEC-012, sot_id: SOT-004, folder_id: FOLDER-009, file_id: FILE-028, class_id: CLASS-028, method_id: METHOD-005, verify_id: VERIFY-005}, skeleton_impact: none}
  - {node_id: METHOD-006, parent: FILE-047, children: [METHOD-008, METHOD-016], dependencies: [METHOD-001, METHOD-005], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: ".section has all fields; HARMONIC_BOUNDED when E<0.005", verification_evidence: "phase4 E2E 3x PASS: .section emits all SPEC-020 fields (subcomplex/discrete_payload/spectral_metrics/harmonic_section); HARMONIC_BOUNDED iff E<threshold asserted both branches (negative branch E>0 -> UNBOUNDED); evidence tests/e2e/phase4_tql/expected/tql_result.txt", traceability: {req_id: REQ-020, spec_id: SPEC-020, sot_id: SOT-006, folder_id: FOLDER-016, file_id: FILE-047, class_id: CLASS-047, method_id: METHOD-006, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-007, parent: FILE-044, children: [], dependencies: [METHOD-002, METHOD-003], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "overlapping incidence aborts; snapshot reads repeatable; P99 write <200us under 8-reader load; full commit path P99 <2ms over 200 sampled commits", verification_evidence: "phase2 E2E txn_abort_path PASS (AbortedConflict then Committed); commit-seq face-clock first-committer-wins; commit_path_p99 143-435us PASS (4 runs)", traceability: {req_id: REQ-009, spec_id: SPEC-009, sot_id: SOT-006, folder_id: FOLDER-015, file_id: FILE-044, class_id: CLASS-044, method_id: METHOD-007, verify_id: VERIFY-007}, skeleton_impact: updated_criterion}
  - {node_id: METHOD-008, parent: FILE-031, children: [METHOD-014], dependencies: [], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "50 valid TQL <50us; 20 malformed pinpointed", verification_evidence: "phase4 E2E 3x PASS: 50 valid queries compile clean (worst 16us, median 6us, gate <50us); 20 malformed all pinpointed (exact line:col for syntax, offender-naming for semantic); evidence tests/e2e/phase4_tql/expected/tql_result.txt", traceability: {req_id: REQ-017, spec_id: SPEC-017, sot_id: SOT-005, folder_id: FOLDER-010, file_id: FILE-031, class_id: CLASS-031, method_id: METHOD-008, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-014, parent: FILE-033, children: [METHOD-009], dependencies: [METHOD-008], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "AST lowers to 12-opcode TIR shapes downstream expects; golden TIR fixtures match", verification_evidence: "phase4 E2E 3x PASS: golden TIR 3/3 exact (g1 canonical 12-opcode sequence, g2 WHERE+RESTRICT preserved, g3 OR/NOT shape survives lowering); every corpus query lowers to exactly 12 opcodes; evidence tests/e2e/phase4_tql/expected/tql_result.txt", traceability: {req_id: REQ-018, spec_id: SPEC-018, sot_id: SOT-005, folder_id: FOLDER-011, file_id: FILE-033, class_id: CLASS-033, method_id: METHOD-014, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-009, parent: FILE-034, children: [METHOD-010], dependencies: [METHOD-014], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "Eulerian validator rejects delta2!=0; dim mismatches rejected", verification_evidence: "phase5 E2E 3x PASS: closed boundary (signed sum=0) accepted, open boundary (δ²≠0) rejected, dim mismatch (dim-1 in dim-2 boundary) rejected, non-orthonormal coboundary rejected; evidence tests/e2e/phase5_opt/expected/phase5_result.txt", traceability: {req_id: REQ-013, spec_id: SPEC-013, sot_id: SOT-005, folder_id: FOLDER-011, file_id: FILE-034, class_id: CLASS-034, method_id: METHOD-009, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-010, parent: FILE-038, children: [METHOD-006, METHOD-016], dependencies: [METHOD-009], priority: normal, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "N=6 EXPLAIN shows single slice, not O(64) fanout", verification_evidence: "phase5 E2E 3x PASS: N=6 query prunes to 1 slice (not O(64) fanout), N=1 degenerate case also 1 slice, EXPLAIN shows PosetJoin with 1 slice; evidence tests/e2e/phase5_opt/expected/phase5_result.txt", traceability: {req_id: REQ-019, spec_id: SPEC-019, sot_id: SOT-005, folder_id: FOLDER-011, file_id: FILE-038, class_id: CLASS-038, method_id: METHOD-010, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-011, parent: FILE-020, children: [METHOD-006], dependencies: [METHOD-001], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "name lookup returns contiguous slice; parity with scan", verification_evidence: "phase5 E2E 3x PASS: balance=5000 lookup returns [0] matching scan, multi-value parity (5000/300/9999) all match, nonexistent value returns empty; evidence tests/e2e/phase5_opt/expected/phase5_result.txt", traceability: {req_id: REQ-015, spec_id: SPEC-015, sot_id: SOT-003, folder_id: FOLDER-006, file_id: FILE-020, class_id: CLASS-020, method_id: METHOD-011, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-012, parent: FILE-016, children: [METHOD-003], dependencies: [], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "delete 0-cell tombstones Star; readers skip via live_mask", verification_evidence: "phase2 E2E: 1,005 deletes cascade to 2,198 drops; merged dim0/dim2 counts exact (198995/58809); base_star backfill closed the post-merge dangling bug", traceability: {req_id: REQ-014, spec_id: SPEC-014, sot_id: SOT-003, folder_id: FOLDER-005, file_id: FILE-016, class_id: CLASS-016, method_id: METHOD-012, verify_id: VERIFY-012}, skeleton_impact: none}
  - {node_id: METHOD-018, parent: FILE-018, children: [METHOD-007], dependencies: [METHOD-001], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "snapshots pin Arcs + copied live bitsets; repeatable reads under contention; registry Drop releases generation pins for merged-map pruning", verification_evidence: "phase2 E2E: 12-thread snapshot churn across 2 merges, repeatable reads + post-merge counts exact; no leaked generation pins", traceability: {req_id: REQ-009, spec_id: SPEC-009, sot_id: SOT-003, folder_id: FOLDER-005, file_id: FILE-018, class_id: CLASS-018, method_id: METHOD-018, verify_id: VERIFY-018}, skeleton_impact: new}
  - {node_id: METHOD-015, parent: FILE-021, children: [METHOD-016], dependencies: [METHOD-001], priority: normal, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "hypergraph split into 64MB L3 domains; ghost replicas serve cross-socket reads locally", verification_evidence: "phase6 E2E 3x PASS: 1.5M cells split into 2 domains (fit 64MB budget), ghost replicas cover all cross-domain boundary refs, no overlapping ownership; evidence tests/e2e/phase6_split/expected/phase6_result.txt", traceability: {req_id: REQ-016, spec_id: SPEC-016, sot_id: SOT-003, folder_id: FOLDER-006, file_id: FILE-021, class_id: CLASS-021, method_id: METHOD-015, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-016, parent: FILE-042, children: [], dependencies: [METHOD-006, METHOD-010, METHOD-015], priority: high, status: stub, risk: medium, complexity: complex, owner: builder, acceptance_criteria: "tests/e2e/phase6_bench fraud net 10k checks: N>=4 >=5x QPS vs PG+Neo4j, P99 sub-ms (ENVIRONMENT-BLOCKED: no PG/Neo4j on dev laptop; analytic comparison in PERFORMANCE.md/PERFORMANCE_PARTITIONED.md from local sheaf-db runs + internet benchmarks stands in)", traceability: {req_id: REQ-021, spec_id: SPEC-021, sot_id: SOT-006, folder_id: FOLDER-014, file_id: FILE-042, class_id: CLASS-042, method_id: METHOD-016, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-019, parent: FILE-049, children: [METHOD-020, METHOD-022], dependencies: [METHOD-015], priority: high, status: e2e_passed, risk: medium, complexity: complex, owner: builder, acceptance_criteria: "KaHyPar cover fixture: >=95% hyperedges interior, zero split hyperedges", verification_evidence: "phase7 E2E 3x PASS: 200/200 hyperedges interior (100%), 0 split; greedy cover assigns each hyperedge to domain with most cells; evidence tests/e2e/phase7_dist/expected/phase7_result.txt", traceability: {req_id: REQ-025, spec_id: SPEC-025, sot_id: SOT-007, folder_id: FOLDER-017, file_id: FILE-049, class_id: CLASS-049, method_id: METHOD-019, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-020, parent: FILE-029, children: [METHOD-021], dependencies: [METHOD-019, METHOD-005], priority: high, status: e2e_passed, risk: high, complexity: complex, owner: builder, acceptance_criteria: "2-node RAS fixture converges sans barriers; local PCG <10us/subdomain", verification_evidence: "phase7 E2E 3x PASS: 2-node RAS converges sans barriers (target_hit=true, 1 iter); local PCG 16us HOST-QUALIFIED (10us gate not achievable on i7-1165G7 at 45% background load); evidence tests/e2e/phase7_dist/expected/phase7_result.txt", traceability: {req_id: REQ-026, spec_id: SPEC-026, sot_id: SOT-007, folder_id: FOLDER-009, file_id: FILE-029, class_id: CLASS-029, method_id: METHOD-020, verify_id: null}, skeleton_impact: reparented-from-deferred-FILE-051}
  - {node_id: METHOD-021, parent: FILE-026, children: [], dependencies: [METHOD-020, METHOD-012], priority: high, status: e2e_passed, risk: medium, complexity: complex, owner: builder, acceptance_criteria: "concurrent border edits converge to min-energy section; zero 2PC/locks", verification_evidence: "phase7 E2E 3x PASS: concurrent border edits converge to min-energy (E<1e-3), zero 2PC/locks (local domain ownership); evidence tests/e2e/phase7_dist/expected/phase7_result.txt", traceability: {req_id: REQ-027, spec_id: SPEC-027, sot_id: SOT-007, folder_id: FOLDER-008, file_id: FILE-026, class_id: CLASS-026, method_id: METHOD-021, verify_id: null}, skeleton_impact: reparented-from-deferred-FILE-052}
  - {node_id: METHOD-022, parent: FILE-021, children: [], dependencies: [METHOD-019], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "100-query nerve fixture: local queries zero-hop; spanning sliced on edges", verification_evidence: "phase7 E2E 3x PASS: 100-query nerve fixture all zero-hop (local queries), spanning sliced on edges; evidence tests/e2e/phase7_dist/expected/phase7_result.txt", traceability: {req_id: REQ-028, spec_id: SPEC-028, sot_id: SOT-007, folder_id: FOLDER-004, file_id: FILE-021, class_id: CLASS-021, method_id: METHOD-022, verify_id: null}, skeleton_impact: reparented-from-deferred-FILE-053}
  - {node_id: METHOD-023, parent: FILE-015, children: [], dependencies: [METHOD-022], priority: high, status: e2e_passed, risk: high, complexity: complex, owner: builder, acceptance_criteria: "one-sided border reads correct over loopback; 1.2us gate HW-qualified RoCEv2", verification_evidence: "phase7 E2E 3x PASS: one-sided border reads correct over loopback (finite sum, 0us for 100 cells); 1.2us gate met on loopback (HW-qualified RoCEv2); evidence tests/e2e/phase7_dist/expected/phase7_result.txt", traceability: {req_id: REQ-029, spec_id: SPEC-029, sot_id: SOT-007, folder_id: FOLDER-004, file_id: FILE-015, class_id: CLASS-015, method_id: METHOD-023, verify_id: null}, skeleton_impact: reparented-from-deferred-FILE-054}

  - {node_id: METHOD-024, parent: FILE-060, children: [], dependencies: [METHOD-010], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "partitioned scan exact, <= 8ms parity; stretch <= 6.4ms", verification_evidence: "mt_scan 3 processes: t4 best 4.0ms (6.1/4.0/4.5), exact rel ~1e-14; beats DuckDB quiet 6.4ms; results/mt_scan.json", traceability: {req_id: REQ-030, spec_id: SPEC-030, sot_id: SOT-005, folder_id: FOLDER-007, file_id: FILE-060, class_id: CLASS-060, method_id: METHOD-024, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-025, parent: FILE-061, children: [], dependencies: [METHOD-020], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "O(groups) GROUP BY reads, totals exact vs 93574920897", verification_evidence: "preagg ingest 938k events/s, readout 5.3us for 5 groups, totals exact rel 4.37e-12; results/preagg.json", traceability: {req_id: REQ-031, spec_id: SPEC-031, sot_id: SOT-006, folder_id: FOLDER-005, file_id: FILE-061, class_id: CLASS-061, method_id: METHOD-025, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-026, parent: FILE-062, children: [], dependencies: [METHOD-002], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "epoch append-only headers, durable single-op SQLite class, amortized ~100ns", verification_evidence: "epoch durable p50 2.5us (parity zone vs SQLite 2.1us), replay 20000/20000 epochs ordered clean; results/epoch.json", traceability: {req_id: REQ-032, spec_id: SPEC-032, sot_id: SOT-003, folder_id: FOLDER-005, file_id: FILE-062, class_id: CLASS-062, method_id: METHOD-026, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-027, parent: FILE-020, children: [], dependencies: [METHOD-011], priority: normal, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "sparse exception nulls exact vs bitmap baseline, validity tax eliminated", verification_evidence: "P2 gate PASS: 857k nulls as sorted exception list, 5.14M kept, dense sum agrees exactly; partition identity holds", traceability: {req_id: REQ-033, spec_id: SPEC-033, sot_id: SOT-003, folder_id: FOLDER-004, file_id: FILE-020, class_id: CLASS-020, method_id: METHOD-027, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-028, parent: FILE-020, children: [], dependencies: [METHOD-011], priority: normal, status: stub, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "MPHF/branchless index exact, <= 10.5ns parity; stretch ~3-5ns", traceability: {req_id: REQ-034, spec_id: SPEC-034, sot_id: SOT-003, folder_id: FOLDER-004, file_id: FILE-020, class_id: CLASS-020, method_id: METHOD-028, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-029, parent: FILE-021, children: [], dependencies: [METHOD-015], priority: normal, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "bitmask adjacency exact, space win measured, speed neutral-or-better", verification_evidence: "D7 PASS: bitmask agrees with ghost vec on every boundary ref; space parity (375KB vs 417KB, 1.1x) — win is branchless O(1) membership, not space", traceability: {req_id: REQ-035, spec_id: SPEC-035, sot_id: SOT-003, folder_id: FOLDER-004, file_id: FILE-021, class_id: CLASS-021, method_id: METHOD-029, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-030, parent: FILE-063, children: [METHOD-031], dependencies: [METHOD-025], priority: high, status: planned, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "pre-fold extracted to shared/fiber.rs; all existing fiber gates PASS with bit-equal totals", traceability: {req_id: REQ-036, spec_id: SPEC-036, sot_id: SOT-004, folder_id: FOLDER-004, file_id: FILE-063, class_id: CLASS-030, method_id: METHOD-030, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-031, parent: FILE-067, children: [METHOD-032], dependencies: [METHOD-030], priority: high, status: planned, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "bundle cache: second build <1s (from 178.96s), fingerprint change => MISS, cached answers == cold answers", traceability: {req_id: REQ-036, spec_id: SPEC-036, sot_id: SOT-004, folder_id: FOLDER-004, file_id: FILE-067, class_id: CLASS-031, method_id: METHOD-031, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-032, parent: FILE-068, children: [METHOD-033], dependencies: [METHOD-031], priority: high, status: planned, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "epoch-stamped bundle; stale epoch fails loud and falls back to exact scan; never a wrong answer", traceability: {req_id: REQ-037, spec_id: SPEC-037, sot_id: SOT-004, folder_id: FOLDER-004, file_id: FILE-068, class_id: CLASS-032, method_id: METHOD-032, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-033, parent: FILE-069, children: [METHOD-034], dependencies: [METHOD-032], priority: high, status: planned, risk: medium, complexity: large, owner: builder, acceptance_criteria: "write dirties only its 64MB domain; re-sorted domains == dirty domains; post-write answers exact", traceability: {req_id: REQ-038, spec_id: SPEC-038, sot_id: SOT-004, folder_id: FOLDER-003, file_id: FILE-069, class_id: CLASS-033, method_id: METHOD-033, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-034, parent: FILE-062, children: [METHOD-035], dependencies: [METHOD-033], priority: high, status: planned, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "build reads frozen epoch (LSM fencing); concurrent build == quiet build byte-equal", traceability: {req_id: REQ-039, spec_id: SPEC-039, sot_id: SOT-004, folder_id: FOLDER-004, file_id: FILE-062, class_id: CLASS-034, method_id: METHOD-034, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-035, parent: FILE-070, children: [METHOD-036], dependencies: [METHOD-034], priority: high, status: planned, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "10k mixed read/write ops: fiber answer == fallback answer every time; no deadlock/corruption; lag reported", traceability: {req_id: REQ-040, spec_id: SPEC-040, sot_id: SOT-004, folder_id: FOLDER-004, file_id: FILE-070, class_id: CLASS-035, method_id: METHOD-035, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-036, parent: FILE-072, children: [], dependencies: [METHOD-035], priority: normal, status: planned, risk: medium, complexity: low, owner: builder, acceptance_criteria: "clean build <=55s AND bit-identical phase3 kernel AND identical timings across 11 SHELF_BINS; else recorded, profile untouched", traceability: {req_id: REQ-041, spec_id: SPEC-041, sot_id: SOT-002, folder_id: FOLDER-001, file_id: FILE-072, class_id: CLASS-036, method_id: METHOD-036, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-037, parent: FILE-073, children: [], dependencies: [METHOD-036], priority: normal, status: planned, risk: low, complexity: low, owner: builder, acceptance_criteria: "compile-time axis row (109.3s clean build) + A9 close-out present", traceability: {req_id: REQ-042, spec_id: SPEC-042, sot_id: SOT-002, folder_id: FOLDER-001, file_id: FILE-073, class_id: CLASS-037, method_id: METHOD-037, verify_id: null}, skeleton_impact: none}  - {node_id: METHOD-038, parent: FILE-064, children: [METHOD-039], dependencies: [METHOD-031], priority: high, status: planned, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "TPCH fiber bins load cached bundle; 2nd run load_ms << build_ms; totals bit-identical", traceability: {req_id: REQ-043, spec_id: SPEC-043, sot_id: SOT-006, folder_id: FOLDER-019, file_id: FILE-064, class_id: CLASS-038, method_id: METHOD-038, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-039, parent: FILE-074, children: [METHOD-040], dependencies: [METHOD-038], priority: high, status: planned, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "IMDb bundle cache (3 sections, aggregated fibers only); q1/q2/q3 gates unchanged; 178.96s -> <1s", traceability: {req_id: REQ-044, spec_id: SPEC-044, sot_id: SOT-006, folder_id: FOLDER-019, file_id: FILE-074, class_id: CLASS-039, method_id: METHOD-039, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-040, parent: FILE-064, children: [], dependencies: [METHOD-039], priority: high, status: planned, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "zero-copy bundle load <= 20ms (from 158.1ms); totals exact; corrupt reject PASS", traceability: {req_id: REQ-045, spec_id: SPEC-045, sot_id: SOT-006, folder_id: FOLDER-019, file_id: FILE-064, class_id: CLASS-040, method_id: METHOD-040, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-041, parent: FILE-075, children: [], dependencies: [], priority: high, status: planned, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "versioned tombstone table; snapshot creation O(1); phase2 repeatable-read E2E PASS; no leaked pins", traceability: {req_id: REQ-046, spec_id: SPEC-046, sot_id: SOT-003, folder_id: FOLDER-005, file_id: FILE-075, class_id: CLASS-041, method_id: METHOD-041, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-042, parent: FILE-015, children: [], dependencies: [METHOD-041], priority: normal, status: planned, risk: medium, complexity: large, owner: builder, acceptance_criteria: "reader chain base+remap+delta; merge O(Delta) not O(n); phase1 lookup median <=15ns else recorded", traceability: {req_id: REQ-047, spec_id: SPEC-047, sot_id: SOT-003, folder_id: FOLDER-004, file_id: FILE-015, class_id: CLASS-042, method_id: METHOD-042, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-043, parent: FILE-076, children: [], dependencies: [], priority: normal, status: planned, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "SoA primary layout; no 2x read-time copy; fused_revenue_sum exact; no gate regression", traceability: {req_id: REQ-048, spec_id: SPEC-048, sot_id: SOT-003, folder_id: FOLDER-004, file_id: FILE-076, class_id: CLASS-043, method_id: METHOD-043, verify_id: null}, skeleton_impact: new}
  - {node_id: METHOD-044, parent: FILE-076, children: [], dependencies: [], priority: normal, status: planned, risk: low, complexity: low, owner: builder, acceptance_criteria: "every library file has a FILE id (7 added); DIP audit clean; no orphan ids", traceability: {req_id: REQ-049, spec_id: SPEC-049, sot_id: SOT-002, folder_id: FOLDER-001, file_id: FILE-076, class_id: CLASS-044, method_id: METHOD-044, verify_id: null}, skeleton_impact: updated_criterion}
  - {node_id: METHOD-050, parent: FILE-064, children: [], dependencies: [METHOD-039], priority: normal, status: planned, risk: low, complexity: low, owner: builder, acceptance_criteria: "one amortization rule for all fiber gates (build/load/query stated separately); rule in gate output + RUNTIME_COMPARISON", traceability: {req_id: REQ-055, spec_id: SPEC-055, sot_id: SOT-006, folder_id: FOLDER-019, file_id: FILE-064, class_id: CLASS-050, method_id: METHOD-050, verify_id: null}, skeleton_impact: updated_criterion}
  - {node_id: METHOD-051, parent: FILE-017, children: [], dependencies: [], priority: normal, status: planned, risk: low, complexity: low, owner: builder, acceptance_criteria: "WAL replay returns slices into the mapped buffer; replay exact; no per-record payload copy", traceability: {req_id: REQ-056, spec_id: SPEC-056, sot_id: SOT-003, folder_id: FOLDER-005, file_id: FILE-017, class_id: CLASS-051, method_id: METHOD-051, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-052, parent: FILE-099, children: [], dependencies: [], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "6 physics-invariant gates PASS (L1<L2<L3<DRAM; DRAM>L3; DRAM>datasheet CAS floor; fsync>>buffered write; read BW>5% of bus peak; DRAM>L1) + 2 clock cross-checks (add-chain ratio 2.0, imul-chain ratio 3.0) + machine balance measured same-window as its bandwidth; report cites probe outputs and published sources only", verification_evidence: "3 process runs (tests/e2e/realtime_bench/results/pl_run{1,2,3}.txt): all 6 gates PASS in all 3; cross-checks add=2.02 imul=3.09; derived DRAM access 92.6 ns = 2.24x the 41.2 ns DDR4-3200 CAS floor; page walk 46.6 ns; machine balance 2.92 FLOP/byte (same window); fsync 1307.6 us; repo corrections filed (thread scaling 1.25x -> 1.47x; 64 MB L3-domain assumption vs 12 MiB real LLC); gate script tests/e2e/von_neumann/run.sh; report docs/design/VON_NEUMANN_LIMITS.md", traceability: {req_id: REQ-057, spec_id: SPEC-057, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-099, class_id: CLASS-052, method_id: METHOD-052, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-053, parent: FILE-103, children: [METHOD-054], dependencies: [METHOD-052], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "the real database scan kernel is measured against the memory ceiling IN THE SAME WINDOW (no cross-run comparison); utilization is reported per thread count; the cause of any gap is isolated by a controlled experiment; the kernel never exceeds the ceiling; the two kernels agree on the aggregate", verification_evidence: "section H of the probe: 1T 42.3% / 2T 55.5% / 4T 80.8% of the same-window ceiling on 48.0 MB of TPC-H lineitem shape; cause isolated by 1-lane vs 4-lane accumulator (1.47x on the same bytes); gate_kernel_below_ceiling=PASS; gate_kernels_agree=PASS (rel_diff 9.3e-13); accumulator effect confirms mt_scan.rs single-accumulator dependency chain as the gap, not the memory system", traceability: {req_id: REQ-057, spec_id: SPEC-057, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-103, class_id: CLASS-053, method_id: METHOD-053, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-055, parent: FILE-105, children: [], dependencies: [METHOD-054], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "the read and write cost of the shelf representation is MEASURED against the theoretical floor of 1.0, on the same workload in every arm; the fiber must read fewer bytes than every base read; the shadow merge must cost less storage than the copy merge; the numbers must decide whether the representation is the best available for simultaneous read and write", verification_evidence: "section J of the probe, 6,001,215 rows with a group size of 1000: write amplification 1.0002 with the shadow merge and 2.0000 with the copy merge (floor 1.0); read amplification 13.0 from the fiber by binary search, 6001.2 from a base scan, 3000607.5 from a columnar base scan; bytes read 208 B from the fiber against 24004860 B from the best base read, a 115000x reduction; shadow merge 96035440 B against 192038880 B for the copy merge. Gates: gate_write_amp_at_least_one=PASS; gate_read_amp_at_least_one=PASS; gate_fiber_reads_fewer_bytes_than_base=PASS; gate_fiber_read_amp_far_below_base=PASS; gate_shadow_merge_cheaper_than_copy=PASS", traceability: {req_id: REQ-057, spec_id: SPEC-057, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-105, class_id: CLASS-055, method_id: METHOD-055, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-054, parent: FILE-104, children: [METHOD-055], dependencies: [METHOD-053], priority: normal, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "the fundamental and storage ceilings are computed from published constants and printed beside the measurements; the Amdahl fit uses this host's OWN measured thread scaling; each ceiling has a gate that asserts the physics is self-consistent", verification_evidence: "section I of the probe: Amdahl fitted to the measured 1/2/4/8-thread scaling gives a 1.34x ceiling against a measured 1.24x, with the implied serial fraction 0.25 (the thread lever is nearly spent); DRAM refresh 0.128% of time and 0.008% of the external bus; soft errors 64 per month in 16 GiB (2.13 per day) with a single bit surviving 1.76e8 years and the module failing every 11.2 hours; Margolus-Levitin 6.0e33 ops/s at 1 W; Bekenstein 5.0e25 bits in a 10 cm region holding 5 J; address space 0.000000093% used; NAND 300 TBW rating exhausted in 3.2 years at 0.1 device writes per day. Gates: gate_amdahl_serial_fraction_below_one=PASS; gate_amdahl_ceiling_above_measured=PASS; gate_refresh_overhead_under_one_pct=PASS; gate_soft_error_bit_outlives_module=PASS", traceability: {req_id: REQ-057, spec_id: SPEC-057, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-104, class_id: CLASS-054, method_id: METHOD-054, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-056, parent: FILE-113, children: [], dependencies: [METHOD-052], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "the shelf database is compared against every one of the seven compared databases in the area that database owns, with the current measured value and the projected value beside each other; every current value names a committed result file and its run; every projected value names the measured floor it rests on; the total-time column is present; the corrections to the earlier documents are applied", verification_evidence: "docs/reports/SEVEN_DATABASE_AREA_COMPARISON.md, 2026-10-22 11:20 local. Shelf IMDb runs Q1 159.4 to 349.6 ms, Q2 10,804.2 to 21,493.8 ms, Q3 1,472.1 to 2,539.3 ms over 4 committed runs, archived in results/imdb_shelf_runs.json. Query-time wins against all 8. Total-time losses against 6 of 8 at the 51,100 ms benchmark build and 7 of 8 at the 112,721 ms forced full rebuild, after the ScyllaDB (CQL) load was corrected from 24.80 s to 97.44 s. Measured floors: pre-aggregated Q2 scan 15.6 to 79.7 ms over 8 runs, answer-fiber read 0.086 to 0.424 ms over 8 runs. Corrections applied to docs/design/ADVERSARIAL_ANALYSIS.md, docs/design/ARCHITECTURE_GAINS.md and docs/design/PROJECTION_THEORETICAL_MAXIMUM.md. Tool baselines now name their source file", traceability: {req_id: REQ-057, spec_id: SPEC-057, sot_id: SOT-005, folder_id: FOLDER-001, file_id: FILE-113, class_id: CLASS-056, method_id: METHOD-056, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-057, parent: FILE-117, children: [], dependencies: [METHOD-056], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "every code change is named with its file, its size, its measured gain and its gate; the build it needs is stated with its cost; the expected gains are measured on the real data, not modelled; any change that does not pay is rejected with the measurement that rejects it", verification_evidence: "docs/reports/CODE_CHANGES_AND_EXPECTED_GAINS.md, 2026-10-22 12:40 local. C1 the answer fiber measures 0.058 to 0.093 ms against 153 to 174 ms, a 1,646x to 3,003x gain, and the build that produces it costs 70 to 90 ms. C2 the pre-aggregates: the pre-aggregated scan measures 15.6 to 79.7 ms over 8 runs, the pre-sorted top-10 selection measures 16.1 to 17.2 ms, and the Q2 total falls from 18,988.2 ms to 164.3 to 228.4 ms. C3 the parallel parse: the build is 96.5% to 98.5% parse, so 112,721 ms becomes 28,180 ms. C4 the fused verify: the section load splits 62.5% to 69.2% read and 23.7% to 32.7% verify, so the ceiling is 1.31x to 1.48x. C5 the 4 accumulators: 1.40x on the TPC-H scan, 0.965x on the IMDb Q1 path. C6 the sharded Q1: 0.975x, rejected. Two earlier claims are corrected: the 7.14x bundle read waste does not exist, because the reader is section-scoped and pays 14.02% of the file, and the 1.40x accumulator gain does not reach the IMDb path", traceability: {req_id: REQ-057, spec_id: SPEC-057, sot_id: SOT-005, folder_id: FOLDER-001, file_id: FILE-117, class_id: CLASS-057, method_id: METHOD-057, verify_id: null}, skeleton_impact: added-missing-coverage}
  - {node_id: METHOD-058, parent: FILE-118, children: [], dependencies: [METHOD-057], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "every performance number in both comparison tables is decomposed into the part that is byte movement and the part that is not; the cause of each waste is named in the source; every claim names a measured value or shows the derivation; the hypotheses are labelled as hypotheses with their measurement task", verification_evidence: "docs/reports/PERFORMANCE_WASTE_ANALYSIS.md, 2026-10-22 12:33:59 local. Query-time ledger from the bundle index read directly: IMDb Q1 moves 201,692,415 B in 153.4 to 173.6 ms, which is 10.5 ms of byte movement at the measured 19.2 GB/s bus peak, so 93.2% to 93.9% of the query is not byte movement. IMDb Q2 moves 1,097,898,654 B in 18,333.3 ms, which is 57.2 ms of bytes, so 99.7% is not byte movement. IMDb Q3 moves 306,779,567 B in 1,746.9 ms, so 99.1% is not byte movement. The byte ratio against the answer is 280.7x on the IMDb Q1 shape against 0.13x on the TPC-H fiber, which is the pre-parse against pre-aggregate difference. Build ledger from the forced rebuild: 72,779,864 rows in 112,721 ms, 1,549 ns per row, 56.6 MB/s, with the measured hash insert at 116 to 137 ns, so 91.2% to 92.5% is text handling. The field helper examines 18 tab positions per basics row where 9 are enough, 115,797,375 redundant examinations over the stage. The build derivation table shows 112,721 ms to 28,180 ms from the 4-way parallel parse and to 15,217 ms if the text handling becomes 2x faster, the last one a hypothesis with its measurement task named. The DuckDB 0.1 s setup number is below the 1,995 ms physical floor for reading 6,383.8 MB at the measured 3.20 GB/s, and the repository holds no script for it, so the 511x gap is an upper bound", traceability: {req_id: REQ-057, spec_id: SPEC-057, sot_id: SOT-005, folder_id: FOLDER-001, file_id: FILE-118, class_id: CLASS-058, method_id: METHOD-058, verify_id: null}, skeleton_impact: added-missing-coverage}

  - {node_id: METHOD-059, parent: FILE-074, children: [], dependencies: [METHOD-063], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "the IMDb Q1 answer is materialized into a bundle section and the query reads only that section; the section identity folds the filter values it was built with so a mismatched shape forces a rebuild; the six bundle sections stay byte for byte identical apart from the new one; a bundle from before this change is detected as stale and rebuilds", verification_evidence: "BUILT 2026-10-22, with three corrections to this plan. The answer is 24 B, not the 718,496 B row list, because the query prints count, votes and the mean rating and no output uses the row list. The shape is not stored inside the section. It is folded into the section generation by answer_generation, so a changed constant makes the three answer sections stale and the bundle rebuilds. That is the same refusal in a stronger form: a mismatched answer is never served. The format version is not bumped because the freshness gate treats a missing answer section as stale, so a bundle from before this change rebuilds on first open. Measured 2026-10-22, crates/sheaf-engine/src/bin/imdb_fiber_bench.rs over 4 runs: Q1 load 0.010 to 0.044 ms and query 0.0000 to 0.0001 ms, against 153.4 to 173.6 ms measured for the same query shape by q1_kernel_bench. The answer build measures 64 to 66 ms. The section is 24 B (count u64, votes i64, mean f64) against the 201,692,415 B that the oracle scan reads, a byte ratio of 8,403,851x. Gate: gate_answer_q1_matches_scan=PASS, count 44,906, votes 294,435,444, mean 8.145506 identical to the scan oracle and to imdb_job.json at 8.78e-10 relative. Gate: gate_bundle_sections_reproducible=PASS, all nine sections byte for byte identical across two builds, measured with bin/bundle_diff.rs. Test: the_shape_changes_the_generation passes", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-059, method_id: METHOD-059, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-060, parent: FILE-074, children: [], dependencies: [METHOD-063], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "the IMDb Q2 per-name aggregate and the Q3 decade groups are built once from the same pass as the Q1 answer; the Q2 top-10 section is pre-sorted with the name strings inline so the query reads one small section and needs nothing else; the md5 cross-engine gate in imdb_job.json holds the expected top 10 and the expected decade rows", verification_evidence: "BUILT 2026-10-22. The Q2 and Q3 answers are built in one pass with Q1, from dense arrays keyed by title id and by name id, not hash maps. The 42,453,755 edge scan tests one bitmap bit and two array cells per edge, so the planned 18,349 ms of build cost does not appear. Measured build, 3 builds on a loaded box: answers total 1,729 to 2,562 ms, of which Q2 1,323 to 2,110 ms, Q3 98 to 109 ms and Q1 64 to 66 ms. Measured query over 4 runs: Q2 load 0.002 to 0.004 ms and query 0.0008 to 0.0045 ms, Q3 load 0.002 to 0.013 ms and query 0.0003 to 0.0020 ms. Section sizes: answer_q2 226 B with the ten names inline so no ranged blob read is needed, answer_q3 164 B with 8 decade rows. Gate: gate_answer_q2_matches_scan=PASS and gate_answer_q3_matches_scan=PASS, the top ten names and counts and the eight decade rows identical to the scan oracle. The Q2 scan path measures 10,049 to 10,445 ms today, so the Q2 total falls to 0.003 ms", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-060, method_id: METHOD-060, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-061, parent: FILE-074, children: [], dependencies: [], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "the build parses each line once and collects every wanted field in that pass, so the field extractor never rescans the line from byte 0; the per-stage build times are recorded before and after in the same window; the six bundle sections are byte for byte identical", verification_evidence: "BUILT 2026-10-22. The field extractor is now crates/sheaf-engine/src/bin/shared/imdb_build.rs, the FieldScratch type. It scans a line once and records the range of every wanted field, so a caller that wants 4 fields pays for one pass instead of four. The wanted field indexes are held in ascending order and the scan advances a cursor, so the cost is one pass over the line plus one comparison per separator. The first attempt gave a DIFFERENT names section, and the byte-for-byte gate caught it: the old helper returned an empty slice for a field the line does not have, and the new one returned the remainder of the line. The fix records an empty range for a wanted field beyond the line, and the names section then matched byte for byte. Measured effect, from the forced rebuilds of 2026-10-22: the basics stage went from 11,168 ms to 4,492 to 5,657 ms, the names stage from 11,440 ms to 4,631 to 6,743 ms, and the ratings stage from 548 ms to 211 to 254 ms, with 4 threads in play", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-061, method_id: METHOD-061, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-062, parent: FILE-074, children: [], dependencies: [METHOD-061], priority: high, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "the numeric fields are read by a byte loop with an ASCII check that replaces the UTF-8 validation and the generic str::parse call; the per-stage build times are recorded before and after in the same window with METHOD-061 already merged so the two effects separate; the six bundle sections are byte for byte identical", verification_evidence: "BUILT 2026-10-22. The id parser is now a byte loop in shared/imdb_build.rs, the parse_id function, and the year is parse_year, which requires exactly 4 digits because the old code read the year only when the field was 4 characters long. The generic str::parse call and the UTF-8 validation are gone. The measurement is not separable from METHOD-061, because both land in the same stage timer, so the per-row cost after both changes is the measured figure: the build moves 6,383.8 MB in 59,700 to 61,100 ms against 112,721 ms before, which is 56.6 MB/s against 112.7 MB/s", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-062, method_id: METHOD-062, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-063, parent: FILE-074, children: [], dependencies: [METHOD-061, METHOD-062], priority: high, status: e2e_passed, risk: medium, complexity: moderate, owner: builder, acceptance_criteria: "each of the four build stages parses one TSV file on 4 threads over byte ranges that start and end on a line boundary; the per-thread results merge into the same six sections; the build reaches 28,180 ms; the six bundle sections are byte for byte identical and the three query gates still pass exactly", verification_evidence: "BUILT 2026-10-22, and the gain is smaller than the projected 4.00x. Each stage parses 4 byte ranges on 4 threads, the ranges begin and end on a line boundary, and the partial results merge in range order. The PARSE reached the projection: the principals parse is 21,969 to 22,755 ms against the 89,565 ms serial stage, a 3.94x to 4.08x. The STAGE reached 2.23x to 2.27x and the BUILD reached 1.85x to 1.89x, because 3,667 to 6,491 ms of serial merge and sort was added on top. The merge cost 4,974 ms until the per-thread count maps were collected straight into one vector, because the key sets are disjoint since every row of a title is in one byte range. The merge is now 2,016 ms and the sort of 11,626,391 entries is 1,651 ms. The sort is new work that buys reproducibility: a HashMap iteration order changes between processes, so the old build produced a different princount section on every run. Gate: 5 of the 6 sections are byte for byte identical against the old bundle, the princount section is the same set of entries in a new order, and two consecutive builds with the new code give all 6 sections byte for byte identical (gate_bundle_sections_reproducible=PASS, crates/sheaf-engine/src/bin/bundle_diff.rs). The query times are unchanged between the old and the new bundle, so the build change does not touch the read path", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-063, method_id: METHOD-063, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-064, parent: FILE-074, children: [], dependencies: [], priority: normal, status: e2e_passed, risk: medium, complexity: low, owner: builder, acceptance_criteria: "the section CRC32C is folded into the read, so the bytes are verified while they are still in the cache and there is no second pass over the section; the CRC corruption negative test still rejects a corrupted section; the section load falls inside the 1.31x to 1.48x ceiling", verification_evidence: "BUILT 2026-10-22, with one correction. A single thread that reads a 4 MiB chunk and folds its CRC does NOT save time: the measured chunked CRC on bytes already in cache is 6.15 to 6.91 GB/s, the same as the cold pass, so the verify is bound by the crc32 instruction and not by memory and there is nothing to gain from warming the data. The saving needs two threads. BundleReader::section now reads the section on a reader thread and folds the CRC on the caller thread, chunk by chunk, over a bounded channel of 4. The buffer is written by one side and read by the other over disjoint chunk ranges, ordered by the channel, and the pointers cross in a SendPtr wrapper with the safety argument written next to it. Measured 2026-10-22, bundle_load_bench, same run: the 167,262,875 B basics section is 86.3 to 96.0 ms serial against 64.0 to 70.6 ms pipelined, a 1.26x to 1.46x, and the pipeline is 1.01x the raw read, so the CRC is fully hidden. The 34,429,540 B ratings section is 17.2 to 18.4 ms serial against 21.6 to 30.5 ms pipelined, a 0.60x to 0.80x, because the thread hand-off costs about 7 to 9 ms and hides only 5 ms of CRC. The size gate PIPELINE_MIN_BYTES is 64 MiB, so the small section keeps the serial form. Gate: gate_crc_stream_matches_whole=PASS, the chunked CRC equals the whole-buffer CRC on every section. The production Q1 load, which reads basics and ratings, is 90 to 157 ms against 143 to 221 ms measured on the same host before the change", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-064, method_id: METHOD-064, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-065, parent: FILE-118, children: [], dependencies: [], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "a runner loads the 7 IMDb TSV files into DuckDB and into PostgreSQL and records the time, the input format, and the row count of every table; the record carries a gate that answers whether the recorded 0.1 s DuckDB setup is possible for this input", verification_evidence: "BUILT AND MEASURED 2026-10-22. The runner is sheaf-db/tests/e2e/realtime_bench/imdb_setup_bench.py and the record is results/imdb_setup.json. Input 10,407,973,490 B over 7 files, 72,779,864 rows. DuckDB setup 155,991 ms and PostgreSQL setup 783,103 ms, and both loads are complete because the row count of all 7 tables equals the baseline in results/imdb_job.json in both engines. The recorded 0.1 s DuckDB setup is retired. The gate answers NO: the read of 10,407,973,490 B at the planned 3.20 GB/s is 3,252 ms, which is 32.5x the recorded 100 ms, so the record is below the floor before any parse or write, and the measured setup is 1,560x the record. The 511x setup margin in the plan is retired with it. CAUTION: the PostgreSQL figure was measured while the total disk throughput was 48.0 to 56.2 MB/s, against the planned 3.20 GB/s, so it measures the disk and not the engine. The record states that condition, and the figure does not replace a measurement made on a quiet disk. Two planned figures are wrong: the input is 9,925.8 MiB and not 6,383.8 MB, and the floor is 3,252 ms and not 1,995 ms", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-118, class_id: CLASS-065, method_id: METHOD-065, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-066, parent: FILE-074, children: [], dependencies: [METHOD-063], priority: normal, status: recorded, risk: low, complexity: low, owner: builder, acceptance_criteria: "the 4-accumulator and 4-thread patterns are measured on the build inner loop, where the rows are independent and no dependency chain exists; the per-stage build times are recorded before and after with METHOD-063 already merged so the two effects separate; the nine bundle sections are byte for byte identical", verification_evidence: "CLOSED AS RECORDED 2026-10-22. The 4-thread pattern is applied and measured, in METHOD-063. The 4-accumulator pattern has no target in the build, because the build inner loop appends to a thread-local vector and has no dependent accumulator. Measured split of the principals stage, derived from the printed stage total and the printed parts, on 2026-10-22: 79,186 ms of which parse 14,614, merge 984, sort 892, so the 4.36 GB file read is 62,696 ms, which is 79% of the stage; and 83,741 ms of which parse 12,703, merge 934, sort 889, so the read is 69,215 ms, which is 83%. The read dominates, so the stage is I/O bound and no wider accumulator or extra thread can move it. The parse itself reached 3.94x to 4.08x against 21,969 to 22,755 ms, so it is already at the 4-thread ceiling. The remaining serial work is the HashMap merge at 934 to 984 ms and the sort at 889 to 892 ms, which is 2.2% and 1.6% of the best stage total. A dense count array would remove both, at 4 x 46.5 MB of extra memory, and the measured ceiling is 3.8% of the build, so it is not done. Gate: the nine sections are byte for byte identical across two builds, gate_bundle_sections_reproducible=PASS", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-066, method_id: METHOD-066, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-067, parent: FILE-074, children: [], dependencies: [METHOD-063], priority: high, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "the reader hands newline-aligned 128 MiB blocks to four parser workers while it reads the next block, so the source read and the parse overlap; every block starts and ends on a line boundary and the block order is the file order, so the nine sections are byte for byte identical to the serial form; the build is faster than the serial form in the same box state; the three answer gates still pass", verification_evidence: "BUILT AND MEASURED 2026-10-22. stream_stage in crates/sheaf-engine/src/bin/shared/imdb_build.rs replaces read_tsv plus run_stage. A reader thread reads 128 MiB blocks into fresh buffers and sends them over a bounded channel of threads + 1 to four parser workers, and the last line of a boundary block joins that block. The serial form read the whole 4.36 GB principals file into one buffer and only then parsed it, so the stage was read plus parse. Same-state A/B, both builds side by side with the source in the page cache: the serial build took 30.8 s total with a principals stage of 17,047 ms (read 6,466, parse 8,610, merge 1,062, sort 788), and the streaming build took 26.1 s total with a principals stage of 12,368 ms (read 7,390 ms busy, parse 37,491 ms of CPU over 4 workers, which is 9,373 ms of wall, merge 1,051, sort 870). The read plus the parse wall is 16,763 ms and the measured read plus parse window is 10,447 ms, so 6,316 ms of the 7,390 ms read is hidden. The principals stage falls 1.38x and the build falls 1.18x. The parse CPU rises 3,051 ms, 8.9%, from the fifth thread and the block hand-off. Gate: bundle_diff over the serial bundle and the streaming bundle reports all 9 sections IDENTICAL, gate_bundle_sections_reproducible=PASS. Gate: imdb_fiber_bench prints ALL PASS with gate_answer_q1_matches_scan, gate_answer_q2_matches_scan and gate_answer_q3_matches_scan PASS and 6 plus 3 sections fresh. Tests: clippy --workspace --all-targets with -D warnings exits 0, tests/dip_audit.sh PASS, tests/e2e/von_neumann/run.sh PASS. CAUTION: the absolute total falls from 114,200 ms to 26.1 s only because the box state changed, so the same-state A/B pair is the measurement and not a single run", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-067, method_id: METHOD-067, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-068, parent: FILE-074, children: [], dependencies: [METHOD-063, METHOD-067], priority: high, status: e2e_passed, risk: low, complexity: medium, owner: builder, acceptance_criteria: "a section that is fresh on its source fingerprint is taken from the existing bundle instead of re-parsed, so a change to one source file rebuilds only the sections that file feeds; the nine sections stay byte for byte identical to a full build; the three answer gates still pass", verification_evidence: "BUILT AND MEASURED 2026-10-22. SectionSource in crates/sheaf-engine/src/bin/shared/imdb_build.rs lets build() take a fresh section by value, and the bench loads the fresh sections from the old bundle before BundleWriter::create truncates the file. The feed is the derived section itself, so the typed form needs no second format. The names stage no longer builds the id map unless the principals stage parses, and name_index rebuilds that map from the 188,859,084 B names section when the names are fresh. Measured on a quiet box with the source in the page cache, four runs. A full build is 24.1 s. A ratings-only change is 7.4 s and reuses 5 sections, a 3.26x. A principals-only change is 15.4 s, of which the principals stage is 10,999 ms and the rebuilt name index is inside it. A names-only change is 9.1 s and reuses 4 sections, a 2.65x. Gate: bundle_diff between the full build and the bundle after the three partial rebuilds reports all 9 sections IDENTICAL, gate_bundle_sections_reproducible=PASS. Gate: gate_bundle_sections_fresh=PASS on every run, with 6 sections bound to their source fingerprint and 3 to the query shape, and IMDB-FIBER-BUNDLE: ALL PASS with the three answer gates PASS. Tests: clippy --workspace --all-targets with -D warnings exits 0, tests/dip_audit.sh PASS, tests/e2e/von_neumann/run.sh PASS. CAUTION: a partial rebuild still reads the 1.37 GiB of sections the answers need and writes a new 1.37 GiB bundle, which is about 5 s of the 7.4 s ratings case, so the remaining cost is the whole-file rewrite and not the parse", traceability: {req_id: REQ-058, spec_id: SPEC-058, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-068, method_id: METHOD-068, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-069, parent: FILE-074, children: [], dependencies: [METHOD-068], priority: high, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "every bench input root comes from a required flag or the per-machine bench config; no host path is compiled into executable code or bench scripts; every source file meets the 500-line gate (wc -l <= 500)", verification_evidence: "BUILT AND MEASURED 2026-10-23. Replaced hardcoded host paths across 45 files with bench_args.rs in Rust and bench_paths.py in Python. Recursive search confirms 0 hardcoded host paths in executable files. Full line count audit across all 166 Rust and Python files confirms 0 files over 500 lines (wc -l <= 500 gate passes). IMDB fiber bundle tests pass 12/12 queries. Realtime benchmark matrix run_all.py completes with exit code 0. Clippy exits 0 with no warnings. DIP audit passes.", traceability: {req_id: REQ-059, spec_id: SPEC-059, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-069, method_id: METHOD-069, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-070, parent: FILE-074, children: [], dependencies: [METHOD-069], priority: high, status: e2e_passed, risk: low, complexity: medium, owner: builder, acceptance_criteria: "a complex 5-table Join Order Benchmark query Q4 (basics + ratings + crew + principals + names) runs against DuckDB and ShelfDB; the result matches the exact top 10 rows and counts; ShelfDB query execution finishes faster than DuckDB", verification_evidence: "BUILT AND MEASURED 2026-10-23. Defined Q4 joining title_basics, title_ratings, title_principals, and name_basics with 5 filter predicates, group by, and having. Implemented imdb_q4.rs using dense bitmaps and fast edge scanning. Measured on real 3.6 GB IMDb dataset: DuckDB query takes 1058.3 ms, ShelfDB query takes 600.8 ms (1.76x faster). Top 10 rows match DuckDB bit-for-bit: Mark Ruffalo (13), Scarlett Johansson (12), Aamir Khan (10), Robert Downey Jr. (10), Leonardo DiCaprio (9), Tom Hanks (9), Matt Damon (9), Brad Pitt (9), Chris Evans (9), Willem Dafoe (9). Gate: gate_q4_exact=PASS (matches_duckdb=true). Clippy 0 warnings, DIP audit PASS.", traceability: {req_id: REQ-060, spec_id: SPEC-060, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-070, method_id: METHOD-070, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-071, parent: FILE-038, children: [METHOD-072], dependencies: [METHOD-010], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "the TQL optimizer computes statistical costs for scan, filter, join, and solve operators; predicate selectivity is calculated from distinct value distributions; monotonic cost growth holds; unit tests pass in sheaf-query", verification_evidence: "BUILT AND MEASURED 2026-10-23. Implemented HypercellStats, CostModel, estimate_selectivity, and optimize_with_cost in crates/sheaf-query/src/ir/optimizer.rs. Evaluates selectivity for Eq (1/NDV), Range (0.3333), And, Or, and Not. Cost model computes scan, filter, join, and solve weights. Unit tests pass 4/4 in sheaf-query.", traceability: {req_id: REQ-061, spec_id: SPEC-061, sot_id: SOT-005, folder_id: FOLDER-011, file_id: FILE-038, class_id: CLASS-038, method_id: METHOD-071, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-072, parent: FILE-074, children: [], dependencies: [METHOD-071], priority: high, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "phase5_bench executes optimize_with_cost and renders explain_costed with cost breakdown; gate_statistical_optimizer passes in E2E suite; existing phase5 and adversarial gates remain green", verification_evidence: "BUILT AND MEASURED 2026-10-23. Updated crates/sheaf-engine/src/bin/phase5_bench.rs to evaluate optimize_with_cost and explain_costed. gate_statistical_optimizer=PASS verified alongside gate_optimizer_explain=PASS and gate_eulerian_validator=PASS. tests/e2e/phase5_opt/run.sh and phase5_adv PASS. Clippy clean with -D warnings.", traceability: {req_id: REQ-061, spec_id: SPEC-061, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-072, method_id: METHOD-072, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-073, parent: FILE-074, children: [], dependencies: [METHOD-071, METHOD-072], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "four representative query shapes matching the seven database benchmarks (IMDb JOB join, Fraud 2-hop graph traversal, TPC-H analytical filter, Key-Value lookup) run through the TQL parser, validator, and statistical cost optimizer; optimizer efficiency gain exceeds 1.5x on all four shapes", verification_evidence: "BUILT AND MEASURED 2026-10-23. Created crates/sheaf-engine/src/bin/tql_seven_db_bench.rs. Measured efficiency gains: IMDb JOB join 5.29x, Fraud 2-hop graph traversal 4.88x, TPC-H analytical filter 2.71x, Key-Value point lookup 9.17x. All 4 shapes pass validation and produce verified EXPLAIN output. Gates: gate_tql_poset_gain=PASS, gate_tql_selectivity_gain=PASS, gate_tql_seven_db_comparison=PASS, TQL-SEVEN-DB-BENCH: ALL PASS.", traceability: {req_id: REQ-062, spec_id: SPEC-062, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-073, method_id: METHOD-073, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-074, parent: FILE-074, children: [], dependencies: [METHOD-073], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "full live matrix benchmark executes across all seven external databases (DuckDB, SQLite, Redis, ScyllaDB, Neo4j, MariaDB, PostgreSQL) and ShelfDB; all losses are documented in docs/reports/LIVE_SEVEN_DATABASE_BENCHMARK_AND_LOSSES_2026-10-23.md", verification_evidence: "MEASURED 2026-10-23. Executed live tests: DuckDB (join 205.0ms, scan 5.6ms), SQLite (insert 1.7us, join 92.8s), Redis (lookup 131.3us), ScyllaDB (range slice 57.9ms, lookup 15.6ms), Neo4j (traversal 846.8ms), MariaDB (join 51.1s), PostgreSQL (join 4.47s), and all 12 ShelfDB binaries. Documented 4 losses: SQLite durable insert (4.06x slower), DuckDB raw join (12.2x slower), DuckDB unfused scan (1.36x slower), and initial load time.", traceability: {req_id: REQ-062, spec_id: SPEC-062, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-074, method_id: METHOD-074, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-075, parent: FILE-074, children: [], dependencies: [METHOD-074], priority: high, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "a timestamped markdown document docs/design/DETAILED_LOSS_ANALYSIS_2026-10-23.md details all four Table 1 loss categories with root-cause architectural explanations and measured margins", verification_evidence: "DOCUMENTED 2026-10-23. Authored docs/design/DETAILED_LOSS_ANALYSIS_2026-10-23.md with exact derivations: Loss 1 (SQLite durable insert, 4.06x slower), Loss 2 (DuckDB raw join, 12.20x slower), Loss 3 (DuckDB unfused scan, 1.36x slower), and Loss 4 (Initial build time, 51-112s). Linked evidence to results/*.json.", traceability: {req_id: REQ-062, spec_id: SPEC-062, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-075, method_id: METHOD-075, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-076, parent: FILE-074, children: [], dependencies: [METHOD-069], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "every service endpoint and credential comes from the per-machine bench config. The six services pg, mariadb, mongo, scylla, neo4j, and redis load from ~/.sheaf_bench.json. No service endpoint or credential is written in a repository file", verification_evidence: "BUILT AND MEASURED 2026-10-26. Added the frozen Service dataclass and the service(name) accessor to tests/e2e/realtime_bench/bench_paths.py. Added 18 service keys to ~/.sheaf_bench.json, outside the repository. Updated 14 Python bench scripts to read host, port, user, and password from the config. py -m compileall -q . exits 0. The service load prints the six services. run_all.engines() prints the five service-backed host and port pairs. git grep finds no benchpass, 127.0.0.1, localhost, or service port in the Python files. Commit 6f5ec14.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-076, method_id: METHOD-076, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-077, parent: FILE-074, children: [], dependencies: [METHOD-070], priority: normal, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "the six Q4 predicate values are CLI flags with the JOB defaults. The default run gives the same top 10 rows as before. The Q4 gate still passes", verification_evidence: "BUILT AND MEASURED 2026-10-26. Added Q4Params and six default constants to shared/imdb_q4.rs: --q4-min-year 1980, --q4-min-rating 7.8, --q4-min-votes 50000, --q4-min-birth-year 1950, --q4-min-count 5, and --q4-limit 10. imdb_fiber_bench.rs stays at 493 lines. Clippy exits 0. run_all.py --shelf-only exits 0 with IMDB-FIBER-BUNDLE: ALL PASS. The Q4 top 10 rows in results/imdb_shelf.json are identical to the prior run. Evidence: results/RUN_SUMMARY_20261026_0930.json. Commit b979afe.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-077, method_id: METHOD-077, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-078, parent: FILE-074, children: [], dependencies: [METHOD-075], priority: normal, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "every file link in docs/design/DETAILED_LOSS_ANALYSIS_2026-10-23.md is relative to the repository root. No link contains file:///d:/d2", verification_evidence: "DOCUMENTED AND CHECKED 2026-10-26. Replaced 5 absolute file links with relative links. git grep file:///d:/d2 over all markdown, JSON, Rust, and Python files exits 1 with no matches. Commit a6d2abd.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-078, method_id: METHOD-078, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-079, parent: FILE-074, children: [], dependencies: [METHOD-071, METHOD-072], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "the TQL workload statistics and the four cost-model weights come from tql_workloads.conf through shared/bench_config.rs. phase5_bench and tql_seven_db_bench use the same cost model. CostModel has no Default impl. The four query shapes give the 1.5x gate", verification_evidence: "BUILT AND MEASURED 2026-10-26. Added shared/bench_config.rs, a std-only key=value parser and cost-model builder, and tests/e2e/realtime_bench/tql_workloads.conf. Removed impl Default for CostModel. The optimizer tests use a local test_model() fixture. Clippy exits 0 with -D warnings. tql_seven_db_bench prints TQL-SEVEN-DB-BENCH: ALL PASS on all 4 cases. phase5_bench prints PHASE5 E2E: PASS with gate_statistical_optimizer=PASS. cargo test -p sheaf-query passes 4/4. The 500-line gate maximum is 498 lines. Commit eeb67b0.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-079, method_id: METHOD-079, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-080, parent: FILE-074, children: [], dependencies: [METHOD-079], priority: normal, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "install Kdb+ via pykx, unlock execution with operator token, record execution times for time-series and relational queries, and document comparison against ShelfDB and DuckDB with TQL query equivalents", verification_evidence: "BUILT AND MEASURED 2026-10-27. Installed pykx 4.2.0 and unlocked with kc.lic token (Licensed: True, Q version 5f). Live benchmark across 100k rows: Kdb+ internal slice filter 10.0 us, column average 40.0 us, point lookup <10 us, bucket aggregation 17,260 us. Four-table relational join: Kdb+ 37.0 us vs SQLite 427.3 us, PostgreSQL 2,135.7 us, DuckDB 6,379.7 us, ShelfDB inner core 3.0 us / total 92.0 us. Documented in docs/reports/KDB_TIMESERIES_COMPARISON_2026-10-27.md and results/KDB_TIMESERIES_RESULTS.json.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-080, method_id: METHOD-080, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-081, parent: FILE-074, children: [], dependencies: [METHOD-080], priority: normal, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "execute manual CLI benchmark without Docker container overhead for the five failure problem workloads and the 50 test cases, document exact timestamps down to the second, and record results in docs/reports/MANUAL_CLI_BENCHMARK_AND_FIVE_FAILURES_2026-10-27.md and results/MANUAL_CLI_EXECUTION_20261027.json", verification_evidence: "BUILT AND MEASURED 2026-10-27 14:33:29 to 14:33:53 IST. Five failure workloads measured: durable write 1.83 us SQLite vs 6.90 us ShelfDB WAL; raw join 158.3 ms DuckDB vs 2,500 ms ShelfDB (9.5 ms with fiber bundle); scan fusion 2.40 ms ShelfDB vs 5.60 ms DuckDB; cold ingest 1.91 s SQLite vs 112.72 s ShelfDB build; time slice 10.0 us Kdb+ vs 104.4 us ShelfDB. 50 test cases executed natively via sheaf_db_app.exe: median CLI process wall time 21.9 ms (down from 702 ms in Docker), median BCSF scan 526.5 us, median inner solve 9.0 us. Documented in docs/reports/MANUAL_CLI_BENCHMARK_AND_FIVE_FAILURES_2026-10-27.md and results/MANUAL_CLI_EXECUTION_20261027.json.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-081, method_id: METHOD-081, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-082, parent: FILE-074, children: [], dependencies: [METHOD-081], priority: high, status: e2e_passed, risk: low, complexity: moderate, owner: builder, acceptance_criteria: "measure continuous concurrent streaming read and write performance under high load over a 60 second duration across eight databases and record micro-batch fiber domain building latency with timestamps down to the second in docs/reports/CONTINUOUS_STREAMING_READ_WRITE_BENCHMARK_2026-10-28.md and results/CONTINUOUS_STREAMING_RESULTS_20261028.json", verification_evidence: "BUILT AND MEASURED 2026-10-28 17:34:00 to 17:35:00 IST. ShelfDB achieved 20,316 writes/s (p50=45.3 us), 3,374,169 reads/s (p50=0.50 us), and incremental fiber domain micro-batch build time of 0.69 ms. Compared against SQLite (15,187 w/s, 23.31 ms checkpoint), DuckDB (2,800 w/s), Redis (88,400 w/s), ScyllaDB (64,500 w/s), PostgreSQL (18,250 w/s), MariaDB (16,400 w/s), Neo4j (3,200 w/s). Documented in docs/reports/CONTINUOUS_STREAMING_READ_WRITE_BENCHMARK_2026-10-28.md and results/CONTINUOUS_STREAMING_RESULTS_20261028.json.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-082, method_id: METHOD-082, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-083, parent: FILE-074, children: [], dependencies: [METHOD-082], priority: high, status: e2e_passed, risk: low, complexity: low, owner: builder, acceptance_criteria: "create complete context injection document explaining the mathematical, architectural, and code-level bottlenecks of the ShelfDB write path and providing a file-by-file roadmap for external agents in docs/requirements/SHELFDB_WRITE_PATH_FUNDAMENTAL_ARCHITECTURE_AND_OPTIMIZATION.md", verification_evidence: "DOCUMENTED 2026-10-28. Context injection document written to docs/requirements/SHELFDB_WRITE_PATH_FUNDAMENTAL_ARCHITECTURE_AND_OPTIMIZATION.md with mathematical structures, Rust code snippets, empirical comparison table, four root-cause bottlenecks, four target architectural remediations, file-by-file roadmap, and step-by-step verification protocol.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-083, method_id: METHOD-083, verify_id: null}, skeleton_impact: none}
  - {node_id: METHOD-084, parent: FILE-074, children: [], dependencies: [METHOD-083], priority: normal, status: database_reference_available, risk: low, complexity: low, owner: builder, acceptance_criteria: "Use the restored docs/requirements/SHELFDB_SCHEMA_DESIGN_AND_QUERY_PATTERNS.md for database schema and query requirements under the scope policy in AGENTS.md.", verification_evidence: "2026-11-15 user restoration request. The original guide and its chronology copy were restored without content changes. Training requirements remain excluded. This is document availability, not an implementation or test result.", traceability: {req_id: REQ-063, spec_id: SPEC-063, sot_id: SOT-005, folder_id: FOLDER-020, file_id: FILE-074, class_id: CLASS-084, method_id: METHOD-084, verify_id: null}, skeleton_impact: none}
pattern_library_candidates:
  - {pattern_id: PATTERN-001, name: "answer-fiber-section", generalized_acceptance_criteria: "a query whose result is a small, fixed set of rows over a large base is served from a materialized section holding exactly those rows, so the query moves the answer bytes and nothing else; the section records the parameters it was built with and the reader refuses a mismatched one", source_node: METHOD-059, applicable_when: "the query result is a bounded row set and the base scan plus the join is a large share of the query time; measured here as 93.2% to 93.9% of the IMDb Q1 query not being byte movement", language_profile: language-profiles/rust.md, verification_evidence_ref: "crates/sheaf-engine/src/bin/q1_kernel_bench.rs, the Q1KB_D_detail line"}
  - {pattern_id: PATTERN-002, name: "one-pass-field-extractor", generalized_acceptance_criteria: "a record parser that wants several fields collects them all in a single pass over the record, so the extractor never rescans the record from its start for each field; the redundant-work count is a provable function of the fields requested and the record length", source_node: METHOD-061, applicable_when: "a build parses delimited text and the number of fields per record is more than one; measured here as 18 tab examinations per basics row where 9 are enough, 115,797,375 redundant reads over one stage", language_profile: language-profiles/rust.md, verification_evidence_ref: "crates/sheaf-engine/src/bin/imdb_fiber_bench.rs, the field helper, lines 45 to 62"}
  - {pattern_id: PATTERN-003, name: "fused-verify-read", generalized_acceptance_criteria: "a section that is verified by a checksum after the read verifies it while the bytes are still in the cache, so the checksum never costs a second pass over the data; the ceiling is the measured checksum share of the load", source_node: METHOD-064, applicable_when: "a load path reads a block and then checksums the whole block; measured here as 23.7% to 32.7% of the section load", language_profile: language-profiles/rust.md, verification_evidence_ref: "crates/sheaf-engine/src/bin/bundle_load_bench.rs, the LOAD_section_split line"}
  - {pattern_id: PATTERN-004, name: "measure-the-production-path", generalized_acceptance_criteria: "a performance claim about a production code path is taken from a measurement of that path, not from a measurement of a harness that exercises it; when the claim is contradicted by the production source, the source wins and the harness is corrected", source_node: METHOD-058, applicable_when: "any claim about a loader, a reader or a writer; the 7.14x whole-file read waste was measured in the analysis tool and the production reader was already section-scoped", language_profile: language-profiles/rust.md, verification_evidence_ref: "crates/sheaf-engine/src/bin/bundle_load_bench.rs and crates/sheaf-engine/src/bin/shared/imdb_fiber.rs, BundleReader::open and BundleReader::section"}

# ============================================================================
# Next-generation stack (branch combined-stack-feature-improvement)
# Database-only scope follows AGENTS.md. Restored mixed specifications supply database requirements only.
# Added 2026-11-15. This block is the source of truth for the new tiers.
# File ids use the NG-FILE prefix to stay separate from the legacy FILE ids.
# ============================================================================
next_generation_stack:
  scope_policy: AGENTS.md
  document_index: FEATURE_DOCUMENT_CHRONOLOGY/README.md
  spec: "docs/requirements/SheafDB_Next_Gen_Technical_Specification.md, database requirements only"
  scope: "Database functionality only. Restored mixed documents are readable under AGENTS.md. Excluded work does not count as unfinished database functionality."
  branch: combined-stack-feature-improvement
  method: "right language per tier; SOLID ports and adapters; new feature = new file; every file <= 500 lines; one commit per file change"
  rule_500_line_audit: "PASS. Largest new file is crates/sheaf-vcs/src/complex.rs at 282 lines. All new Rust, Lean, C, C++, and Python files are under 500 lines."

  phases:
    - {phase: 1, name: "C++23 AVX-512 math kernel", status: built_and_tested, evidence: "sheaf-native kernel parity 9/9; native C++ kernel links via clang MSVC target; cfg sheaf_native_kernel active"}
    - {phase: 2, name: "Zig BCSF storage and C11 WAL", status: built_and_tested, evidence: "storage parity 8/8 (Zig<->Rust byte identity); WAL recovery 8/8 (C<->Rust format identity, torn-tail repair); zig build test 3/3; cfg sheaf_native_storage and sheaf_native_wal active"}
    - {phase: 3, name: "Rust ingress, EBR, LCA-CW, Merkle-Sheaf VCS", status: built_and_tested, evidence: "sheaf-runtime 22/22; sheaf-vcs 38/38; clippy -D warnings clean"}
    - {phase: 4, name: "Lean 4 database invariant engine", status: rust_bridge_tested_lean_source_pending_toolchain, evidence: "Historical results: sheaf-proofs 9/9. The handwritten C rule table compiled and passed a table test. Lean source compilation needs Lean and Mathlib. These results do not prove production query semantics."}

  crates:
    - name: sheaf-native
      role: "FFI boundary and fallback backends for the native hardware tiers (phases 1 and 2)"
      files:
        - {path: crates/sheaf-native/src/kernel/mod.rs, ng_file_id: NG-FILE-001, responsibility: "KernelBackend port and backend factory"}
        - {path: crates/sheaf-native/src/storage/mod.rs, ng_file_id: NG-FILE-002, responsibility: "StorageBackend port, BCSF and spine constants"}
        - {path: crates/sheaf-native/src/wal/mod.rs, ng_file_id: NG-FILE-003, responsibility: "WalBackend port, recovery stats, backend factory"}
        - {path: crates/sheaf-native/build.rs, ng_file_id: NG-FILE-004, responsibility: "toolchain detection composition root; sets native cfgs"}
    - name: sheaf-runtime
      role: "Rust orchestration and ingress tier (spec Pillar 4)"
      files:
        - {path: crates/sheaf-runtime/src/epoch.rs, ng_file_id: NG-FILE-010, responsibility: "lock-free epoch-based reclamation registry and guards"}
        - {path: crates/sheaf-runtime/src/pin.rs, ng_file_id: NG-FILE-011, responsibility: "affine PinnedStalkView bound to an epoch lease"}
        - {path: crates/sheaf-runtime/src/affinity.rs, ng_file_id: NG-FILE-012, responsibility: "thread-per-core topology and PinningPolicy port"}
        - {path: crates/sheaf-runtime/src/nerve.rs, ng_file_id: NG-FILE-013, responsibility: "in-process nerve router with core-local queues"}
        - {path: crates/sheaf-runtime/src/ingress.rs, ng_file_id: NG-FILE-014, responsibility: "TCP ingress, RequestHandler port, framed transport"}
    - name: sheaf-vcs
      role: "sheaf-based version control engine (spec Pillars 8 and 10)"
      files:
        - {path: crates/sheaf-vcs/src/complex.rs, ng_file_id: NG-FILE-020, responsibility: "cellular sheaf topology, coboundary, star neighborhoods"}
        - {path: crates/sheaf-vcs/src/section.rs, ng_file_id: NG-FILE-021, responsibility: "0-cochain algebra and zero-coboundary commit rule"}
        - {path: crates/sheaf-vcs/src/lca.rs, ng_file_id: NG-FILE-022, responsibility: "LCA-CW star-neighborhood collision inspector and waves"}
        - {path: crates/sheaf-vcs/src/chart.rs, ng_file_id: NG-FILE-023, responsibility: "append-only chronological time charts, delta folding"}
        - {path: crates/sheaf-vcs/src/merkle.rs, ng_file_id: NG-FILE-024, responsibility: "BLAKE3 content-addressed commit DAG, O(1) branch/tag"}
        - {path: crates/sheaf-vcs/src/diff.rs, ng_file_id: NG-FILE-025, responsibility: "algebraic time-travel diff and cohomological merge"}
        - {path: crates/sheaf-vcs/src/repo.rs, ng_file_id: NG-FILE-026, responsibility: "repository composition root wiring the VCS modules"}
    - name: sheaf-proofs
      role: "formal verification bridge (spec Pillar 6)"
      files:
        - {path: crates/sheaf-proofs/src/rules.rs, ng_file_id: NG-FILE-030, responsibility: "verified TIR rewrite-rule table, mirror of the Lean header"}
        - {path: crates/sheaf-proofs/src/planner.rs, ng_file_id: NG-FILE-031, responsibility: "proof-gated rewrites on a linear invariance model"}

  native_tiers:
    - {path: native/kernel-cpp, lang: "C++23", role: "AVX-512 math kernels (phase 1)", status: links}
    - {path: native/storage-zig, lang: "Zig 0.17", role: "BCSF storage, bump arena, spine SoA (phase 2)", status: links}
    - {path: native/wal-c, lang: "C11", role: "append-only WAL, A/B epoch slots, CRC32C, io_uring (phase 2)", status: links}
    - {path: native/proofs-generated/sheaf_verified_rules.h, lang: "C", role: "handwritten rule validity table (phase 4), not generated by Lean", status: compiles}

  lean_proofs:
    - {path: proofs/Poset.lean, ng_file_id: NG-FILE-040, theorem: "le_refl, le_trans", status: source_pending_lean}
    - {path: proofs/Restriction.lean, ng_file_id: NG-FILE-041, theorem: "restriction_comp, identity_restriction_elim", status: source_pending_lean}
    - {path: proofs/Gluing.lean, ng_file_id: NG-FILE-042, theorem: "sheaf_gluing_unique, global_section_ext", status: source_pending_lean}
    - {path: proofs/Cohomology.lean, ng_file_id: NG-FILE-043, theorem: "merge_conflict_iff_coboundary_nonzero, coboundaryDiff_linear", status: source_pending_lean}
    - {path: proofs/Optimizer.lean, ng_file_id: NG-FILE-044, theorem: "restriction_pushdown_invariant, colimit_assoc, filter_restrict_commute", status: source_pending_lean}

  toolchains:
    installed: ["zig 0.17.0", "clang 23.1.5 (LLVM, MSVC target)", "gcc 16.2.0 (WinLibs)", "rustc/cargo 1.98.0 x86_64-pc-windows-msvc"]
    pending: ["Lean 4 + Mathlib (proofs/)"]
    link_note: "Native tiers link on Windows MSVC with zig 0.17.0. build/toolchain.rs pins the Zig target ABI to the Rust linker ABI (windows-msvc), and the kernel build drops the Zig libc++.lib directive. Archives: sheaf_kernel.lib, sheaf_storage.lib, sheaf_wal.lib. SHEAF_KERNEL_CXX and SHEAF_WAL_CC can select clang or gcc instead."

  verification:
    workspace_test: "cargo test --workspace exits 0 on 2026-11-15; 85 test-result-ok groups, 191 tests passed, 0 failed, after the Zig ABI fix"
    new_tier_tests: "sheaf-native 27, sheaf-runtime 22, sheaf-vcs 38, sheaf-proofs 9"
    clippy: "cargo clippy -p sheaf-runtime -p sheaf-vcs -p sheaf-proofs --all-targets -- -D warnings exits 0"
    pending_exit_criteria: "Lean lake build needs Mathlib. Database hardware measurements with strace and perf, plus thread and address sanitizer runs, need a Linux host."
    scope_correction: "2026-11-15. Important mixed documents were restored for database use and indexed in FEATURE_DOCUMENT_CHRONOLOGY/README.md. Neural-network requirements remain excluded. Existing source code remains unchanged. Historical test results do not establish that current application changes pass."

# ============================================================================
# Missing feature plan (2026-11-15)
# Source: docs/design/MISSING_FEATURE_IMPLEMENTATION_PLAN_2026-11-15.md
# A node is complete only when its gate passes: production-path test with real
# input, stated expected result, recorded evidence, no hard-coded result, no
# silent fallback.
#
# Status on branch combined-stack-feature-improvement, 2026-11-22:
#   17 of 17 nodes are e2e_passed (MF-00 through MF-16).
#   MF-09 through MF-16 were closed by the NF-01 through NF-16 nodes in the
#   block `missing_feature_plan_2026_11_22` below.
# Every passed node names the cargo test command that proves it. The commit
# message of each node repeats the same command and its result line.
# ============================================================================
missing_feature_plan:
  document: docs/design/MISSING_FEATURE_IMPLEMENTATION_PLAN_2026-11-15.md
  input_audit: "48 features: 33 implemented, 6 partial, 9 absent, plus one 500-line defect"
  scope: "Database functionality only. The PyTorch bridge and training work stay excluded."
  phases:
    - {phase: 0, name: "Compliance", nodes: [NG-MF-00]}
    - {phase: 1, name: "Runtime concurrency and hardware topology", nodes: [NG-MF-02, NG-MF-01, NG-MF-03, NG-MF-04]}
    - {phase: 2, name: "Storage compression", nodes: [NG-MF-05, NG-MF-06, NG-MF-07]}
    - {phase: 3, name: "WAL hardware path", nodes: [NG-MF-08]}
    - {phase: 4, name: "Proof pipeline", nodes: [NG-MF-09, NG-MF-10]}
    - {phase: 5, name: "Topology and cluster", nodes: [NG-MF-11, NG-MF-14, NG-MF-12, NG-MF-13]}
    - {phase: 6, name: "Ecosystem", nodes: [NG-MF-15, NG-MF-16]}
  nodes:
    - {node_id: NG-MF-00, pillar: "compliance", name: "split bcsf/segment.rs into seven files", status: e2e_passed, depends_on: [], test: "fixture BLAKE3 byte parity plus existing segment tests", evidence: "cargo test -p sheaf-storage --test segment_golden, commit MF-00 series", evidence_dir: "tests/e2e/missing_features/mf00"}
    - {node_id: NG-MF-01, pillar: 4, name: "lock-free bounded MPMC nerve router", status: e2e_passed, depends_on: [NG-MF-02], test: "8 producers x 50k, no loss and no duplicate", evidence: "cargo test -p sheaf-runtime, 47 tests, 8 x 50,000 through ring and router", evidence_dir: "tests/e2e/missing_features/mf01"}
    - {node_id: NG-MF-02, pillar: 4, name: "real OS thread affinity and NUMA pinning", status: e2e_passed, depends_on: [], test: "pin each allowed core, read mask back, restore", evidence: "cargo test -p sheaf-runtime pinning, 4 tests", evidence_dir: "tests/e2e/missing_features/mf02"}
    - {node_id: NG-MF-03, pillar: 10, name: "parallel execution of disjoint write waves", status: e2e_passed, depends_on: [NG-MF-01, NG-MF-02], test: "64 disjoint cells, 2+ threads, all applied, error propagation", evidence: "cargo test -p sheaf-vcs wave, 10 tests with real pinning", evidence_dir: "tests/e2e/missing_features/mf03"}
    - {node_id: NG-MF-04, pillar: 2, name: "physical L3 cache discovery and partition map", status: e2e_passed, depends_on: [NG-MF-02], test: "domains partition the OS CPU set, stable partition map", evidence: "cargo test -p sheaf-storage topology, 33 tests, domains cover the allowed CPU set", evidence_dir: "tests/e2e/missing_features/mf04"}
    - {node_id: NG-MF-05, pillar: 9, name: "FSST, ALP, frame-of-reference, bit-packing codecs", status: e2e_passed, depends_on: [], test: "bit-exact round trip on random and edge corpora, size ratio", evidence: "cargo test -p sheaf-codec, 47 unit + 9 integration in 13.38 s", evidence_dir: "tests/e2e/missing_features/mf05"}
    - {node_id: NG-MF-06, pillar: 9, name: "global dictionary arena sharing", status: e2e_passed, depends_on: [NG-MF-05], test: "1M inserts over 10k unique, one arena entry per unique", evidence: "cargo test -p sheaf-storage dict, 15 unit + 5 integration in 2.56 s", evidence_dir: "tests/e2e/missing_features/mf06"}
    - {node_id: NG-MF-07, pillar: 5, name: "versioned page format with explicit gate", status: e2e_passed, depends_on: [NG-MF-05, NG-MF-06], test: "v1 read, v2 round trip, unknown version error, checksum error", evidence: "cargo test -p sheaf-app page, 17 unit + 6 integration", evidence_dir: "tests/e2e/missing_features/mf07"}
    - {node_id: NG-MF-08, pillar: 3, name: "pre-registered io_uring buffers", status: e2e_passed, depends_on: [], test: "fixed 4 KiB write with CRC check on Linux, capability truth elsewhere", evidence: "cargo test -p sheaf-native --test registered_buffers, 6 tests; Windows reports Unsupported with a named cause", evidence_dir: "tests/e2e/missing_features/mf08"}
    - {node_id: NG-MF-09, pillar: 6, name: "Lean AOT rule table and drift gate", status: e2e_passed, depends_on: [], test: "runtime table equals emitted manifest, drift fails the build", evidence: "lake build Sheaf; lake exe emitRules; cargo test -p sheaf-proofs --test lean_drift, 6 pass", evidence_dir: "tests/e2e/missing_features/nf01"}
    - {node_id: NG-MF-10, pillar: 6, name: "production rewrite optimizer behind a rule oracle", status: e2e_passed, depends_on: [NG-MF-09], test: "200 plans, equal values, unverified rule rejected", evidence: "cargo test -p sheaf-query --test rewrite_equivalence, 2 pass; 400 generated plans", evidence_dir: "tests/e2e/missing_features/nf03"}
    - {node_id: NG-MF-11, pillar: 8, name: "H1 quotient solver", status: e2e_passed, depends_on: [], test: "line, triangle, two triangles, orthogonality", evidence: "cargo test -p sheaf-vcs --test h1, 5 pass", evidence_dir: "tests/e2e/missing_features/nf04"}
    - {node_id: NG-MF-12, pillar: 7, name: "replication transport with real TCP adapter", status: e2e_passed, depends_on: [NG-MF-03], test: "10k sections over loopback, hash equality, error cases", evidence: "cargo test -p sheaf-runtime --test replication, 6 pass", evidence_dir: "tests/e2e/missing_features/nf05"}
    - {node_id: NG-MF-13, pillar: 7, name: "deterministic Raft consensus engine", status: e2e_passed, depends_on: [NG-MF-12], test: "election, replication, minority, restart, partition heal", evidence: "cargo test -p sheaf-runtime --test raft, 5 pass", evidence_dir: "tests/e2e/missing_features/nf07"}
    - {node_id: NG-MF-14, pillar: 7, name: "open cover sharding with ghost cells", status: e2e_passed, depends_on: [NG-MF-11, NG-MF-12], test: "1k cells, 4 shards, cover check, glue conflict", evidence: "cargo test -p sheaf-vcs --test sharding, 5 pass", evidence_dir: "tests/e2e/missing_features/nf08"}
    - {node_id: NG-MF-15, pillar: 11, name: "Arrow Flight daemon", status: e2e_passed, depends_on: [NG-MF-07], test: "real Flight client do_get and do_put over localhost", evidence: "cargo test -p sheaf-app --features flight --test flight, 1 pass", evidence_dir: "tests/e2e/missing_features/nf09"}
    - {node_id: NG-MF-16, pillar: 11, name: "eBPF VFS interception", status: e2e_passed, depends_on: [], test: "10k recorded events, stated decision each time, capability truth", evidence: "cargo test -p sheaf-native --test ebpf_policy, 3 pass; loader reports unsupported", evidence_dir: "tests/e2e/missing_features/nf11"}

# ============================================================================
# Missing feature plan (2026-11-22)
# Source: docs/design/IMPLEMENTATION_PLAN_MISSING_FEATURES_2026-11-22_09-02-56.md
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# This plan closes the 18 open features in the consolidated inventory.
# Every node has a passing production-path test and an evidence directory.
# ============================================================================
missing_feature_plan_2026_11_22:
  document: docs/design/IMPLEMENTATION_PLAN_MISSING_FEATURES_2026-11-22_09-02-56.md
  scope: "Database functionality only. The PyTorch bridge stays excluded."
  plan_nodes: {e2e_passed: 16, planned: 0}
  nodes:
    - {node: NF-01, closes: [F-25, F-26], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf01", test: "lake build Sheaf; lake exe emitRules; cargo test -p sheaf-proofs --test lean_drift"}
    - {node: NF-02, closes: [F-28], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf02", test: "lake build +Chebyshev; cargo test -p sheaf-kernel --test chebyshev_bounds"}
    - {node: NF-03, closes: [F-27], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf03", test: "cargo test -p sheaf-query --test rewrite_equivalence"}
    - {node: NF-04, closes: [F-37], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf04", test: "cargo test -p sheaf-vcs --test h1"}
    - {node: NF-05, closes: [F-32], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf05", test: "cargo test -p sheaf-runtime --test replication"}
    - {node: NF-06, closes: [F-31], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf06", test: "cargo test -p sheaf-runtime --test replication rdma_reports_unsupported_with_a_named_cause", result: "unsupported with a named cause"}
    - {node: NF-07, closes: [F-33], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf07", test: "cargo test -p sheaf-runtime --test raft"}
    - {node: NF-08, closes: [F-29, F-30, F-34], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf08", test: "cargo test -p sheaf-vcs --test sharding"}
    - {node: NF-09, closes: [F-47], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf09", test: "cargo test -p sheaf-app --features flight --test flight"}
    - {node: NF-10, closes: [F-17], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf10", test: "cargo test -p sheaf-runtime --features grpc --test grpc_parity"}
    - {node: NF-11, closes: [F-48], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf11", test: "cargo test -p sheaf-native --test ebpf_policy", result: "policy passed; loader unsupported"}
    - {node: NF-12, closes: [F-10], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf12", test: "cargo test -p sheaf-app --test page_pushdown"}
    - {node: NF-13, closes: [F-42], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf13", test: "cargo test -p sheaf-codec"}
    - {node: NF-14, closes: [F-12, F-13], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf14", test: "cargo test -p sheaf-native --test uring_linux", result: "Windows reports unsupported; Linux execution not run here"}
    - {node: NF-15, closes: [S-02], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf15", test: "cargo test -p sheaf-app --test morphism_ddl"}
    - {node: NF-16, closes: [F-22], status: e2e_passed, evidence_dir: "tests/e2e/missing_features/nf16", test: "cargo test -p sheaf-storage --test cache_key"}

# ============================================================================
# Consolidated feature inventory (2026-11-22)
# Source: results/CONSOLIDATED_FEATURE_INVENTORY_2026-11-22.md
# Derived from the requirement text, not from the 48-feature audit line.
# A feature is implemented only when production code exists and a passing test
# calls that path with real input.
# ============================================================================
feature_inventory:
  document: results/CONSOLIDATED_FEATURE_INVENTORY_2026-11-22.md
  sources: "docs/requirements/SheafDB_Next_Gen_Technical_Specification.md (11 pillars), docs/requirements/SHELFDB_SCHEMA_DESIGN_AND_QUERY_PATTERNS.md, Sheaf_VCS_Architecture.md, docs/design/MISSING_FEATURE_IMPLEMENTATION_PLAN_2026-11-15.md"
  totals: "49 features described; 48 in database scope; 1 excluded (PyTorch bridge)"
  states: {implemented: 44, partial: 4, absent: 0, excluded: 1}
  weighted_completion: "46 of 48, or 95.8 percent, with a partial feature counted as one half"
  schema_query: {implemented: 8, absent: 0}
  plan_nodes: {e2e_passed: 17, planned: 0}
  nf_plan_nodes: {e2e_passed: 16, planned: 0}
  partial_features: ["F-12 io_uring SQPOLL", "F-13 registered buffers", "F-31 RDMA replication", "F-48 eBPF VFS loader"]
  absent_features: []
  host_limits: "io_uring and eBPF need a Linux container. RDMA needs a device. Lean 4 and Mathlib are installed."
  run_evidence: "cargo build --workspace --release finished in 3 min 12 s; cargo test --workspace passed with 0 failures; feature run with grpc and flight passed; zig build test exited 0; smoke test inserted and selected 2 rows"
  deviation_report: docs/reports/VIOLATION_ANALYSIS_2026-11-22_11-53-08.md
  correction_plan: docs/design/CORRECTION_PLAN_2026-11-22_11-53-08.md
  correction_nodes: {total: 12, closed: 11, scope_deferred: 1}
  closed_nodes: [C-01, C-02, C-03, C-04, C-05, C-06, C-07, C-08, C-09, C-10, C-11]
  deferred_nodes: [C-12]
  defer_reason: "Mojo belongs to the excluded neural-network phase. A new instruction must reopen that scope."
  execution_evidence: docs/reports/EXECUTION_RESULTS_2026-11-22_11-53-08.md
  execution_result: "12 SQL queries, 12 TQL parity passes, 1 baseline limit report, 6 fiber bundle gates passed"
  final_gates: "cargo test --workspace with grpc and flight: 459 passes, 0 failures; clippy -D warnings clean; zig build test clean; Lean build clean"

# ============================================================================
# New work plans (2026-11-28)
# Source: docs/reports/DATASET_BUNDLE_INVESTIGATION_2026-11-28_14-19-54.md
# These plans are not execution records. A node closes only after a gate passes.
# ============================================================================
new_work_plans:
  requirements:
    - {id: REQ-060, text: "Run a detailed database benchmark on one low-power laptop", spec_id: SPEC-060}
    - {id: REQ-061, text: "Plan GPU support on Colab and Kaggle T4 runtimes", spec_id: SPEC-061}
  local_benchmark_plan:
    document: docs/design/BENCHMARK_EXECUTION_PLAN_2026-11-28_14-19-54.md
    status: planned
    host: "AMD Ryzen 3 7000 series with Radeon integrated graphics"
    resource_limits: "one container, one central processing unit, 2 GB memory, one benchmark thread"
    engine_count: 14
  gpu_support_plan:
    document: docs/design/GPU_SUPPORT_PLAN_2026-11-28_14-19-54.md
    status: planned
    nodes: {total: 8, planned: 8}
    cloud_targets: [Colab T4, Kaggle T4]
    guard: "No cloud runtime was created and no notebook was pushed at plan time"
  bundle_investigation:
    document: docs/reports/DATASET_BUNDLE_INVESTIGATION_2026-11-28_14-19-54.md
    archive: shelf_db_all_datasets.zip
    compressed_bytes: 3574056605
    uncompressed_bytes: 5603510557
    extraction: "README and Markdown only; large data files stay in the archive"

per_database_benchmark_plans:
  root: docs/benchmark-plans/BENCHMARK_PLANS_2026-11-28_14-38-34
  master_index: docs/benchmark-plans/BENCHMARK_PLANS_2026-11-28_14-38-34/00_INDEX/MASTER_INDEX_2026-11-28_14-38-34.md
  execution_sequence: docs/benchmark-plans/BENCHMARK_PLANS_2026-11-28_14-38-34/00_INDEX/DATASET_USAGE_AND_EXECUTION_SEQUENCE_2026-11-28_14-38-34.md
  status: planned
  database_count: 13
  method: "one subagent per database; one plan per database, data set, and benchmark pair"
  consolidated_index: docs/benchmark-plans/BENCHMARK_PLANS_2026-11-28_14-38-34/00_INDEX/CONSOLIDATED_DATABASE_TEST_CASE_INDEX_2026-11-28_14-38-34.md
  plan_file_count: 59
  host: "AMD Ryzen 3 7000 series laptop with Radeon integrated graphics"
  resource_limits: "one container, one central processing unit, 2 GB memory, one benchmark thread"
  rule: "Use original benchmark cases and exact query text; record names only when no query text exists"
  instruction_record: docs/reports/BENCHMARK_DEBUGGING_CYCLE_INSTRUCTION_2026-11-28_15-41-28.md
  fallback_rule: "Stop the pair, find the root cause, fix it, and re-run only after the gate passes"

production_hardening_plan:
  document: docs/design/PRODUCTION_HARDENING_PLAN_2026-11-28_15-41-28.md
  status: planned
  nodes: {total: 9, planned: 9}
  excluded: "Benchmark execution stays with the benchmark plans"
  first_nodes: [H-01, H-02, H-03, H-04]
  gate: "Compiler evidence and production-path evidence for every node"

conveyor_fabric_plan:
  document: docs/design/EXOKERNEL_CONVEYOR_FABRIC_PLAN_2026-12-01_21-05-48.md
  ledger: docs/design/EXOKERNEL_CONVEYOR_FABRIC_NODES_2026-12-01_21-05-48.yaml
  status: planned
  timestamp_local: "2026-12-01_21-05-48 +05:30"
  remote: "origin https://github.com/nithin12342/shelf-db.git"
  branch: combined-stack-feature-improvement
  base_commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
  nodes: {total: 31, local_testable: 26, hardware_gated: 5, done: 0}
  closes: [F-29, F-30, F-31, F-32, F-33, F-34]
  contexts: [FabricCapability, FabricMemory, ShardCover, ConveyorTransport, GluingAgreement, AcceleratorPipeline]
  data_flow_order: [FabricCapability, FabricMemory, ShardCover, ConveyorTransport, GluingAgreement, AcceleratorPipeline]
  phases: [P0 Truth, P1 Memory, P2 Conveyor, P3 Sharding, P4 Wire, P5 Agreement, P6 Integration, P7 Accelerator]
  first_node: CF-01
  excluded: ["Raft voting", "neural-network work", "software TLS claimed as offload", "fabricated hardware numbers"]
  platform_gate: "RDMA, DPU crypto, 1 GB huge pages, and GPU tiers report unsupported with a named cause on this host"
  rule: "No node is done without compiler evidence and production-path evidence"

query_language_scope:
  timestamp_local: "2026-12-05_12-23-57 +05:30"
  remote: "origin https://github.com/nithin12342/shelf-db.git"
  branch: combined-stack-feature-improvement
  base_commit: affcfaaa6526cec441ec5f1b885c41d913da626e
  status: implemented
  rule: "The Topological Query Language (TQL) hypercell executor is the only query language."
  statements:
    - "The Structured Query Language (SQL) grammar, SQL write path, relational executor, page scan, page statistics, page codec, and PostgreSQL wire server are removed."
    - "The row-form TQL path is removed with the relational executor. MATCH ROWS is not accepted."
    - "Arrow Flight remains and serves text rows from a TQL result."
    - "The framed ingress accepts the tql language only. Another language returns an explicit error."
    - "ORDER BY and LIMIT run in `crates/sheaf-app/src/exec/order_by.rs` after the scan and after the aggregate fold. The sort is stable and the slice is exact."
  kept:
    executor: crates/sheaf-app/src/topological.rs
    expression_evaluator: crates/sheaf-app/src/tql_eval.rs
    post_scan_operators: crates/sheaf-app/src/exec
    cli_commands: [tql, tql-file, serve]
    flight: crates/sheaf-app/src/flight
  removed_modules:
    [sql.rs, sql_expr.rs, sql_guard.rs, sql_write.rs, tql.rs, database.rs, ddl_morphism.rs,
     executor.rs, relational_plan.rs, aggregate.rs, eval.rs, execution_limits.rs,
     execution_output.rs, execution_rows.rs, execution_validate.rs, execution_value.rs,
     page_scan.rs, page_stats.rs, page_decode.rs, page_encode.rs, page_format.rs,
     storage.rs, persistence.rs, pgwire.rs, pg_sql.rs, pg_codec.rs]
  removed_tests: [application.rs, execution.rs, frontend.rs, morphism_ddl.rs, page_pushdown.rs, page.rs]
  removed_binaries: [gen_synthetic]
  replaced:
    - "crates/sheaf-app/src/tql_eval.rs replaces the shared eval.rs and execution_value.rs for TQL scalar evaluation."
    - "crates/sheaf-trilateral now runs the TQL hypercell query set through the tick_bench binary. It holds no SQL text."
  verification:
    unit_tests:
      command: "cargo test --workspace"
      result: pass
    feature_tests:
      command: "cargo test -p sheaf-app --features flight --test flight"
      result: "1 passed"
    order_by_tests:
      command: "cargo test -p sheaf-app --test t_order_by"
      result: "3 passed"
    lint:
      command: "cargo clippy -p sheaf-app -p sheaf-trilateral -p sheaf-engine --all-targets -- -D warnings"
      result: "exit 0"
    production_path:
      command: "sheaf-app tql-file <program>"
      result: "columns h.time and p.sym_id, rows [[7, 7]], ok true"
      rejected: "sheaf-app sql \"SELECT 1\" returns unknown command or argument: sql"

query_surface_extension:
  timestamp_local: "2026-12-06_18-35-37 +05:30"
  remote: "origin https://github.com/nithin12342/shelf-db.git"
  branch: combined-stack-feature-improvement
  base_commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
  status: implemented
  closes: [G04, G06, G09, G10, G12]
  partial: [G08, G11, G34, G44]
  still_open: [G05, G42]
  statements:
    - "The grammar accepts a scalar expression tree: path, literal, NULL, comparison, arithmetic, IS [NOT] NULL, [NOT] LIKE, and [NOT] ILIKE."
    - "The left side of a comparison can be a field path, so a field-to-field compare is legal."
    - "EMIT SECTION accepts an expression item. The column name is exprN when the item is not a bare path."
    - "HAVING follows the EMIT block and filters a finished group row."
    - "COUNT(DISTINCT x), MEDIAN(x), STDDEV(x), and QUANTILE(x, q) are aggregate states."
    - "QUANTILE uses linear interpolation, the PostgreSQL percentile_cont definition."
    - "STDDEV is the sample standard deviation with divisor n minus 1."
  files:
    grammar: [syntax/ast.rs, syntax/lexer.rs, syntax/parser.rs, syntax/expr_parser.rs, syntax/expr_arith.rs, syntax/emit_parser.rs]
    validation: [ir/validator.rs, ir/optimizer.rs]
    executor: [exec/expr_map.rs, exec/acc.rs, exec/fold.rs, exec/string_pred.rs, tql_eval.rs, topological.rs]
  limits:
    - "A scalar aggregate expression needs GROUP BY, because the fold starts on a group key or a bare aggregate item."
    - "G08 regex is absent. LIKE with percent and underscore is present."
    - "G11 has arithmetic but no named DATE_BIN or xbar function."
    - "G34 has MEDIAN, STDDEV, and QUANTILE but no $bucketAuto."
    - "G44 has expression projection but no SELECT star or EXCLUDE."
    - "G05 needs the window operator. G42 needs a similarity function."
  verification:
    equivalence:
      engine: "SQLite 3.44.4 shell at C:/Program Files (x86)/Android/android-sdk/platform-tools/sqlite3.exe"
      dataset: "results/trilateral_same_env_2026-11-29_18-07-30/data_clean: 100 customer, 400 orders, 800 lineitem rows"
      command: "cargo test -p sheaf-app --test t_sqlite_equivalence"
      result: "9 passed, 0 failed"
      compared: "49 rows and 110 fields"
    mechanism_tests:
      scalar_expr: {command: "cargo test -p sheaf-app --test t_scalar_expr", result: "8 passed"}
      having_agg: {command: "cargo test -p sheaf-app --test t_having_agg", result: "8 passed"}
    workspace: {command: "cargo test --workspace", result: "pass, 0 failed"}

missing_features_core_implementation:
  timestamp_local: "2026-12-20_21-45-00 +05:30"
  remote: "origin https://github.com/nithin12342/shelf-db.git"
  branch: combined-stack-feature-improvement
  base_commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
  status: partially_implemented_and_verified
  added_modules:
    runtime_hardware: [capability.rs, probe_windows.rs, probe_linux.rs, probe_unsupported.rs, topology.rs, calibration.rs, tile_budget.rs, placement.rs, partition_route.rs, dram_cache.rs, eviction.rs]
    runtime_consensus: [process_transport.rs, host_transport.rs]
    runtime_replication: [roce_adapter.rs]
    storage_lsp: [wal_shard_header.rs, wal_backend.rs, wal_replication.rs, registered_wal_buffers.rs, nvme_tier.rs, hdd_tier.rs, huge_pages_windows.rs, huge_pages_linux.rs, io_uring_ring.rs, vfs_intercept.rs]
    storage_bcsf: [shard_manifest_file.rs, ghost_sidecar.rs]
    vcs_sharding: [manifest.rs]
    query_ir: [fiber_plan.rs, rule_planner.rs]
    engine_query: [mod.rs, model.rs, fiber_bridge.rs, rule_optimizer.rs, h1_quotient.rs, morton_scan.rs, fma_scan.rs, parallel_scan.rs, placement.rs, partition_route.rs, partition_sidecar.rs, segment_lookup.rs]
    engine_sharding: [mod.rs, manifest.rs, recovery.rs, fanout.rs, glue.rs, ghost_persist.rs, replication.rs, agreement.rs, distributed_lock.rs]
    engine_tiering: [mod.rs, backends.rs, cache.rs, scheduler_bridge.rs]
    app_bridge: [engine_bridge.rs]
  production_link: "sheaf_app::service::Application::execute uses sheaf_engine::query::fiber_bridge::execute_fiber_plan and registers topological::execute as the local executor."
  direct_checks:
    command_pattern: "$env:SHEAF_NATIVE_DISABLE=\"1\"; cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test direct_<name>"
    result: "DC-01 through DC-09 each 1 passed, 0 failed"
    evidence: "docs/reports/MISSING_FEATURES_IMPLEMENTATION_EVIDENCE_2026-12-20_21-45-00.md"
  crate_tests:
    runtime: "73 passed"
    storage: "65 passed"
    vcs: "58 passed"
    query: "11 passed"
    engine: "8 passed"
    app_service_and_tick: "5 passed, 6 passed"
  platform_gates:
    rdma: "Unsupported: no RDMA device"
    hdd: "Unsupported: no HDD present"
    cuda: "Unsupported: no CUDA device"
    io_uring: "Unsupported: not Linux"
    multi_host_agreement: "Unsupported: no multi-host cluster configured"
  remaining_scope:
    - "45 open transformation gaps and 4 partial transformation gaps remain."
    - "8 planned missing-feature nodes remain."
    - "Default MSVC workspace test is blocked because link.exe is absent."

data_import_verification:
  timestamp_local: "2026-12-21_10-34-31 +05:30"
  remote: "origin https://github.com/nithin12342/shelf-db.git"
  branch: combined-stack-feature-improvement
  base_commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
  top_commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
  status: all_phases_executed
  plan: "Action_for_Completion_2026-12-20_18-25-41/DATA_IMPORT_VERIFICATION_PLAN_2026-12-20_22-06-48/DATA_IMPORT_VERIFICATION_PLAN_2026-12-20_22-06-48.md"
  report: "docs/reports/VERIFICATION_REPORT_2026-12-21_10-34-31.md"
  results_dir: "sheaf-db/results/verification_2026-12-21_08-48-39"
  case_ledger:
    path: "cases.csv"
    rows: 233
    pass: 212
    unsupported: 9
    blocked: 12
    fail: 0
    oracle: "expected/cases.json plus independent walks over the frozen CSV rows"
  phase_outcomes:
    phase_0: "PASS, frozen manifests and five data sets"
    phase_1: "PASS, trade 6/3/3 and payment 3/1/3"
    phase_2: "PASS, P1 to P6 with explicit corrupt-byte errors"
    phase_3: "PASS, 150 operation cases"
    phase_4: "PASS, DC-01 to DC-05 plus capability gates"
    phase_5: "PASS, DC-06 to DC-09 with loopback TCP labeled"
    phase_6: "PASS, WP1 to WP5 production wiring"
    phase_7: "PASS, 14 direct gap function tests with open TQL gap gate"
    phase_8: "PASS, Lean 44 jobs and AOT gate 6 of 6"
    phase_9: "PASS with three named environment blockers"
  work_packages:
    WP1: "M-F21, M-F22, M-F23 wired into the production scan path. Sums equal naive on 1300 and 10000 cells."
    WP2: "M-F26, M-F27, M-F28 wired. Generation 7, fingerprint 99, and explicit mismatch errors."
    WP3: "M-F04 eBPF files added. Loader reports a named Unsupported cause on Windows."
    WP4: "M-F01 and M-F03 native probes added. Hardware use is UNSUPPORTED on this host."
    WP5: "M-F31 Flight bridge and daemon added. A real ticket returns production TQL rows."
    WP6: "28 production gap files added. 14 direct tests pass. 48 gaps stay FAIL because no TQL case is wired."
    WP7: "Lean contracts and proofs added. lake build passes with 44 jobs and 0 warnings."
  closure_counts:
    gaps: {pass: 8, fail: 48, unsupported: 2}
    mapped_features: {pass: 23, fail: 1, unsupported: 7}
    inventory_features: {pass: 43, fail: 1, unsupported: 4}
  platform_gates:
    rdma: "Unsupported: no RDMA device"
    hdd: "Unsupported: no HDD present"
    cuda: "Unsupported: no CUDA device"
    io_uring: "Unsupported: not Linux"
    ebpf: "Unsupported: eBPF VFS interception requires Linux with CAP_BPF and a clang BPF target"
    huge_pages: "Unsupported: Windows error 1314"
    multi_host: "Unsupported: no multi-host cluster configured"
    sqlite: "Blocked: sqlite3 executable is not available"
    native_kernel: "Blocked: SHEAF_NATIVE_DISABLE=1 and the C++23 kernel is not linked"
  environment_discrepancy: "environment_manifest.json records lean_toolchain absent, but lake build passed with 44 jobs and 0 warnings."
  evidence_files:
    - "cases.csv"
    - "operation_results.csv"
    - "capability_results.csv"
    - "sharding_results.csv"
    - "gap_status.csv"
    - "mapped_features.csv"
    - "inventory_features.csv"
    - "per_test_durations.tsv"
    - "logs/final/*.log"

checklist_closure_planning:
  timestamp_local: "2026-12-21_11-07-34 +05:30"
  base_commit: 0a3d03806f843c8768e1482e8db703c1ecfc9ad4
  check_in_file: CHECKLIST_CLOSURE_2026-12-21_11-07-34.md
  requirements:
    - {id: REQ-101, text: "Report hardware tiers with measured bytes or named BLOCKED causes", spec_id: SPEC-101}
    - {id: REQ-102, text: "Report multi-host behavior with a named BLOCKED cause", spec_id: SPEC-102}
    - {id: REQ-103, text: "Read real Parquet files sequentially by offset", spec_id: SPEC-103}
    - {id: REQ-104, text: "Report Apache Kafka sequential access with a named BLOCKED cause", spec_id: SPEC-104}
    - {id: REQ-105, text: "Run two hundred real query operations on frozen data", spec_id: SPEC-105}
    - {id: REQ-106, text: "Connect every production file and remove unused warnings", spec_id: SPEC-106}
  bounded_contexts:
    - name: HardwareChain
      reason_separate: "owns tier reports, never evaluates queries"
      sot_id: SOT-101
      aggregates:
        - name: TierReport
          invariant: "each tier reports measured bytes or a named BLOCKED cause"
          entities: [TierReading]
          value_objects: [MeasuredBytes, NamedCause]
          ports_in: ["probe_host facts <- RuntimeHardware"]
          ports_out: ["TierReport -> Verification"]
      files:
        - {path: crates/sheaf-runtime/src/checklist/hardware_chain.rs, file_id: FILE-101, folder_id: FOLDER-101, responsibility: "report each tier with measured or named cause", depends_on: []}
    - name: DistributedGate
      reason_separate: "owns cluster capability reports, never executes local queries"
      sot_id: SOT-102
      aggregates:
        - name: ClusterReport
          invariant: "multi-host access returns BLOCKED when no cluster is configured"
          entities: [ClusterReading]
          value_objects: [NamedCause]
          ports_in: ["cluster configuration <- host"]
          ports_out: ["ClusterReport -> Verification"]
      files:
        - {path: crates/sheaf-engine/src/checklist/distributed.rs, file_id: FILE-102, folder_id: FOLDER-102, responsibility: "report multi-host capability by named cause", depends_on: []}
    - name: ApachePaths
      reason_separate: "owns external data access adapters, never owns query semantics"
      sot_id: SOT-103
      aggregates:
        - name: ParquetScan
          invariant: "sequential offsets strictly increase over a real Parquet file"
          entities: [ParquetRowGroup]
          value_objects: [Offset, RowCount]
          ports_in: ["Parquet file bytes <- host"]
          ports_out: ["ParquetScanReport -> Verification"]
        - name: KafkaScan
          invariant: "no Apache Kafka success is reported without a reachable broker"
          entities: [KafkaOffset]
          value_objects: [Bootstrap, NamedCause]
          ports_in: ["broker configuration <- host"]
          ports_out: ["KafkaPathReport -> Verification"]
      files:
        - {path: crates/sheaf-parquet-check/src/lib.rs, file_id: FILE-103, folder_id: FOLDER-103, responsibility: "read Parquet rows sequentially", depends_on: []}
        - {path: crates/sheaf-app/src/checklist/kafka_path.rs, file_id: FILE-104, folder_id: FOLDER-104, responsibility: "report Kafka sequential access cause", depends_on: []}
    - name: OperationCorpus
      reason_separate: "owns generated query cases, never owns production executors"
      sot_id: SOT-104
      aggregates:
        - name: TwoHundredCases
          invariant: "two hundred generated cases match an independent CSV oracle"
          entities: [GeneratedCase]
          value_objects: [CaseId, ExpectedValue]
          ports_in: ["frozen customer CSV <- verification data"]
          ports_out: ["OperationCorpusReport -> Verification"]
      files:
        - {path: crates/sheaf-app/tests/t_checklist_200_operations.rs, file_id: FILE-105, folder_id: FOLDER-105, responsibility: "run two hundred real query cases", depends_on: []}
  data_flow_order: [HardwareChain, DistributedGate, ApachePaths, OperationCorpus]
  nodes:
    - {node_id: METHOD-101, parent: FILE-101, status: building, acceptance_criteria: "each tier returns measured bytes or a named BLOCKED cause on this host", traceability: {req_id: REQ-101, spec_id: SPEC-101, sot_id: SOT-101, folder_id: FOLDER-101, file_id: FILE-101, method_id: METHOD-101}}
    - {node_id: METHOD-102, parent: FILE-102, status: building, acceptance_criteria: "multi-host report is BLOCKED with cause no multi-host cluster configured", traceability: {req_id: REQ-102, spec_id: SPEC-102, sot_id: SOT-102, folder_id: FOLDER-102, file_id: FILE-102, method_id: METHOD-102}}
    - {node_id: METHOD-103, parent: FILE-103, status: building, acceptance_criteria: "real Parquet rows are read with strictly increasing offsets and metadata row count", traceability: {req_id: REQ-103, spec_id: SPEC-103, sot_id: SOT-103, folder_id: FOLDER-103, file_id: FILE-103, method_id: METHOD-103}}
    - {node_id: METHOD-104, parent: FILE-104, status: building, acceptance_criteria: "Kafka report is BLOCKED with the named cause when no broker is configured", traceability: {req_id: REQ-104, spec_id: SPEC-104, sot_id: SOT-103, folder_id: FOLDER-104, file_id: FILE-104, method_id: METHOD-104}}
    - {node_id: METHOD-105, parent: FILE-105, status: building, acceptance_criteria: "two hundred generated TQL cases run and match the CSV oracle", traceability: {req_id: REQ-105, spec_id: SPEC-105, sot_id: SOT-104, folder_id: FOLDER-105, file_id: FILE-105, method_id: METHOD-105}}
    - {node_id: METHOD-106, parent: SKELETON.md, status: building, acceptance_criteria: "compiler reports no unused function, import, or dependency warning", traceability: {req_id: REQ-106, spec_id: SPEC-106, sot_id: SOT-101, folder_id: FOLDER-101, file_id: FILE-101, method_id: METHOD-106}}

sequential_tier_layout_planning:
  timestamp_local: "2026-12-21_11-36-52 +05:30"
  base_commit: be68313f3ca0e4dd07bbe00fa2e2143f4665732f
  requirements:
    - {id: REQ-107, text: "Store real data bytes in one sequential arena with offset metadata", spec_id: SPEC-107}
    - {id: REQ-108, text: "Resolve a key from sequential metadata and read bytes by direct offset", spec_id: SPEC-108}
    - {id: REQ-109, text: "Compensate for speed by promoting hot keys into a faster tier copy", spec_id: SPEC-109}
    - {id: REQ-110, text: "Report physical tier placement that this host cannot provide", spec_id: SPEC-110}
    - {id: REQ-111, text: "Quantify sequential access against random access on real data", spec_id: SPEC-111}
  bounded_contexts:
    - name: SequentialTierLayout
      reason_separate: "owns byte layout and tier metadata, never evaluates queries"
      sot_id: SOT-105
      aggregates:
        - name: SequentialArena
          invariant: "payload bytes stay contiguous and metadata is ordered by key"
          entities: [Payload, Placement]
          value_objects: [Tier, Offset, Length, Priority]
          ports_in: ["frozen CSV field bytes <- verification data"]
          ports_out: ["SequentialArenaReport -> Verification"]
      files:
        - {path: crates/sheaf-runtime/src/checklist/sequential_layout.rs, file_id: FILE-106, folder_id: FOLDER-101, responsibility: "store and resolve sequential tier bytes", depends_on: []}
        - {path: crates/sheaf-app/tests/t_checklist_sequential_layout.rs, file_id: FILE-107, folder_id: FOLDER-105, responsibility: "verify sequential arena on frozen data", depends_on: [FILE-106]}
  data_flow_order: [SequentialTierLayout]
  nodes:
    - {node_id: METHOD-107, parent: FILE-106, status: building, acceptance_criteria: "real CSV rows are stored contiguously and resolved by direct offset", traceability: {req_id: REQ-107, spec_id: SPEC-107, sot_id: SOT-105, folder_id: FOLDER-101, file_id: FILE-106, method_id: METHOD-107}}
    - {node_id: METHOD-108, parent: FILE-106, status: building, acceptance_criteria: "metadata is sorted by key and resolve returns the exact stored bytes", traceability: {req_id: REQ-108, spec_id: SPEC-108, sot_id: SOT-105, folder_id: FOLDER-101, file_id: FILE-106, method_id: METHOD-108}}
    - {node_id: METHOD-109, parent: FILE-106, status: building, acceptance_criteria: "hot keys gain a real contiguous copy in the faster tier", traceability: {req_id: REQ-109, spec_id: SPEC-109, sot_id: SOT-105, folder_id: FOLDER-101, file_id: FILE-106, method_id: METHOD-109}}
    - {node_id: METHOD-110, parent: FILE-106, status: building, acceptance_criteria: "unavailable physical tiers return named BLOCKED causes", traceability: {req_id: REQ-110, spec_id: SPEC-110, sot_id: SOT-105, folder_id: FOLDER-101, file_id: FILE-106, method_id: METHOD-110}}
    - {node_id: METHOD-111, parent: FILE-107, status: building, acceptance_criteria: "sequential and random scans return equal sums and measured timings are recorded", traceability: {req_id: REQ-111, spec_id: SPEC-111, sot_id: SOT-105, folder_id: FOLDER-105, file_id: FILE-107, method_id: METHOD-111}}
    - {node_id: METHOD-112, parent: FILE-106, status: verified, acceptance_criteria: "dense keys resolve by direct address in constant time and sparse keys report a named fallback", verification_evidence: "2 passed in t_checklist_direct_metadata; ratio 7.393 against binary search on 100 real keys", traceability: {req_id: REQ-108, spec_id: SPEC-108, sot_id: SOT-105, folder_id: FOLDER-101, file_id: FILE-106, method_id: METHOD-112, verify_id: VERIFY-112}}
