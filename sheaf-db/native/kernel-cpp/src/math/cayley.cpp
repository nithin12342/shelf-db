// Timestamp: 2026-12-23_14-46-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// cayley.cpp - Rational Cayley SO(2) transform kernel (Tier 1, C++23).
//
// For rational parameter t = num / den, the Cayley transform produces the
// exact rational rotation matrix entries:
//   cos_num = den^2 - num^2,  sin_num = 2 * num * den,  out_den = den^2 + num^2
// Zero denominator (num == 0 && den == 0) returns SHEAF_KERNEL_EINVAL.
// Uses no exceptions, no RTTI, and no heap allocation.

#include "internal.hpp"

#include <cstdint>

extern "C" int sheaf_cayley_so2_rational(int64_t num, int64_t den,
                                         int64_t* cos_num, int64_t* sin_num,
                                         int64_t* out_den) {
    if (cos_num == nullptr || sin_num == nullptr || out_den == nullptr) {
        return SHEAF_KERNEL_EINVAL;
    }
    const __int128 n = static_cast<__int128>(num);
    const __int128 d = static_cast<__int128>(den);
    const __int128 denom = d * d + n * n;
    if (denom == 0) {
        return SHEAF_KERNEL_EINVAL;
    }
    const __int128 c = d * d - n * n;
    const __int128 s = static_cast<__int128>(2) * n * d;
    if (c < INT64_MIN || c > INT64_MAX ||
        s < INT64_MIN || s > INT64_MAX ||
        denom > INT64_MAX) {
        return SHEAF_KERNEL_EINVAL;
    }
    *cos_num = static_cast<int64_t>(c);
    *sin_num = static_cast<int64_t>(s);
    *out_den = static_cast<int64_t>(denom);
    return SHEAF_KERNEL_OK;
}

extern "C" int sheaf_cayley_apply_vec2(int64_t num, int64_t den,
                                       const float* in_xy, float* out_xy,
                                       uint32_t pairs) {
    if (in_xy == nullptr || out_xy == nullptr) {
        return SHEAF_KERNEL_EINVAL;
    }
    int64_t cn = 0, sn = 0, cd = 0;
    const int rc = sheaf_cayley_so2_rational(num, den, &cn, &sn, &cd);
    if (rc != SHEAF_KERNEL_OK) return rc;
    const double inv_d = 1.0 / static_cast<double>(cd);
    const float c = static_cast<float>(static_cast<double>(cn) * inv_d);
    const float s = static_cast<float>(static_cast<double>(sn) * inv_d);
    for (uint32_t i = 0; i < pairs; ++i) {
        const float x = in_xy[2 * i];
        const float y = in_xy[2 * i + 1];
        out_xy[2 * i]     = c * x - s * y;
        out_xy[2 * i + 1] = s * x + c * y;
    }
    return SHEAF_KERNEL_OK;
}
