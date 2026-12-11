/* fsync_probe.c -- durable 4 KiB write floor for the timing-table review. */
/* Timestamp: 2026-11-29 19:11:55 +05:30 (UTC+05:30). */
/* Remote: origin https://github.com/nithin12342/shelf-db.git */
/* Branch: combined-stack-feature-improvement */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

static double now_s(void) {
    LARGE_INTEGER freq, tick;
    QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&tick);
    return (double)tick.QuadPart / (double)freq.QuadPart;
}

int main(void) {
    const int ops = 1000;
    HANDLE h = CreateFileA("fsync_probe.bin", GENERIC_WRITE, 0, NULL,
        CREATE_ALWAYS, FILE_FLAG_SEQUENTIAL_SCAN, NULL);
    if (h == INVALID_HANDLE_VALUE) {
        printf("create_failed=%lu\n", GetLastError());
        return 1;
    }
    unsigned char *buf = (unsigned char *)_aligned_malloc(4096, 4096);
    for (size_t i = 0; i < 4096; ++i) buf[i] = (unsigned char)(i & 0xff);
    DWORD written = 0;
    double t0 = now_s();
    for (int i = 0; i < ops; ++i) {
        if (!WriteFile(h, buf, 4096, &written, NULL) || written != 4096) {
            printf("write_failed=%lu\n", GetLastError());
            return 1;
        }
        if (!FlushFileBuffers(h)) {
            printf("flush_failed=%lu\n", GetLastError());
            return 1;
        }
    }
    double dt = now_s() - t0;
    printf("durable_ops=%d\n", ops);
    printf("total_s=%.4f\n", dt);
    printf("ms_per_durable_write=%.4f\n", dt * 1000.0 / ops);
    printf("buffered_write_s=0 (not measured here)\n");
    _aligned_free(buf);
    CloseHandle(h);
    return 0;
}
