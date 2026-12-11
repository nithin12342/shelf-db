/* nvme_probe.c -- unbuffered sequential storage probe for the timing-table review. */
/* Timestamp: 2026-11-29 19:11:55 +05:30 (UTC+05:30). */
/* Remote: origin https://github.com/nithin12342/shelf-db.git */
/* Branch: combined-stack-feature-improvement */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

#define CHUNK (1ULL << 20)
#define TOTAL (512ULL << 20)

static double now_s(void) {
    LARGE_INTEGER freq, tick;
    QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&tick);
    return (double)tick.QuadPart / (double)freq.QuadPart;
}

int main(void) {
    HANDLE h = CreateFileA("nvme_probe.bin", GENERIC_READ | GENERIC_WRITE,
        0, NULL, CREATE_ALWAYS,
        FILE_FLAG_NO_BUFFERING | FILE_FLAG_SEQUENTIAL_SCAN, NULL);
    if (h == INVALID_HANDLE_VALUE) {
        printf("create_failed=%lu\n", GetLastError());
        return 1;
    }
    unsigned char *buf = (unsigned char *)_aligned_malloc((size_t)CHUNK, 4096);
    if (!buf) {
        printf("alloc_failed\n");
        CloseHandle(h);
        return 1;
    }
    for (size_t i = 0; i < CHUNK; ++i) buf[i] = (unsigned char)(i & 0xff);

    DWORD written = 0;
    double t0 = now_s();
    for (unsigned long long off = 0; off < TOTAL; off += CHUNK) {
        if (!WriteFile(h, buf, (DWORD)CHUNK, &written, NULL) || written != CHUNK) {
            printf("write_failed=%lu\n", GetLastError());
            return 1;
        }
    }
    double wt = now_s() - t0;

    LARGE_INTEGER zero;
    zero.QuadPart = 0;
    if (!SetFilePointerEx(h, zero, NULL, FILE_BEGIN)) {
        printf("seek_failed=%lu\n", GetLastError());
        return 1;
    }
    DWORD read = 0;
    double t1 = now_s();
    unsigned long long bytes = 0;
    for (unsigned long long off = 0; off < TOTAL; off += CHUNK) {
        if (!ReadFile(h, buf, (DWORD)CHUNK, &read, NULL)) {
            printf("read_failed=%lu\n", GetLastError());
            return 1;
        }
        bytes += read;
    }
    double rt = now_s() - t1;

    printf("bytes_written=%llu\n", TOTAL);
    printf("bytes_read=%llu\n", bytes);
    printf("write_s=%.4f\n", wt);
    printf("read_s=%.4f\n", rt);
    printf("write_gbps=%.3f\n", (double)TOTAL / wt / 1e9);
    printf("read_gbps=%.3f\n", (double)bytes / rt / 1e9);
    _aligned_free(buf);
    CloseHandle(h);
    return 0;
}
