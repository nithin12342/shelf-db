# Conversation record: sequential memory layout measurement

Timestamp: 2026-12-21 11:42:07 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Commit before start: be68313f3ca0e4dd07bbe00fa2e2143f4665732f.
Commit after end: f216e00d7e934c29e8b5f6263d083e4b146c6f55.
Top commit: f216e00d7e934c29e8b5f6263d083e4b146c6f55.

## Objective

Replace the Apache Kafka path with a custom sequential memory program. Store real data in a contiguous layout. Resolve data through ordered metadata and read by direct offset. Promote hot keys into a faster logical tier. Scale the tier report across static cache, caches, random access memory, solid state drive, nonvolatile memory express, hard drive, and magnetic tape. Quantify random access consumption and append the figures to the root checklist file.

## Modified files

1. `CHECKLIST_CLOSURE_2026-12-21_11-07-34.md`. Objective: append the tier report and the measured consumption figures.
2. `SKELETON.md`. Objective: add the sequential tier layout planning nodes.
3. `docs/reports/CHECKLIST_CLOSURE_REPORT_2026-12-21_11-07-34.md`. Objective: add the sequential layout report and timings.
4. `sheaf-db/crates/sheaf-runtime/src/checklist/mod.rs`. Objective: wire the new production module.
5. `sheaf-db/crates/sheaf-runtime/src/checklist/sequential_layout.rs`. Objective: implement the sequential arena, metadata resolution, promotion, and tier reports.
6. `sheaf-db/crates/sheaf-app/tests/t_checklist_sequential_layout.rs`. Objective: verify the production path on frozen customer rows and measure access cost.
7. `sheaf-db/results/checklist_closure_2026-12-21_11-07-34/checklist_results.csv`. Objective: record five new result rows.

## Result

1. The sequential test passed. One hundred real rows were stored in 2360 contiguous payload bytes with 3200 metadata bytes.
2. Sequential scan time was 2021200 nanoseconds over 2000 loops. Random key scan time was 35836200 nanoseconds over the same loops.
3. The random to sequential ratio was 17.730. The extra random resolution cost was 33815000 nanoseconds over 2000 loops.
4. Ten hot keys gained real contiguous copies. Payload bytes rose from 2360 to 2578 by the asserted 218 bytes.
5. Physical placements in static cache, caches, separate solid state drive, hard drive, and tape returned named BLOCKED causes.
6. No Apache Kafka path was used in this task.
