# Kdb+ and TSBS TQL Schema Definition (KDDL)

Timestamp: 2026-12-01_19-55-56, local time 19:55:56 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `4fc4330afbce3b5865c762725c14c2737d126587`.

## 1. Data Definition Language (DDL)

```tql
DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[4]);
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, price: f64, size: u64 }, continuous: Float32[4]);
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> time } AND MATRIX [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
```

## 2. Data Manipulation Language (DML) Sample

`validator.rs` builds `seen_types` locally inside `validate_program`, so each `MATCH HYPERCELL` program carries the full DDL prefix. `topological::execute` loads cells in memory with `MAX_CELLS = 512`, `stmts <= 2048`, and `65536` bytes maximum source size. Persistent 100,000-row storage resides in `sheaf-db/data/shelf_kdb_tick` (`quotes` table).

```tql
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0, 0.0, 0.0];
INSERT HYPERCELL Tick(100) OVER BOUNDARY [Symbol(1)] DISCRETE { time: 20261027090000, price: 150.0, size: 100 } CONTINUOUS [1.0, 0.0, 0.0, 0.0];
```
