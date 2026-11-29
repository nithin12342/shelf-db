/* flops_probe.c -- hardware probe for the SheafDB timing-table review. */
/* Timestamp: 2026-11-29 19:11:55 +05:30 (UTC+05:30). */
/* Remote: origin https://github.com/nithin12342/shelf-db.git */
/* Branch: combined-stack-feature-improvement */
#include <stdio.h>
#include <stdlib.h>
#include <windows.h>
#include <immintrin.h>

static volatile double sink_d;
static volatile float sink_f;

static double now_s(void) {
    LARGE_INTEGER freq, tick;
    QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&tick);
    return (double)tick.QuadPart / (double)freq.QuadPart;
}

static double probe_f64(long iters) {
    __m256d a0 = _mm256_set1_pd(1.0000001);
    __m256d a1 = _mm256_set1_pd(1.0000002);
    __m256d a2 = _mm256_set1_pd(1.0000003);
    __m256d a3 = _mm256_set1_pd(1.0000004);
    __m256d a4 = _mm256_set1_pd(1.0000005);
    __m256d a5 = _mm256_set1_pd(1.0000006);
    __m256d a6 = _mm256_set1_pd(1.0000007);
    __m256d a7 = _mm256_set1_pd(1.0000008);
    __m256d x = _mm256_set1_pd(1.000000001);
    double t0 = now_s();
    for (long i = 0; i < iters; ++i) {
        a0 = _mm256_fmadd_pd(x, a0, x);
        a1 = _mm256_fmadd_pd(x, a1, x);
        a2 = _mm256_fmadd_pd(x, a2, x);
        a3 = _mm256_fmadd_pd(x, a3, x);
        a4 = _mm256_fmadd_pd(x, a4, x);
        a5 = _mm256_fmadd_pd(x, a5, x);
        a6 = _mm256_fmadd_pd(x, a6, x);
        a7 = _mm256_fmadd_pd(x, a7, x);
    }
    double dt = now_s() - t0;
    __m256d s = _mm256_add_pd(_mm256_add_pd(a0, a1), _mm256_add_pd(a2, a3));
    s = _mm256_add_pd(s, _mm256_add_pd(_mm256_add_pd(a4, a5), _mm256_add_pd(a6, a7)));
    double v[4];
    _mm256_storeu_pd(v, s);
    sink_d = v[0] + v[1] + v[2] + v[3];
    /* 8 fused multiply-adds * 4 lanes * 2 operations = 64 flops per iteration. */
    return ((double)iters * 64.0) / dt / 1e9;
}

static double probe_f32(long iters) {
    __m256 a0 = _mm256_set1_ps(1.0000001f);
    __m256 a1 = _mm256_set1_ps(1.0000002f);
    __m256 a2 = _mm256_set1_ps(1.0000003f);
    __m256 a3 = _mm256_set1_ps(1.0000004f);
    __m256 a4 = _mm256_set1_ps(1.0000005f);
    __m256 a5 = _mm256_set1_ps(1.0000006f);
    __m256 a6 = _mm256_set1_ps(1.0000007f);
    __m256 a7 = _mm256_set1_ps(1.0000008f);
    __m256 x = _mm256_set1_ps(1.00000001f);
    double t0 = now_s();
    for (long i = 0; i < iters; ++i) {
        a0 = _mm256_fmadd_ps(x, a0, x);
        a1 = _mm256_fmadd_ps(x, a1, x);
        a2 = _mm256_fmadd_ps(x, a2, x);
        a3 = _mm256_fmadd_ps(x, a3, x);
        a4 = _mm256_fmadd_ps(x, a4, x);
        a5 = _mm256_fmadd_ps(x, a5, x);
        a6 = _mm256_fmadd_ps(x, a6, x);
        a7 = _mm256_fmadd_ps(x, a7, x);
    }
    double dt = now_s() - t0;
    __m256 s = _mm256_add_ps(_mm256_add_ps(a0, a1), _mm256_add_ps(a2, a3));
    s = _mm256_add_ps(s, _mm256_add_ps(_mm256_add_ps(a4, a5), _mm256_add_ps(a6, a7)));
    float v[8];
    _mm256_storeu_ps(v, s);
    sink_f = v[0] + v[1] + v[2] + v[3] + v[4] + v[5] + v[6] + v[7];
    /* 8 fused multiply-adds * 8 lanes * 2 operations = 128 flops per iteration. */
    return ((double)iters * 128.0) / dt / 1e9;
}

static double probe_bw(size_t bytes, int passes) {
    double *p = (double *)_aligned_malloc(bytes, 64);
    if (!p) return -1.0;
    for (size_t i = 0; i < bytes / sizeof(double); ++i) {
        p[i] = (double)(i & 255) * 0.001;
    }
    __m256d a0 = _mm256_setzero_pd();
    __m256d a1 = _mm256_setzero_pd();
    __m256d a2 = _mm256_setzero_pd();
    __m256d a3 = _mm256_setzero_pd();
    __m256d a4 = _mm256_setzero_pd();
    __m256d a5 = _mm256_setzero_pd();
    __m256d a6 = _mm256_setzero_pd();
    __m256d a7 = _mm256_setzero_pd();
    size_t nvec = bytes / 32;
    double t0 = now_s();
    for (int pass = 0; pass < passes; ++pass) {
        for (size_t i = 0; i + 8 <= nvec; i += 8) {
            a0 = _mm256_add_pd(a0, _mm256_load_pd(p + (i + 0) * 4));
            a1 = _mm256_add_pd(a1, _mm256_load_pd(p + (i + 1) * 4));
            a2 = _mm256_add_pd(a2, _mm256_load_pd(p + (i + 2) * 4));
            a3 = _mm256_add_pd(a3, _mm256_load_pd(p + (i + 3) * 4));
            a4 = _mm256_add_pd(a4, _mm256_load_pd(p + (i + 4) * 4));
            a5 = _mm256_add_pd(a5, _mm256_load_pd(p + (i + 5) * 4));
            a6 = _mm256_add_pd(a6, _mm256_load_pd(p + (i + 6) * 4));
            a7 = _mm256_add_pd(a7, _mm256_load_pd(p + (i + 7) * 4));
        }
    }
    double dt = now_s() - t0;
    __m256d s = _mm256_add_pd(_mm256_add_pd(a0, a1), _mm256_add_pd(a2, a3));
    s = _mm256_add_pd(s, _mm256_add_pd(_mm256_add_pd(a4, a5), _mm256_add_pd(a6, a7)));
    double v[4];
    _mm256_storeu_pd(v, s);
    sink_d = v[0] + v[1] + v[2] + v[3];
    double moved = (double)(nvec / 8 * 8) * 32.0 * (double)passes;
    _aligned_free(p);
    return moved / dt / 1e9;
}

int main(void) {
    printf("avx2=%d fma=%d\n", __builtin_cpu_supports("avx2"), __builtin_cpu_supports("fma"));
    double f64 = probe_f64(300000000L);
    double f32 = probe_f32(300000000L);
    double bw = probe_bw((size_t)256 * 1024 * 1024, 64);
    printf("fp64_gflops=%.3f\n", f64);
    printf("fp32_gflops=%.3f\n", f32);
    printf("stream_gbps=%.3f\n", bw);
    printf("balance_fp64_flop_per_byte=%.3f\n", f64 * 1e9 / (bw * 1e9));
    printf("balance_fp32_flop_per_byte=%.3f\n", f32 * 1e9 / (bw * 1e9));
    printf("sink=%.9g %.9g\n", sink_d, sink_f);
    return 0;
}
