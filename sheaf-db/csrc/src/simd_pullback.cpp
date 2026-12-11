/* Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 * Base commit: e7d7915914fabaded4238696437cf34f020d8991
 * Working HEAD at write time: ea1148c99581582512ff7ecfa194dac799d972e2
 *
 * Bit-parallel incidence intersection and trailing-zero offset extraction.
 * The backend is selected at compile time by the target flags. The selected
 * backend is reported by sheaf_pullback_backend_id and _name. A portable
 * scalar path is used when no vector target is enabled.
 */
#include "sheaf_abi.h"

#include <cstddef>
#include <cstdint>

#if defined(__AVX512F__)
#include <immintrin.h>
#define SHEAF_BACKEND_IDENT SHEAF_PULLBACK_BACKEND_AVX512
#define SHEAF_BACKEND_LABEL "avx512"
#elif defined(__AVX2__)
#include <immintrin.h>
#define SHEAF_BACKEND_IDENT SHEAF_PULLBACK_BACKEND_AVX2
#define SHEAF_BACKEND_LABEL "avx2"
#else
#define SHEAF_BACKEND_IDENT SHEAF_PULLBACK_BACKEND_SCALAR
#define SHEAF_BACKEND_LABEL "scalar"
#endif

extern "C" {

int32_t sheaf_pullback_backend_id(void)
{
    return SHEAF_BACKEND_IDENT;
}

const char *sheaf_pullback_backend_name(void)
{
    return SHEAF_BACKEND_LABEL;
}

static inline int32_t sheaf_ctz64(uint64_t value, uint32_t *position)
{
    if (value == 0u || position == NULL) {
        return SHEAF_ABI_EINVAL;
    }
#if defined(__GNUC__)
    *position = static_cast<uint32_t>(__builtin_ctzll(value));
#else
    uint32_t bit = 0u;
    while ((value & UINT64_C(1)) == 0u) {
        value >>= 1;
        ++bit;
    }
    *position = bit;
#endif
    return SHEAF_ABI_OK;
}

int32_t sheaf_pullback_intersect(const uint64_t *a, const uint64_t *b,
                                 size_t word_count, uint64_t *out)
{
    if (a == NULL || b == NULL || out == NULL) {
        return SHEAF_ABI_EINVAL;
    }

    size_t index = 0u;
#if defined(SHEAF_BACKEND_IDENT) && SHEAF_BACKEND_IDENT == SHEAF_PULLBACK_BACKEND_AVX512
    for (; index + 8u <= word_count; index += 8u) {
        __m512i left = _mm512_loadu_si512(reinterpret_cast<const void *>(a + index));
        __m512i right = _mm512_loadu_si512(reinterpret_cast<const void *>(b + index));
        _mm512_storeu_si512(reinterpret_cast<void *>(out + index),
                            _mm512_and_si512(left, right));
    }
#elif defined(SHEAF_BACKEND_IDENT) && SHEAF_BACKEND_IDENT == SHEAF_PULLBACK_BACKEND_AVX2
    for (; index + 4u <= word_count; index += 4u) {
        __m256i left = _mm256_loadu_si256(reinterpret_cast<const __m256i *>(a + index));
        __m256i right = _mm256_loadu_si256(reinterpret_cast<const __m256i *>(b + index));
        _mm256_storeu_si256(reinterpret_cast<__m256i *>(out + index),
                            _mm256_and_si256(left, right));
    }
#endif
    for (; index < word_count; ++index) {
        out[index] = a[index] & b[index];
    }
    return SHEAF_ABI_OK;
}

size_t sheaf_pullback_extract(const uint64_t *bits, size_t word_count,
                              uint32_t *out, size_t capacity)
{
    if (bits == NULL || out == NULL) {
        return 0u;
    }

    size_t found = 0u;
    for (size_t word = 0u; word < word_count; ++word) {
        uint64_t value = bits[word];
        while (value != 0u) {
            if (found >= capacity) {
                return found;
            }
            uint32_t low = 0u;
            if (sheaf_ctz64(value, &low) != SHEAF_ABI_OK) {
                return found;
            }
            const uint64_t absolute = static_cast<uint64_t>(word) * 64u + low;
            if (absolute > 0xFFFFFFFFull) {
                return found;
            }
            out[found] = static_cast<uint32_t>(absolute);
            ++found;
            value &= value - UINT64_C(1);
        }
    }
    return found;
}

int32_t sheaf_pullback_batch(PullbackBatch *batch)
{
    if (batch == NULL) {
        return SHEAF_ABI_EINVAL;
    }
    if (batch->left_bits == NULL || batch->right_bits == NULL ||
        batch->mask_scratch == NULL || batch->out_positions == NULL) {
        return SHEAF_ABI_EINVAL;
    }
    if (batch->word_count == 0u || batch->out_capacity == 0u) {
        return SHEAF_ABI_EINVAL;
    }

    const int32_t rc = sheaf_pullback_intersect(batch->left_bits,
                                                batch->right_bits,
                                                batch->word_count,
                                                batch->mask_scratch);
    if (rc != SHEAF_ABI_OK) {
        return rc;
    }

    uint64_t mask = ~UINT64_C(0);
    size_t total = 0u;
    for (size_t word = 0u; word < batch->word_count; ++word) {
        const uint64_t value = batch->mask_scratch[word];
        mask &= value;
#if defined(__GNUC__)
        total += static_cast<size_t>(__builtin_popcountll(value));
#else
        uint64_t scan = value;
        while (scan != 0u) {
            scan &= scan - UINT64_C(1);
            ++total;
        }
#endif
    }
    if (total > static_cast<size_t>(batch->out_capacity)) {
        return SHEAF_ABI_ERANGE;
    }

    batch->incidence_mask = mask;
    batch->out_count = static_cast<uint32_t>(
        sheaf_pullback_extract(batch->mask_scratch, batch->word_count,
                               batch->out_positions, batch->out_capacity));
    return SHEAF_ABI_OK;
}

} /* extern "C" */
