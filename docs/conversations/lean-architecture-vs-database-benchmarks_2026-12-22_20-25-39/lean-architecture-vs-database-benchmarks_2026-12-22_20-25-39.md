# Lean architecture versus database benchmarks 2026-12-22_20-25-39

Timestamp: 2026-12-22 20:25:39 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit before work: 5cb492b7dc11f6d39a71183f0cdcfdbfc875753b.
Top commit after work: recorded in the commit of this file.
Agentic IDE: OpenCode.
No remote push occurred in this session.

## Objective

Answer whether the Lean proved architecture beats the listed databases in time
and space complexity.

## Evidence read

1. `docs/reports/COMPLETE_BENCHMARK_COMPARISON_2026-12-22_16-42-04.md`.
2. Theorem lists in `Lean Architecture Prover/Architecture*.lean`.

## Result

No. The Lean prover proves abstract lower bounds for 27 operation families.
It does not prove cross-database superiority. The committed benchmark table
shows ShelfDB faster than SQLite, DuckDB, PostgreSQL, Neo4j, and ScyllaDB on
the named cases. It shows ShelfDB slower than Redis on key set and get. It
has no opponent time for Kdb plus.

## Notes

1. The Lean space bounds cover only metadata slots, exact cardinality bits,
   read-only memory split, and word capacity. They do not measure the space of
   any opponent database.
2. The user Redis row mixes the set value 6894.0 with the get margin 145.162.
3. The user Kdb plus row labels window but uses the scan value 8.863678.
   The report lists the window value as 10.782302.
4. The report lists the Kdb plus time column as milliseconds while the row
   writes microseconds.
