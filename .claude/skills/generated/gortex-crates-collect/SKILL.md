---
name: gortex-crates-collect
description: "Work in the crates · collect area — 172 symbols across 25 files (54% cohesion)"
---

# crates · collect

172 symbols | 25 files | 54% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/execution_output.rs`
- `sheaf-db/crates/sheaf-app/tests/topological.rs`
- `sheaf-db/crates/sheaf-codec/src/select.rs`
- `sheaf-db/crates/sheaf-engine/src/api/result.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/adversarial.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/imdb_fiber_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/imdb_fiber_sections_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase4_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase5_adv.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/q1_kernel_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/bench_args.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_fiber.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_parse.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_q4.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/phys_workload.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/sheaf_db_app.rs`
- `sheaf-db/crates/sheaf-kernel-macros/src/lib.rs`
- `sheaf-db/crates/sheaf-native/src/storage/ffi.rs`
- `sheaf-db/crates/sheaf-native/src/storage/native.rs`
- `sheaf-db/crates/sheaf-native/tests/hypercell_parity.rs`
- `sheaf-db/crates/sheaf-native/tests/math_parity.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/ast.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/name_lookup.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs`
- `sheaf-db/crates/sheaf-vcs/src/sharding/objective.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/execution_output.rs` | evaluate, budget, collect |
| `sheaf-db/crates/sheaf-app/tests/topological.rs` | malformed_references_dimensions_fields_and_morphisms_return_errors, faces, dimension, bounded_input_and_complete_program_are_required, where_filter_and_restrict_do_not_change_the_solve, ... |
| `sheaf-db/crates/sheaf-codec/src/select.rs` | codecs_for, accepted_types_are_reported_per_codec, ty |
| `sheaf-db/crates/sheaf-engine/src/api/result.rs` | v, iterations_to_converge, status, CohomologyState, certify, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/adversarial.rs` | insert, faces, tx |
| `sheaf-db/crates/sheaf-engine/src/bin/imdb_fiber_bench.rs` | main, src_fp, section_sources, imdb_dir, threads, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/imdb_fiber_sections_bench.rs` | seed, main, section_bytes, dir |
| `sheaf-db/crates/sheaf-engine/src/bin/phase4_bench.rs` | main, MatchRow, query, full_program |
| `sheaf-db/crates/sheaf-engine/src/bin/phase5_adv.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/q1_kernel_bench.rs` | ratings, nb, ratings, nr, nb, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/bench_args.rs` | flag, T, default, args, opt |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_fiber.rs` | section_names, path, gen, SectionMeta, crc, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_parse.rs` | content, split_ranges, threads |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_q4.rs` | limit, min_votes, args, from_args, Q4Params, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/phys_workload.rs` | section_g, build_workload |
| `sheaf-db/crates/sheaf-engine/src/bin/sheaf_db_app.rs` | main |
| `sheaf-db/crates/sheaf-kernel-macros/src/lib.rs` | attr, rule_table, item |
| `sheaf-db/crates/sheaf-native/src/storage/ffi.rs` | cell_ids, flags_modes, sheaf_spine_pack, count, hashes, ... |
| `sheaf-db/crates/sheaf-native/src/storage/native.rs` | entries, spine_pack |
| `sheaf-db/crates/sheaf-native/tests/hypercell_parity.rs` | initial, m, lambda, arbitrary_rectangular_shapes_match_dense_oracle_and_fallback, oracle |
| `sheaf-db/crates/sheaf-native/tests/math_parity.rs` | line_complex, an_exact_cochain_has_zero_harmonic_class |
| `sheaf-db/crates/sheaf-query/src/syntax/ast.rs` | Query, 0, DefineCell, DefineMorphism, InsertCell, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/name_lookup.rs` | field, hi, field_cells, field, lo, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs` | n_shards, wal_path, path, base, new, ... |
| `sheaf-db/crates/sheaf-vcs/src/sharding/objective.rs` | path_fixture, count |

## Entry Points

- `sheaf-db/crates/sheaf-engine/src/bin/phase4_bench.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/imdb_fiber_bench.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/sheaf_db_app.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/phase5_adv.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/imdb_fiber_sections_bench.rs::main`

## Connected Communities

- **sheaf-codec/src +24 dirs** (23 cross-edges)
- **crates · push** (21 cross-edges)
- **crates · len · aggregate** (11 cross-edges)
- **src/bin +6 dirs** (7 cross-edges)
- **crates · insert** (6 cross-edges)
- **crates · Lit** (6 cross-edges)
- **crates · read** (6 cross-edges)
- **crates · main · hodge_bench** (5 cross-edges)
- **crates · run_sql** (4 cross-edges)
- **src/bin · section_c** (3 cross-edges)
- **sheaf-storage/src · len** (3 cross-edges)
- **bcsf/segment · open_segment_v2** (1 cross-edges)
- **src/storage · SheafSpineSoA** (1 cross-edges)
- **sheaf-kernel-macros/src · parse_rules** (1 cross-edges)
- **crates · main · adversarial** (1 cross-edges)
- **bin/shared · as_bytes** (1 cross-edges)
- **crates · main · ring_wal_bench** (1 cross-edges)
- **bin/shared · answer_generation** (1 cross-edges)
- **src/bin · main · bench_args** (1 cross-edges)
- **bin/shared · build_answers** (1 cross-edges)
- **src/bin · BundleWriter** (1 cross-edges)
- **crates · Value** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-48")
explore(operation:"context", task:"understand crates · collect", format:"gcx")
relations(operation:"usages", target:{symbol:"sheaf-db/crates/sheaf-engine/src/bin/phase4_bench.rs::main"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
