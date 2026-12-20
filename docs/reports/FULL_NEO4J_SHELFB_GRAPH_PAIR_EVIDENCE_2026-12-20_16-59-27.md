# Full Neo4j versus ShelfDB graph pair evidence

Timestamp: 2026-12-20_16-59-27, local time 16:59:27 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `ebd7b91e7194cc283b5e5612fdab1ac0283a9664`.
Observed start: 2026-12-20T16:57:57+05:30.
Observed end: 2026-12-20T16:59:27+05:30.

## 1. Result

Both engines returned 18,629,698 two-hop walks on the full SNAP Facebook graph.
Neo4j took 3,613.93 milliseconds at the median. ShelfDB took 387.35
milliseconds. ShelfDB was 9.33 times faster. The truth gate passed. Both paths
were native. No fallback occurred and no synthetic data was used.

## 2. Data set

The full SNAP Facebook edge list supplied 4,039 nodes and 88,234 relationships.
The graph loaded into `neo4j:5-community` as CSV. ShelfDB used the same edges
as a boundary-incidence complex.

## 3. Resources

The host is an AMD Ryzen 3 7320U with 8 logical cores and 5.7 GB of memory. One
container ran at a time. The container held 2 CPUs and 4 GB. The runtime was
youki through Podman inside a systemd scope.

## 4. Measured times

Table 1 answers this question: what each engine measured over three passes.
Rows are engines. Columns are the engine, the three pass times in milliseconds,
the median in milliseconds, the walk count, and the status.

| Engine | Pass 1 (ms) | Pass 2 (ms) | Pass 3 (ms) | Median (ms) | Walks (count) | Status |
|---|---:|---:|---:|---:|---:|---|
| Neo4j 5 community | 5,580.47 | 3,613.93 | 3,303.95 | 3,613.93 | 18,629,698 | Measured |
| ShelfDB incidence CSR, reference | 394.44 | 379.99 | 387.35 | 387.35 | 18,629,698 | Measured |

## 5. Transport and timing notes

1. youki refused to exec `cypher-shell` because the file mode was 700. The
   driver used the Neo4j HTTP query API from Windows Subsystem for Linux. This
   is a transport change only.
2. Cypher `datetime()` returned the transaction start time and reported zero
   milliseconds. The driver reports HTTP wall time minus HTTP baseline.
3. Earlier attempts recorded `unsupported` for the exec fault and the response
   parser. Those files were superseded and removed.

## 6. Evidence file

`results/FULL_FACEBOOK_NEO4J_PAIR_2026-12-20_16-59-27.json`. It records the
remote, branch, commit, start and end times, hardware, resource limits, native
source, TQL text, lowercase `string` schema, and the OPT-004 bridge note.

## 7. Warnings and cautions

- **CAUTION:** The 9.33 times ratio compares a Cypher count with a ShelfDB
  boundary-incidence traversal. Do not extend it to other query shapes.
- **NOTE:** The `SECTION_ENERGY` certificate has no Cypher equivalent. This
  pair compares walk count and time only.
