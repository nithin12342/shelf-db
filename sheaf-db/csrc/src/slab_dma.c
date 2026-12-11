/* Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 * Base commit: e7d7915914fabaded4238696437cf34f020d8991
 * Working HEAD at write time: ea1148c99581582512ff7ecfa194dac799d972e2
 *
 * Aligned slab allocation and zero-copy slice descriptors. Allocation uses
 * the virtual-memory API of the host. No silent fallback exists: an
 * unsupported host or a failed map returns an explicit error code.
 */
#include "sheaf_abi.h"

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#if defined(_WIN32)
#include <windows.h>
#define SHEAF_SLAB_BACKEND_WIN32 1
#elif defined(__unix__) || defined(__APPLE__)
#include <sys/mman.h>
#include <unistd.h>
#define SHEAF_SLAB_BACKEND_POSIX 1
#else
#define SHEAF_SLAB_BACKEND_NONE 1
#endif

struct SheafSlab {
    void *base;
    uint8_t *data;
    size_t map_bytes;
    size_t usable_bytes;
    size_t alignment;
};

static int32_t sheaf_is_power_of_two(size_t value)
{
    return value != 0u && (value & (value - 1u)) == 0u;
}

const char *sheaf_slab_error_string(int32_t code)
{
    switch (code) {
    case SHEAF_ABI_OK:           return "ok";
    case SHEAF_ABI_EINVAL:       return "invalid argument";
    case SHEAF_ABI_ENOMEM:       return "handle allocation failed";
    case SHEAF_ABI_EMAP:         return "virtual memory map failed";
    case SHEAF_ABI_EALIGN:       return "alignment is not a power of two";
    case SHEAF_ABI_ERANGE:       return "range or size overflow";
    case SHEAF_ABI_EUNSUPPORTED: return "host has no supported memory map API";
    default:                     return "unknown error code";
    }
}

int32_t sheaf_slab_alloc(size_t size_bytes, size_t alignment, SheafSlab **out)
{
    if (out == NULL) {
        return SHEAF_ABI_EINVAL;
    }
    *out = NULL;
    if (size_bytes == 0u || alignment == 0u || !sheaf_is_power_of_two(alignment)) {
        return SHEAF_ABI_EALIGN;
    }
    if (size_bytes > SIZE_MAX - (alignment - 1u)) {
        return SHEAF_ABI_ERANGE;
    }

#if defined(SHEAF_SLAB_BACKEND_NONE)
    (void)size_bytes;
    (void)alignment;
    return SHEAF_ABI_EUNSUPPORTED;
#else
    const size_t map_bytes = size_bytes + (alignment - 1u);
    void *base = NULL;

#if defined(SHEAF_SLAB_BACKEND_WIN32)
    base = VirtualAlloc(NULL, map_bytes, MEM_COMMIT | MEM_RESERVE,
                        PAGE_READWRITE);
    if (base == NULL) {
        return SHEAF_ABI_EMAP;
    }
#else
    base = mmap(NULL, map_bytes, PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (base == MAP_FAILED) {
        return SHEAF_ABI_EMAP;
    }
#endif

    const uintptr_t raw = (uintptr_t)base;
    if (raw > UINTPTR_MAX - (alignment - 1u)) {
#if defined(SHEAF_SLAB_BACKEND_WIN32)
        (void)VirtualFree(base, 0u, MEM_RELEASE);
#else
        (void)munmap(base, map_bytes);
#endif
        return SHEAF_ABI_ERANGE;
    }
    const uintptr_t aligned = (raw + (alignment - 1u)) & ~((uintptr_t)alignment - 1u);

    SheafSlab *slab = (SheafSlab *)malloc(sizeof(SheafSlab));
    if (slab == NULL) {
#if defined(SHEAF_SLAB_BACKEND_WIN32)
        (void)VirtualFree(base, 0u, MEM_RELEASE);
#else
        (void)munmap(base, map_bytes);
#endif
        return SHEAF_ABI_ENOMEM;
    }
    slab->base = base;
    slab->data = (uint8_t *)aligned;
    slab->map_bytes = map_bytes;
    slab->usable_bytes = size_bytes;
    slab->alignment = alignment;
    *out = slab;
    return SHEAF_ABI_OK;
#endif
}

int32_t sheaf_slab_free(SheafSlab *slab)
{
    if (slab == NULL || slab->base == NULL) {
        return SHEAF_ABI_EINVAL;
    }

#if defined(SHEAF_SLAB_BACKEND_WIN32)
    const BOOL released = VirtualFree(slab->base, 0u, MEM_RELEASE);
    if (released == 0) {
        return SHEAF_ABI_EMAP;
    }
#elif defined(SHEAF_SLAB_BACKEND_POSIX)
    if (munmap(slab->base, slab->map_bytes) != 0) {
        return SHEAF_ABI_EMAP;
    }
#else
    return SHEAF_ABI_EUNSUPPORTED;
#endif

    slab->base = NULL;
    slab->data = NULL;
    slab->map_bytes = 0u;
    slab->usable_bytes = 0u;
    slab->alignment = 0u;
    free(slab);
    return SHEAF_ABI_OK;
}

int32_t sheaf_slab_slice(const SheafSlab *slab, uint64_t byte_offset,
                         size_t len, SlabSlice *out)
{
    if (slab == NULL || slab->data == NULL || out == NULL) {
        return SHEAF_ABI_EINVAL;
    }
    if (byte_offset > (uint64_t)slab->usable_bytes) {
        return SHEAF_ABI_ERANGE;
    }
    if (len > slab->usable_bytes - (size_t)byte_offset) {
        return SHEAF_ABI_ERANGE;
    }
    out->ptr = (void *)(slab->data + (size_t)byte_offset);
    out->len = len;
    out->byte_offset = byte_offset;
    return SHEAF_ABI_OK;
}

int32_t sheaf_slab_init_header(SheafSlab *slab, uint64_t cell_count,
                               uint64_t descriptor_offset,
                               uint64_t data_offset)
{
    if (slab == NULL || slab->data == NULL) {
        return SHEAF_ABI_EINVAL;
    }
    if (slab->usable_bytes < sizeof(FiberSlabHeader)) {
        return SHEAF_ABI_ERANGE;
    }
    if (descriptor_offset > (uint64_t)slab->usable_bytes ||
        data_offset > (uint64_t)slab->usable_bytes) {
        return SHEAF_ABI_ERANGE;
    }

    FiberSlabHeader *header = (FiberSlabHeader *)slab->data;
    header->magic = SHEAF_SLAB_MAGIC;
    header->version = SHEAF_ABI_VERSION;
    header->total_bytes = (uint64_t)slab->map_bytes;
    header->used_bytes = (uint64_t)slab->usable_bytes;
    header->cell_count = cell_count;
    header->descriptor_offset = descriptor_offset;
    header->data_offset = data_offset;
    header->reserved[0] = 0u;
    header->reserved[1] = 0u;
    return SHEAF_ABI_OK;
}
