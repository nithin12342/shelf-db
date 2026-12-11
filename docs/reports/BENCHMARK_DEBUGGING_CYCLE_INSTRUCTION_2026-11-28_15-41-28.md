# Benchmark debugging cycle instruction record

**Timestamp:** 2026-11-28_15-41-28, local time 15:41:28 +05:30.
**Remote:** `origin https://github.com/nithin12342/shelf-db.git`.
**Branch:** `combined-stack-feature-improvement`.
**Top commit at writing:** `ae098c85722e43401b8662edd5a54f3df158e76a`.

## 1. Result

I added the benchmark debugging cycle rule to the global instruction file and the project instruction file. The global file is outside the repository. The project file has section `3b-i`.

## 2. Rule summary

Table 1 answers this question: what the new rule requires. Rows are requirements. Columns are the requirement and the action.

| Requirement | Action |
|---|---|
| One pair at a time | Run one database pair. Do not run two containers. |
| Low resources | Use one central processing unit and 2 gigabytes of memory. |
| Observed window | Record start time and end time with the UTC offset. |
| Fallback source | Record native or fallback for every ShelfDB path. |
| Timing | Record opponent time and ShelfDB time. |
| Fallback mark | Write `fallback observed` with the named cause. |
| Fallback response | Stop the pair. Investigate. Fix. Re-run after the gate passes. |
| Honest tables | Do not call a fallback a performance win. |

## 3. Why this rule exists

1. A fallback can change the meaning of a timing table.
2. A hidden fallback can make ShelfDB look fast when native code did not run.
3. A low-power laptop can stall when two database containers run at once.
4. A named time window makes a benchmark reproducible.
5. A stop rule prevents a fallback from spreading into other pairs.

## 4. Evidence rule

Every benchmark evidence file must name:

1. The remote.
2. The branch.
3. The top commit.
4. The observed start time and end time.
5. The native or fallback source.
6. The measured time for each engine.
7. The named cause when a fallback occurs.

## Warnings

- **CAUTION:** Do not compare a fallback run with a native opponent run as if both used native code.
- **NOTE:** The rule is now active. It applies to the benchmark plans in `BENCHMARK_PLANS_2026-11-28_14-38-34/`.
