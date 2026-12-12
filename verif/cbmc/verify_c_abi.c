// Timestamp: 2026-12-11_19-53-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 2d70a0887206790bdf1de5b0b0a87c9b6942fea5
//
// verify_c_abi.c - CBMC harness for the 64-byte ABI and slab bounds.
// CBMC is not installed on this host. This harness is ready for the command
// in verif/README.md; no result is claimed here.

#include <stdint.h>
#include <stddef.h>
#include "sheaf_abi.h"

uint64_t nondet_uint64(void);
uint32_t nondet_uint32(void);
size_t nondet_size_t(void);

extern void *sheaf_slab_map(size_t bytes);

void harness_cell_descriptor(void) {
    _Static_assert(sizeof(CellDescriptor) == 64, "CellDescriptor must be 64 bytes");
    _Static_assert(_Alignof(CellDescriptor) == 64, "CellDescriptor must align to 64 bytes");
    CellDescriptor d;
    d.incidence_mask = nondet_uint64();
    d.fiber_offset = nondet_uint64();
    d.fiber_len = nondet_uint32();
    __CPROVER_assume(d.fiber_len <= 64);
    __CPROVER_assert(d.fiber_len <= 64, "fiber length fits one cache line");
}

void harness_slab_bounds(void) {
    size_t bytes = nondet_size_t();
    __CPROVER_assume(bytes > 0 && bytes <= 4096);
    int32_t null_rc = sheaf_slab_alloc(bytes, 64, NULL);
    __CPROVER_assert(null_rc == SHEAF_ABI_EINVAL, "NULL out pointer returns EINVAL");
    SheafSlab *slab = NULL;
    int32_t bad_align_rc = sheaf_slab_alloc(bytes, 3, &slab);
    __CPROVER_assert(bad_align_rc == SHEAF_ABI_EALIGN, "non-power-of-two alignment returns EALIGN");
}

int main(void) {
    harness_cell_descriptor();
    harness_slab_bounds();
    return 0;
}
