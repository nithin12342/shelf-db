/* Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 * Base commit: e7d7915914fabaded4238696437cf34f020d8991
 * Working HEAD at write time: ea1148c99581582512ff7ecfa194dac799d972e2
 *
 * Canonical systems ABI for the SheafDB native tier. Field order, types, and
 * sizes are a contract shared with the Rust mirror in sheaf-sys.
 */
#ifndef SHEAF_ABI_H
#define SHEAF_ABI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define SHEAF_ABI_VERSION 1u
#define SHEAF_CELL_DESCRIPTOR_SIZE 64u
#define SHEAF_CELL_DESCRIPTOR_ALIGN 64u

/* Explicit error codes. Every exported function returns one of these. */
#define SHEAF_ABI_OK 0
#define SHEAF_ABI_EINVAL (-1)
#define SHEAF_ABI_ENOMEM (-2)
#define SHEAF_ABI_EMAP (-3)
#define SHEAF_ABI_EALIGN (-4)
#define SHEAF_ABI_ERANGE (-5)
#define SHEAF_ABI_EUNSUPPORTED (-6)

/* Backend identifiers reported by sheaf_pullback_backend_id. */
#define SHEAF_PULLBACK_BACKEND_SCALAR 0
#define SHEAF_PULLBACK_BACKEND_AVX2 1
#define SHEAF_PULLBACK_BACKEND_AVX512 2

/* Magic value for FiberSlabHeader: ASCII "SHSL" in little-endian order. */
#define SHEAF_SLAB_MAGIC UINT32_C(0x5348534c)

/*
 * Canonical cell descriptor. GCC is the build tool of record, so the
 * alignment attribute gives the required 64-byte alignment and size.
 */
typedef struct __attribute__((aligned(64))) CellDescriptor {
    uint64_t incidence_mask;
    uint64_t fiber_offset;
    uint32_t fiber_len;
    uint16_t dimension;
    uint16_t epoch_id;
    uint32_t boundary_csr_offset;
    uint32_t coboundary_csr_offset;
    uint16_t boundary_count;
    uint16_t coboundary_count;
    uint32_t cell_id;
    float cayley_param[4];
    uint8_t reserved[8];
} CellDescriptor;

#ifdef __cplusplus
static_assert(sizeof(CellDescriptor) == 64,
              "CellDescriptor must be exactly 64 bytes");
static_assert(alignof(CellDescriptor) == 64,
              "CellDescriptor must be 64-byte aligned");
#else
_Static_assert(sizeof(CellDescriptor) == 64,
               "CellDescriptor must be exactly 64 bytes");
_Static_assert(_Alignof(CellDescriptor) == 64,
               "CellDescriptor must be 64-byte aligned");
#endif

/* Header placed at byte zero of an allocated slab. Exactly 64 bytes. */
typedef struct FiberSlabHeader {
    uint32_t magic;
    uint32_t version;
    uint64_t total_bytes;
    uint64_t used_bytes;
    uint64_t cell_count;
    uint64_t descriptor_offset;
    uint64_t data_offset;
    uint64_t reserved[2];
} FiberSlabHeader;

#ifdef __cplusplus
static_assert(sizeof(FiberSlabHeader) == 64,
              "FiberSlabHeader must be exactly 64 bytes");
#else
_Static_assert(sizeof(FiberSlabHeader) == 64,
               "FiberSlabHeader must be exactly 64 bytes");
#endif

/* Caller-owned scratch and results for one pullback operation. */
typedef struct PullbackBatch {
    uint64_t incidence_mask;
    const uint64_t *left_bits;
    const uint64_t *right_bits;
    uint64_t *mask_scratch;
    uint32_t *out_positions;
    uint32_t word_count;
    uint32_t out_capacity;
    uint32_t out_count;
    uint32_t flags;
    uint32_t reserved[2];
} PullbackBatch;

#ifdef __cplusplus
static_assert(sizeof(PullbackBatch) == 64,
              "PullbackBatch must be exactly 64 bytes");
#else
_Static_assert(sizeof(PullbackBatch) == 64,
               "PullbackBatch must be exactly 64 bytes");
#endif

/* Zero-copy view into a slab. The pointer aliases slab storage. */
typedef struct SlabSlice {
    void *ptr;
    size_t len;
    uint64_t byte_offset;
} SlabSlice;

/* Opaque slab handle. Definition lives in slab_dma.c. */
typedef struct SheafSlab SheafSlab;

/* Slab allocation and zero-copy slicing. */
int32_t sheaf_slab_alloc(size_t size_bytes, size_t alignment, SheafSlab **out);
int32_t sheaf_slab_free(SheafSlab *slab);
int32_t sheaf_slab_slice(const SheafSlab *slab, uint64_t byte_offset,
                         size_t len, SlabSlice *out);
int32_t sheaf_slab_init_header(SheafSlab *slab, uint64_t cell_count,
                               uint64_t descriptor_offset,
                               uint64_t data_offset);
const char *sheaf_slab_error_string(int32_t code);

/* Bit-parallel incidence intersection and trailing-zero extraction. */
int32_t sheaf_pullback_intersect(const uint64_t *a, const uint64_t *b,
                                 size_t word_count, uint64_t *out);
size_t sheaf_pullback_extract(const uint64_t *bits, size_t word_count,
                              uint32_t *out, size_t capacity);
int32_t sheaf_pullback_batch(PullbackBatch *batch);
int32_t sheaf_pullback_backend_id(void);
const char *sheaf_pullback_backend_name(void);

/* Closed-form Cayley rotations. params[0..2] form the generator vector and
 * params[3] scales that vector. Output matrices are row-major. */
int32_t sheaf_cayley_so2(const float params[4], float out[4]);
int32_t sheaf_cayley_so3(const float params[4], float out[9]);

#ifdef __cplusplus
}
#endif

#endif /* SHEAF_ABI_H */
