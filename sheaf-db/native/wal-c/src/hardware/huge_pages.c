/*
 * Timestamp: 2026-12-23_14-48-00 +05:30
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 *
 * huge_pages.c - Cross-platform huge-page allocation helper (Tier 2b, C11).
 *
 * Returns NULL when huge pages cannot be allocated. No silent fallback to
 * regular pages is performed.
 */
#ifndef _DEFAULT_SOURCE
#define _DEFAULT_SOURCE
#endif
#include "sheaf_wal.h"

#if defined(_WIN32)
#include <windows.h>

void* sheaf_huge_pages_alloc(size_t bytes) {
    if (bytes == 0) return NULL;
    return VirtualAlloc(NULL, bytes,
                        MEM_RESERVE | MEM_COMMIT | MEM_LARGE_PAGES,
                        PAGE_READWRITE);
}

int sheaf_huge_pages_free(void* ptr, size_t bytes) {
    (void)bytes;
    if (ptr == NULL) return SHEAF_WAL_OK;
    return VirtualFree(ptr, 0, MEM_RELEASE) ? SHEAF_WAL_OK : SHEAF_WAL_EIO;
}
#else
#include <sys/mman.h>

#ifndef MAP_HUGETLB
#define MAP_HUGETLB 0
#endif

void* sheaf_huge_pages_alloc(size_t bytes) {
    if (bytes == 0 || MAP_HUGETLB == 0) return NULL;
    void* p = mmap(NULL, bytes, PROT_READ | PROT_WRITE,
                   MAP_PRIVATE | MAP_ANONYMOUS | MAP_HUGETLB, -1, 0);
    return (p == MAP_FAILED) ? NULL : p;
}

int sheaf_huge_pages_free(void* ptr, size_t bytes) {
    if (ptr == NULL) return SHEAF_WAL_OK;
    return (munmap(ptr, bytes) == 0) ? SHEAF_WAL_OK : SHEAF_WAL_EIO;
}
#endif
