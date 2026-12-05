# KDDL and TQL Definition of Record

Timestamp: 2026-12-01 22:09:00 +05:30
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit at writing: eee8d1c87ed08dde8226ebf0ed33e0b42fb65e59

This document defines the data set and the six queries that every engine ran. It is the definition of record for the trilateral benchmark of 2026-12-01.

Scope note written 2026-12-05: the repository removed the Structured Query Language (SQL) compatibility layer after this measurement. Term 4 below describes the record of the measured run. The current engine is the Topological Query Language (TQL) hypercell path only.

## 1. Terms

1. KDDL means the kdb+ table definition. It is the q expression that creates the `quotes` table.
2. TQL means the Topological Query Language. A TQL query is a declarative query over a cellular complex.
3. A hypercell is one cell of the Tick complex. One hypercell holds one quote row.
4. A row query is the TQL form that reads the stored `quotes` table. The compatibility layer renders this form.

## 2. The data set

The data set is one table with 100,000 rows. The file `data/quotes.csv` holds the rows and has no header line. Every engine loaded this same file or the same set of values.

Table 1 answers this question: what does each column hold? Each row is one column. The last two columns give the value at two row numbers.

| Column | Type | Value rule | At i = 0 | At i = 2535 |
|---|---|---|---|---|
| i | 64-bit integer | The row number, 0 to 99999, step 1 | 0 | 2535 |
| price | 64-bit float | 150.0 for every row | 150.0 | 150.0 |
| size | 64-bit integer | 100 + (i mod 50) | 100 | 135 |
| time | 64-bit integer | The seconds after 09:00:00 on 2026-10-27, equal to i | 0 | 2535 |
| bucket | 64-bit integer | i / 60 with integer division | 0 | 42 |

Table 2 answers this question: does every engine hold the same rows? Each row is one identity value that the engines reported after the load.

| Identity | Value |
|---|---|
| Row count | 100,000 |
| Sum of price | 15,000,000.0 |
| Sum of size | 12,450,000 |
| CSV bytes | 1,388,890 |
| CSV SHA-256 | 163d136ae8468988dd060bca9bea02122a47176a662562dff3183e75bed68959 |

### 2.1 The KDDL table

The kdb+ path creates the table with one q expression. The expression lists every value as a literal. The integer columns use long literals and the price column uses float literals.

```q
quotes:([]i:0 1 2 ... 99999;price:150.0 150.0 ... 150.0;size:100 101 ... 149)
```

The `i` column is a long vector. The `price` column is a float vector. The `size` column is a long vector. The `...` marks the elided middle of the literal lists and is not part of the expression.

The same expression shape holds for the other engines. TimescaleDB and QuestDB take a typed table with `i` as a 64-bit integer, `price` as a double, and `size` as a 64-bit integer. MongoDB takes one document per row with the fields `i`, `price`, and `size`.

## 3. The six queries

Each query below gives the hypercell TQL text, the SQL text, and the kdb+ text. The expected row count is stated so a wrong shape stops the run.

The compatibility path takes the SQL text. It does not take a row TQL program. The Rust ShelfDB path takes the hypercell TQL program. The two paths read the same stored table.

### 3.1 window

Groups the rows into 60-second buckets and returns the mean price and the size total per bucket. Expected rows: 1667.

```text
MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, AVG(t.price), SUM(t.size) };
```

```sql
SELECT i / 60 AS bucket, AVG(price), SUM(size) FROM quotes GROUP BY i / 60
```

```q
0! select price:avg price, size:sum size by bucket:i div 60 from quotes
```

### 3.2 slice

Reads the range from i = 900 to i = 4499 and returns one mean price and one size total. Expected rows: 1.

```text
MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time >= 900 AND t.time < 4500 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { AVG(t.price), SUM(t.size) };
```

```sql
SELECT AVG(price), SUM(size) FROM quotes WHERE i >= 900 AND i < 4500
```

```q
select price:avg price, size:sum size from quotes where i>=900, i<4500
```

### 3.3 point

Reads one row at i = 2535 and returns its price and size. Expected rows: 1.

```text
MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time == 2535 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.price, t.size };
```

```sql
SELECT price, size FROM quotes WHERE i = 2535
```

```q
select price, size from quotes where i=2535
```

### 3.4 scan

Reads every row and returns one mean price. Expected rows: 1.

```text
MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { AVG(t.price) };
```

```sql
SELECT AVG(price) FROM quotes
```

```q
select price:avg price from quotes
```

### 3.5 single-groupby-1-1-1

Groups the first 3,600 rows into 60-second buckets and returns the mean price per bucket. Expected rows: 60.

```text
MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time >= 0 AND t.time < 3600 GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, AVG(t.price) };
```

```sql
SELECT i / 60 AS bucket, AVG(price) FROM quotes WHERE i >= 0 AND i < 3600 GROUP BY i / 60
```

```q
0! select price:avg price by bucket:i div 60 from quotes where i>=0, i<3600
```

### 3.6 lastpoint

Returns the final tick in scan order. The table is ordered by i, so the final tick is the row with the largest i. Expected rows: 1.

The hypercell form uses LAST because the hypercell scan order is the i order. The SQL and q forms sort by i and take one row. Both forms return the same row.

```text
MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { LAST(t.time), LAST(t.price), LAST(t.size) };
```

```sql
SELECT i, price, size FROM quotes ORDER BY i DESC LIMIT 1
```

```q
select from quotes where i=max i
```

## 4. The result checksum

A checksum makes the row values comparable across engines. The rule is:

1. For each row, write each value as text.
2. Add the byte 0x1F after each value.
3. Add a line feed after each row.
4. Compute the FNV-1a 64-bit hash over the bytes.
5. Write the hash as 16 lowercase hex digits.

Table 3 answers this question: what result does each query produce? Each row is one query.

| Query | Output rows | Checksum |
|---|---|---|
| window | 1667 | 5b1d7a4c53dd7bd6 |
| slice | 1 | 34e2f552eed47cc9 |
| point | 1 | 94f67c9532309138 |
| scan | 1 | ce58885e9204b290 |
| single-groupby-1-1-1 | 60 | 8de080c543b49519 |
| lastpoint | 1 | 9365b7cadac1e14f |

## 5. The definition of the aggregate path

The hypercell path accepts an aggregate projection under these rules:

1. `GROUP BY` names one or more discrete columns.
2. The emit list holds `AVG`, `SUM`, `MIN`, `MAX`, `COUNT`, or `LAST` over one column.
3. A query with a group key can emit the group key and a mix of aggregates.
4. A query without a group key returns one row.
5. `SUM` keeps an integer result while every input is an integer.
6. `LAST` returns the final value in scan order.

The harmonic solve stays in the program text. The executor does not run the solve when the projection holds no solved coordinate. The plan line states this omission.

## 6. The verification command

`sheaf-verify` recomputes the six results from `data/quotes.csv` and checks every engine. It does not hold a constant result.

```text
sheaf-verify --csv data\quotes.csv ^
  --shelfdb rust_multistack=rust\rust_multistack.json ^
  --shelfdb rust_pure=rust\rust_pure.json ^
  --shelfdb compat_multistack=compat\compat_multistack.json ^
  --shelfdb compat_pure=compat\compat_pure.json ^
  --engine kdb+=external\KDB ^
  --engine timescaledb=external\TIMESCALEDB ^
  --engine questdb=external\QUESTDB ^
  --engine mongodb=external\MONGODB ^
  --out verification.json
```

The run of 2026-12-01 22:05 +05:30 gave 48 checks and 0 failures. The record is `verification.json`.
