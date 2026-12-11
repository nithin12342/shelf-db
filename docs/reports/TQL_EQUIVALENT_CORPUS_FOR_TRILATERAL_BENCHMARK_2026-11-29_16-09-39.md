# TQL equivalent corpus for the trilateral benchmark

Timestamp: 2026-11-29_16-09-39, local time 16:09:39 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `c24b9595c01d845b4c77b8646f714b18b5fd76b5`.

## 1. Purpose

This document holds the topological query language equivalents of the benchmark queries from both eras. The runner uses them for the original Rust ShelfDB and the multi-stack ShelfDB. The runner uses them with the native DQL path and with the SQL compatibility layer.

This document is a corpus. It does not run a benchmark. It does not change code.

## 2. Two execution modes

Mode 1, native DQL. Run the TQL text below with `sheaf-app tql`. This measures the topological engine. The output includes `SECTION_ENERGY`. This is the primary path.

Mode 2, SQL compatibility layer. Run the source SQL text with `sheaf-app sql`. Capture the `tql` field from the result. Parse that text with `sheaf-app tql`. Compare the row checksum with Mode 1. This measures the translation layer plus the engine.

Record both modes in separate result rows. Do not merge them.

## 3. Topological equivalence rule

BCSF stores a cellular complex. A 0-cell holds an entity stalk. A 1-cell holds an incidence between two entities. A hypercell query selects a k-cell and its boundary cells.

1. A SQL `JOIN` becomes the `OVER` boundary incidence.
2. A row filter becomes a discrete predicate before the solve.
3. A `GROUP BY` becomes a section grouping before the solve.
4. `SOLVE HARMONIC` minimizes Dirichlet energy over the incidence.
5. `SECTION_ENERGY` is the certificate. It has no SQL equivalent.

Every query below uses `(REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)`.

## 4. Set A. TPC-H-like queries

Source corpus. `docs/reports/SQL_TQL_CORPUS_2026-11-22_11-53-08.md`.
Databases. SQLite, DuckDB, PostgreSQL, MariaDB.

### A-Q01

Source. `SELECT c_name FROM customer WHERE c_id = 42`

```
MATCH HYPERCELL c: Customer OVER (g: CustomerSegment)
WHERE c.c_id == 42
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { c.c_name, SECTION_ENERGY };
```

### A-Q02

Source. `SELECT o_id FROM orders WHERE o_total > 300000`

```
MATCH HYPERCELL o: Order OVER (c: Customer)
WHERE o.o_total > 300000
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { o.o_id, SECTION_ENERGY };
```

### A-Q03

Source. `SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5`

```
MATCH HYPERCELL l: LineItem OVER (o: Order)
WHERE l.l_quantity < 5
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { COUNT(*), SECTION_ENERGY };
```

### A-Q04

Source. `SELECT SUM(l_price) FROM lineitem`

```
MATCH HYPERCELL l: LineItem OVER (o: Order)
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { SUM(l.l_price), SECTION_ENERGY };
```

### A-Q05

Source. `SELECT MIN(o_total), MAX(o_total) FROM orders`

```
MATCH HYPERCELL o: Order OVER (c: Customer)
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { MIN(o.o_total), MAX(o.o_total), SECTION_ENERGY };
```

### A-Q06

Source. `SELECT l_return, SUM(l_price) FROM lineitem GROUP BY l_return`

```
MATCH HYPERCELL l: LineItem OVER (o: Order)
GROUP BY l.l_return
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { l.l_return, SUM(l.l_price), SECTION_ENERGY };
```

### A-Q07

Source. `SELECT c_segment, COUNT(*) FROM customer GROUP BY c_segment ORDER BY c_segment`

```
MATCH HYPERCELL c: Customer OVER (g: CustomerSegment)
GROUP BY c.c_segment
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { c.c_segment, COUNT(*), SECTION_ENERGY }
ORDER BY c.c_segment;
```

### A-Q08

Source. `SELECT DISTINCT l_return FROM lineitem`

```
MATCH HYPERCELL l: LineItem OVER (o: Order)
GROUP BY l.l_return
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { l.l_return, SECTION_ENERGY };
```

### A-Q09

Source. `SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20`

```
MATCH HYPERCELL o: Order OVER (c: Customer)
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { o.o_id, o.o_total, SECTION_ENERGY }
ORDER BY o.o_total DESC LIMIT 20;
```

### A-Q10

Source. `orders` joined to `customer` with `o_total > 250000`

```
MATCH HYPERCELL o: Order OVER (c: Customer)
WHERE o.o_total > 250000
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { o.o_id, c.c_name, SECTION_ENERGY };
```

### A-Q11

Source. `lineitem` joined to `orders` with `l_quantity > 40`

```
MATCH HYPERCELL l: LineItem OVER (o: Order)
WHERE l.l_quantity > 40
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { l.l_order, o.o_total, SECTION_ENERGY };
```

### A-Q12

Source. `customer` joined to `orders`, top ten by total

```
MATCH HYPERCELL o: Order OVER (c: Customer)
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { c.c_name, o.o_total, SECTION_ENERGY }
ORDER BY o.o_total DESC LIMIT 10;
```

## 5. Set B. Document and graph queries

Databases. MongoDB, Neo4j.
Mapping. Customer lookup uses A-Q01. Lineitem count uses A-Q03. Top orders uses A-Q09. Order to customer traversal uses A-Q10.

The two-hop `PRINCIPAL` shape uses the incidence chain directly.

```
MATCH HYPERCELL t: Title OVER (p: Person)
WHERE t.principal_count > 1
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { p.person_id, t.title_id, SECTION_ENERGY };
```

## 6. Set C. Key-value queries

Databases. Redis, Valkey.
Status. Out of structure for ShelfDB. Record a named cause. Do not record a win or a loss.

### C-GET

```
MATCH HYPERCELL k: KeyValue OVER (s: KeySpace)
WHERE k.key == "user:1"
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { k.value, SECTION_ENERGY };
```

### C-SET

```
INSERT HYPERCELL KeyValue OVER (s: KeySpace)
WITH k.key = "user:1", k.value = "payload";
```

## 7. Set D. Wide-column queries

Database. ScyllaDB.

### D-POINT

```
MATCH HYPERCELL r: WideRow OVER (p: PartitionKey)
WHERE r.partition == "user:1"
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { r.clustering, r.value, SECTION_ENERGY };
```

### D-RANGE

```
MATCH HYPERCELL r: WideRow OVER (p: PartitionKey)
WHERE r.partition == "user:1" AND r.clustering >= 100 AND r.clustering < 200
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { r.clustering, r.value, SECTION_ENERGY };
```

## 8. Set E. Kdb+ time-series queries

Source. `recursive test/TQL_AND_NATIVE_2026-11-22_15-04-04.txt` and `docs/reports/KDB_TIMESERIES_COMPARISON_2026-10-27.md`.

### E-SHAPE1, one-minute window aggregation

```
MATCH HYPERCELL t: Tick OVER (s: Symbol)
WHERE t.time >= 20261027090000 AND t.time < 20261027100000
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { t.price, t.size, SECTION_ENERGY };
```

### E-SHAPE2, one-hour slice

```
MATCH HYPERCELL t: Tick OVER (s: Symbol)
WHERE t.time >= 20261027091500 AND t.time <= 20261027101500
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { t.price, t.size, SECTION_ENERGY };
```

### E-SHAPE3, exact timestamp lookup

```
MATCH HYPERCELL t: Tick OVER (s: Symbol)
WHERE t.time == 20261027094215
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { t.price, t.size, SECTION_ENERGY };
```

### E-SCAN, full column average

```
MATCH HYPERCELL t: Tick OVER (s: Symbol)
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { AVG(t.price), SECTION_ENERGY };
```

### E-JOIN, four-table fraud join

The payment hypercell has three boundary cells. This is the topological form of the four-table join.

```
MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country)
WHERE p.amount > 2000 AND p.risk == 1
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { p.pay_id, a.name, m.category, c.region, p.amount, p.risk, SECTION_ENERGY };
```

## 9. Set F. TSBS queries

Databases. TimescaleDB, InfluxDB, QuestDB.

A `Tick` hypercell type is required. It is absent today. The earlier TSBS pairs reported `unknown hypercell type 'Tick'`. Define the type before this set runs.

### F-GROUPBY, single-groupby-1-1-1

```
MATCH HYPERCELL t: Tick OVER (s: Symbol)
WHERE t.host == "host_0" AND t.time >= 20160101000000 AND t.time < 20160101010000
GROUP BY t.time / 300
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { MAX(t.usage_user), SECTION_ENERGY };
```

### F-LASTPOINT, last reading per host

```
MATCH HYPERCELL t: Tick OVER (s: Symbol)
GROUP BY t.host
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { t.host, LAST(t.time), t.usage_user, SECTION_ENERGY };
```

### F-HIGHCPU, high-cpu-1

```
MATCH HYPERCELL t: Tick OVER (s: Symbol)
WHERE t.usage_user > 90
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { t.host, t.time, t.usage_user, SECTION_ENERGY };
```

## 10. Gate before use

1. Parse every program with `sheaf-app tql` before the run.
2. Aggregate reductions inside `EMIT SECTION` follow the `EMIT ROWS { COUNT(*) }` form that the SQL renderer already produces. If the section reducer rejects an aggregate, use the degenerate `MATCH ROWS` form for that query. Keep the hypercell form as the topological reference.
3. Compare the row checksum of Mode 1 and Mode 2. A mismatch closes that entry.
4. Record the backend source on every ShelfDB row. Accept `cpp23`, `zig`, `c11`, or `rust-fallback`.
5. Mark a declared fallback with its cause. Do not report a fallback as a win.
6. Keep the two eras in separate tracks. Do not write a cross-era ratio.
7. Mark Sets C and F as out of structure until their cell types exist. Write `unsupported` with the named cause.

## 11. Warnings and notes

- **NOTE:** SQL is a translation layer into DQL. DQL is the query layer of TQL. Mode 1 is the native path.
- **NOTE:** `SECTION_ENERGY` has no SQL equivalent. It is a topological certificate.
- **CAUTION:** Do not use the harmonic shape as a substitute for a TSBS query. Define the `Tick` type and use Set F.
- **NOTE:** This corpus is frozen at the top commit named in the header. Update the provenance when the corpus changes.
