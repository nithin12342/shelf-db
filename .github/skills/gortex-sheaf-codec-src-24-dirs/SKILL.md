---
name: gortex-sheaf-codec-src-24-dirs
description: "Work in the sheaf-codec/src +24 dirs area — 282 symbols across 47 files (76% cohesion)"
---

# sheaf-codec/src +24 dirs

282 symbols | 47 files | 76% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/bin/gen_synthetic.rs`
- `sheaf-db/crates/sheaf-app/src/page_decode.rs`
- `sheaf-db/crates/sheaf-app/src/page_encode.rs`
- `sheaf-db/crates/sheaf-app/src/tql.rs`
- `sheaf-db/crates/sheaf-app/tests/flight.rs`
- `sheaf-db/crates/sheaf-app/tests/morphism_ddl.rs`
- `sheaf-db/crates/sheaf-app/tests/page.rs`
- `sheaf-db/crates/sheaf-codec/src/alp.rs`
- `sheaf-db/crates/sheaf-codec/src/bitpack.rs`
- `sheaf-db/crates/sheaf-codec/src/for_.rs`
- `sheaf-db/crates/sheaf-codec/src/fsst.rs`
- `sheaf-db/crates/sheaf-codec/src/raw.rs`
- `sheaf-db/crates/sheaf-codec/src/rle.rs`
- `sheaf-db/crates/sheaf-codec/src/select.rs`
- `sheaf-db/crates/sheaf-codec/src/traits.rs`
- `sheaf-db/crates/sheaf-codec/tests/roundtrip.rs`
- `sheaf-db/crates/sheaf-core/src/stalk/aligned_buf.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/bundle_diff.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/bundle_load_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/phys_mem.rs`
- `sheaf-db/crates/sheaf-ingress/tests/ingress_parity.rs`
- `sheaf-db/crates/sheaf-kernel/src/solvers/bounds.rs`
- `sheaf-db/crates/sheaf-kernel/tests/chebyshev_bounds.rs`
- `sheaf-db/crates/sheaf-native/tests/math_parity.rs`
- `sheaf-db/crates/sheaf-native/tests/registered_buffers.rs`
- `sheaf-db/crates/sheaf-native/tests/rle_parity.rs`
- `sheaf-db/crates/sheaf-native/tests/uring_linux.rs`
- `sheaf-db/crates/sheaf-proofs/tests/lean_drift.rs`
- `sheaf-db/crates/sheaf-query/tests/tick_schema_validation.rs`
- `sheaf-db/crates/sheaf-runtime/src/nerve_lockfree.rs`
- `sheaf-db/crates/sheaf-runtime/src/replication/mod.rs`
- `sheaf-db/crates/sheaf-runtime/tests/grpc_parity.rs`
- `sheaf-db/crates/sheaf-runtime/tests/replication.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/arrow_layout.rs`
- `sheaf-db/crates/sheaf-storage/src/dict/arena.rs`
- `sheaf-db/crates/sheaf-storage/src/dict/column.rs`
- `sheaf-db/crates/sheaf-storage/src/dict/interner.rs`
- `sheaf-db/crates/sheaf-storage/src/topology/mod.rs`
- `sheaf-db/crates/sheaf-storage/src/topology/sysfs_parse.rs`
- `sheaf-db/crates/sheaf-storage/tests/dictionary.rs`
- `sheaf-db/crates/sheaf-vcs/src/chart.rs`
- `sheaf-db/crates/sheaf-vcs/src/h1.rs`
- `sheaf-db/crates/sheaf-vcs/src/least_squares.rs`
- `sheaf-db/crates/sheaf-vcs/src/sharding/objective.rs`
- `sheaf-db/crates/sheaf-vcs/tests/h1.rs`
- `sheaf-db/crates/sheaf-vcs/tests/sharding.rs`
- `sheaf-db/tests/e2e/von_neumann/tools/arch_gains.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/bin/gen_synthetic.rs` | below, bound, main |
| `sheaf-db/crates/sheaf-app/src/page_decode.rs` | a_row_fingerprint_mismatch_is_reported, a_flipped_payload_bit_returns_a_checksum_mismatch, columns, a_version_one_fixture_is_read_and_reported_as_migrated, an_unknown_version_is_rejected, ... |
| `sheaf-db/crates/sheaf-app/src/page_encode.rs` | a_row_of_the_wrong_width_is_rejected, a_null_in_a_non_nullable_column_is_rejected, a_wrong_value_type_is_rejected, columns |
| `sheaf-db/crates/sheaf-app/src/tql.rs` | expect, expected |
| `sheaf-db/crates/sheaf-app/tests/flight.rs` | client, batch, fetch, do_get_returns_the_sql_rows_and_do_put_round_trips, rows, ... |
| `sheaf-db/crates/sheaf-app/tests/morphism_ddl.rs` | directory, a_morphism_survives_journal_recovery |
| `sheaf-db/crates/sheaf-app/tests/page.rs` | an_unknown_version_byte_is_rejected, rows, a_sixteen_row_page_with_every_type_round_trips, a_version_one_fixture_reads_with_migrated_from_v1, a_flipped_payload_bit_returns_a_checksum_mismatch, ... |
| `sheaf-db/crates/sheaf-codec/src/alp.rs` | decimal_values_round_trip_exactly, a_bad_scale_is_rejected, values, an_empty_block_round_trips, a_money_column_packs_to_a_few_bits_per_value, ... |
| `sheaf-db/crates/sheaf-codec/src/bitpack.rs` | codec_round_trips_a_full_range_block |
| `sheaf-db/crates/sheaf-codec/src/for_.rs` | a_bad_tag_is_rejected, a_signed_block_round_trips_its_extremes, an_empty_block_round_trips, an_unsigned_block_round_trips_its_extremes, a_narrow_u64_block_packs_small |
| `sheaf-db/crates/sheaf-codec/src/fsst.rs` | distinct_short_values_round_trip_with_an_empty_table, a_repeated_corpus_encodes_smaller_than_raw, a_block_round_trips_exactly |
| `sheaf-db/crates/sheaf-codec/src/raw.rs` | a_truncated_string_is_rejected, estimate, numbers_round_trip_with_no_encoding, data, encode, ... |
| `sheaf-db/crates/sheaf-codec/src/rle.rs` | an_empty_block_round_trips, a_truncated_value_is_rejected, a_constant_u64_block_round_trips_and_shrinks, a_run_past_the_count_is_rejected, strings_round_trip, ... |
| `sheaf-db/crates/sheaf-codec/src/select.rs` | id, data, rejected, codec_name, a_decimal_block_goes_to_alp, ... |
| `sheaf-db/crates/sheaf-codec/src/traits.rs` | column_type, F32, 0, Bytes, 0, ... |
| `sheaf-db/crates/sheaf-codec/tests/roundtrip.rs` | a_constant_block_selects_the_run_length_codec, one_hundred_thousand_strings_round_trip, seed, new, one_hundred_thousand_u64_round_trip, ... |
| `sheaf-db/crates/sheaf-core/src/stalk/aligned_buf.rs` | zeros, len |
| `sheaf-db/crates/sheaf-engine/src/bin/bundle_diff.rs` | set_checksum, read_section, path, read_index, path, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/bundle_load_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/phys_mem.rs` | next, 0, Rng |
| `sheaf-db/crates/sheaf-ingress/tests/ingress_parity.rs` | the_grpc_client_is_reachable |
| `sheaf-db/crates/sheaf-kernel/src/solvers/bounds.rs` | residual_bound, chebyshev_t, degree, degree |
| `sheaf-db/crates/sheaf-kernel/tests/chebyshev_bounds.rs` | the_residual_bound_decreases_with_degree, the_chebyshev_values_are_positive_and_increasing |
| `sheaf-db/crates/sheaf-native/tests/math_parity.rs` | a_cycle_carries_a_nonzero_harmonic_class |
| `sheaf-db/crates/sheaf-native/tests/registered_buffers.rs` | a_four_kib_fixed_write_lands_on_disk_with_a_matching_crc |
| `sheaf-db/crates/sheaf-native/tests/rle_parity.rs` | values, one_thousand_values_match_the_reference_and_round_trip, reference |
| `sheaf-db/crates/sheaf-native/tests/uring_linux.rs` | a_fixed_write_returns_the_crc_of_the_written_bytes |
| `sheaf-db/crates/sheaf-proofs/tests/lean_drift.rs` | the_emitted_header_compiles_with_gcc, emitted, the_manifest_matches_the_header, the_emitted_header_matches_the_rust_mirror |
| `sheaf-db/crates/sheaf-query/tests/tick_schema_validation.rs` | validates_tick_ddl_and_match_hypercell_program |
| `sheaf-db/crates/sheaf-runtime/src/nerve_lockfree.rs` | queue_preserves_arrival_order, drain_takes_every_message_once |
| `sheaf-db/crates/sheaf-runtime/src/replication/mod.rs` | section_count |
| `sheaf-db/crates/sheaf-runtime/tests/grpc_parity.rs` | payloads, grpc_and_framed_tcp_return_identical_bytes |
| `sheaf-db/crates/sheaf-runtime/tests/replication.rs` | ten_thousand_deltas_over_loopback_reach_the_same_state |
| `sheaf-db/crates/sheaf-storage/src/bcsf/arrow_layout.rs` | new, drop, cap_elems |
| `sheaf-db/crates/sheaf-storage/src/dict/arena.rs` | an_empty_value_round_trips |
| `sheaf-db/crates/sheaf-storage/src/dict/column.rs` | other, dict, len, a_repeated_value_keeps_one_offset_per_row, push, ... |
| `sheaf-db/crates/sheaf-storage/src/dict/interner.rs` | a_second_intern_returns_the_same_offset, intern, a_corrupt_offset_is_reported, distinct_values_get_distinct_offsets, reused, ... |
| `sheaf-db/crates/sheaf-storage/src/topology/mod.rs` | domains_are_disjoint_and_cover_the_allowed_set |
| `sheaf-db/crates/sheaf-storage/src/topology/sysfs_parse.rs` | parse_cpu_list, split_suffix, cpu_list_parses_ranges_and_singles, text, text, ... |
| `sheaf-db/crates/sheaf-storage/tests/dictionary.rs` | a_corrupt_offset_returns_invalid_offset_and_never_a_truncated_value, an_empty_value_and_a_four_kib_value_round_trip, decode_returns_the_original_bytes_for_every_unique_value, one_million_inserts_over_ten_thousand_values_keep_ten_thousand_entries, two_columns_with_the_same_value_share_one_offset, ... |
| `sheaf-db/crates/sheaf-vcs/src/chart.rs` | is_empty |
| `sheaf-db/crates/sheaf-vcs/src/h1.rs` | complex, an_exact_cochain_has_no_obstruction, obstruction, solve_h1, b, ... |
| `sheaf-db/crates/sheaf-vcs/src/least_squares.rs` | b, new, x, BadEdge, x, ... |
| `sheaf-db/crates/sheaf-vcs/src/sharding/objective.rs` | build_adjacency, edges, vertices |
| `sheaf-db/crates/sheaf-vcs/tests/h1.rs` | a_line_represents_an_exact_cochain_with_zero_obstruction, two_glued_triangles_represent_an_exact_cochain, edges, bad_inputs_are_rejected, vertices, ... |
| `sheaf-db/crates/sheaf-vcs/tests/sharding.rs` | boundary_edges_have_ghost_copies, fixture, a_forced_glue_conflict_is_reported, placement_is_stable_across_builds |
| `sheaf-db/tests/e2e/von_neumann/tools/arch_gains.rs` | main |

## Entry Points

- `sheaf-db/crates/sheaf-engine/src/bin/bundle_load_bench.rs::main`

## Connected Communities

- **crates · collect** (30 cross-edges)
- **crates/sheaf-native · RegBufError** (19 cross-edges)
- **crates · run_sql** (13 cross-edges)
- **crates · len · aggregate** (11 cross-edges)
- **crates/sheaf-codec** (7 cross-edges)
- **src/dict · append** (6 cross-edges)
- **sheaf-app/src · PageError** (5 cross-edges)
- **crates · read** (5 cross-edges)
- **crates/sheaf-runtime · a_reordered_delivery_reaches_th…** (4 cross-edges)
- **crates · Tok** (4 cross-edges)
- **crates · serve_one** (4 cross-edges)
- **crates · RowStore** (3 cross-edges)
- **crates/sheaf-runtime · ReplicationError** (3 cross-edges)
- **src/topology · TopologyError** (3 cross-edges)
- **crates/sheaf-native · KernelError** (2 cross-edges)
- **sheaf-runtime/src · LockFreeNerveRouter** (2 cross-edges)
- **src/bin +6 dirs** (2 cross-edges)
- **sheaf-vcs/src · append** (2 cross-edges)
- **crates · push** (2 cross-edges)
- **sheaf-runtime/src · new** (2 cross-edges)
- **sheaf-native/src · sheaf_chebyshev_t** (1 cross-edges)
- **crates · Token** (1 cross-edges)
- **crates · Response** (1 cross-edges)
- **crates · execute** (1 cross-edges)
- **crates/sheaf-vcs** (1 cross-edges)
- **crates · insert** (1 cross-edges)
- **src/bin · parse** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-46")
explore(operation:"context", task:"understand sheaf-codec/src +24 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"sheaf-db/crates/sheaf-engine/src/bin/bundle_load_bench.rs::main"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
