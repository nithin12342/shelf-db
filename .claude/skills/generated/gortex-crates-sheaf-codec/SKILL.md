---
name: gortex-crates-sheaf-codec
description: "Work in the crates/sheaf-codec area — 180 symbols across 10 files (86% cohesion)"
---

# crates/sheaf-codec

180 symbols | 10 files | 86% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-codec/src/alp.rs`
- `sheaf-db/crates/sheaf-codec/src/bitpack.rs`
- `sheaf-db/crates/sheaf-codec/src/error.rs`
- `sheaf-db/crates/sheaf-codec/src/for_.rs`
- `sheaf-db/crates/sheaf-codec/src/fsst.rs`
- `sheaf-db/crates/sheaf-codec/src/raw.rs`
- `sheaf-db/crates/sheaf-codec/src/rle.rs`
- `sheaf-db/crates/sheaf-codec/src/select.rs`
- `sheaf-db/crates/sheaf-codec/src/traits.rs`
- `sheaf-db/crates/sheaf-codec/tests/roundtrip.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-codec/src/alp.rs` | id, decode, data, name, encode, ... |
| `sheaf-db/crates/sheaf-codec/src/bitpack.rs` | value, data, every_width_round_trips, estimate, a_zero_width_block_occupies_no_byte, ... |
| `sheaf-db/crates/sheaf-codec/src/error.rs` | 0, CodecError, UnknownCodec, 0, fmt, ... |
| `sheaf-db/crates/sheaf-codec/src/for_.rs` | bytes, estimate, decode, frame_i64, FrameOfReferenceCodec, ... |
| `sheaf-db/crates/sheaf-codec/src/fsst.rs` | table_map, from_bytes, len, substring_counts, bytes, ... |
| `sheaf-db/crates/sheaf-codec/src/raw.rs` | decode, bytes |
| `sheaf-db/crates/sheaf-codec/src/rle.rs` | out, count, finish, values, values, ... |
| `sheaf-db/crates/sheaf-codec/src/select.rs` | codec_by_id, the_registry_is_in_ascending_id_order, id, codecs |
| `sheaf-db/crates/sheaf-codec/src/traits.rs` | decode, ty, DecodedColumn, is_empty, bytes, ... |
| `sheaf-db/crates/sheaf-codec/tests/roundtrip.rs` | every_codec_rejects_a_truncated_buffer |

## Connected Communities

- **crates · collect** (12 cross-edges)
- **sheaf-codec/src +24 dirs** (9 cross-edges)
- **crates · Clone** (2 cross-edges)
- **src/bin +6 dirs** (2 cross-edges)
- **sheaf-codec/src** (2 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-33")
explore(operation:"context", task:"understand crates/sheaf-codec", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
