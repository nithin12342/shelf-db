/* Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 * Base commit: e7d7915914fabaded4238696437cf34f020d8991
 * Working HEAD at write time: ea1148c99581582512ff7ecfa194dac799d972e2
 *
 * Closed-form Cayley rotation kernels for SO(2) and SO(3). Four input
 * parameters form the generator vector and its scale. No iterative solver
 * and no constant output shortcut are used.
 */
#include "sheaf_abi.h"

#include <cstdint>

extern "C" {

int32_t sheaf_cayley_so2(const float params[4], float out[4])
{
    if (params == NULL || out == NULL) {
        return SHEAF_ABI_EINVAL;
    }

    const double w = static_cast<double>(params[0]) *
                     static_cast<double>(params[3]);
    const double denominator = 1.0 + w * w;
    if (denominator == 0.0) {
        return SHEAF_ABI_ERANGE;
    }

    const double cosine = (1.0 - w * w) / denominator;
    const double sine = (2.0 * w) / denominator;
    out[0] = static_cast<float>(cosine);
    out[1] = static_cast<float>(sine);
    out[2] = static_cast<float>(-sine);
    out[3] = static_cast<float>(cosine);
    return SHEAF_ABI_OK;
}

int32_t sheaf_cayley_so3(const float params[4], float out[9])
{
    if (params == NULL || out == NULL) {
        return SHEAF_ABI_EINVAL;
    }

    const double scale = static_cast<double>(params[3]);
    const double x = static_cast<double>(params[0]) * scale;
    const double y = static_cast<double>(params[1]) * scale;
    const double z = static_cast<double>(params[2]) * scale;
    const double norm_sq = x * x + y * y + z * z;
    const double denominator = 1.0 + norm_sq;
    if (denominator == 0.0) {
        return SHEAF_ABI_ERANGE;
    }

    const double diagonal = (1.0 - norm_sq) / denominator;
    const double weight = 2.0 / denominator;

    /* R = ((1 - |v|^2) I + 2 v v^T - 2 [v]_x) / (1 + |v|^2). */
    out[0] = static_cast<float>(diagonal + weight * x * x);
    out[1] = static_cast<float>(weight * (x * y + z));
    out[2] = static_cast<float>(weight * (x * z - y));
    out[3] = static_cast<float>(weight * (x * y - z));
    out[4] = static_cast<float>(diagonal + weight * y * y);
    out[5] = static_cast<float>(weight * (y * z + x));
    out[6] = static_cast<float>(weight * (x * z + y));
    out[7] = static_cast<float>(weight * (y * z - x));
    out[8] = static_cast<float>(diagonal + weight * z * z);
    return SHEAF_ABI_OK;
}

} /* extern "C" */
