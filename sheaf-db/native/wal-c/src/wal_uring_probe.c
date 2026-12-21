/* Timestamp: 2026-12-21_09-29-08 +05:30
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 * Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
 *
 * native/wal-c/src/wal_uring_probe.c - kernel io_uring capability probe (F01).
 *
 * Returns 0 only when the Linux kernel exposes io_uring and SQPOLL setup.
 * Every other platform returns 1 with a named cause in the reason buffer.
 */
#include <stddef.h>
#include <stdio.h>

#if defined(__linux__)
#include <errno.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>

struct sheaf_uring_params {
    unsigned int sq_entries;
    unsigned int cq_entries;
    unsigned int flags;
    unsigned int sq_thread_cpu;
    unsigned int sq_thread_idle;
    unsigned int features;
    unsigned int wq_fd;
    unsigned int resv[3];
    struct {
        unsigned int head;
        unsigned int tail;
        unsigned int ring_mask;
        unsigned int ring_entries;
        unsigned int flags;
        unsigned int dropped;
        unsigned int array;
        unsigned int resv1;
        unsigned long long user_addr;
    } sq;
    struct {
        unsigned int head;
        unsigned int tail;
        unsigned int ring_mask;
        unsigned int ring_entries;
        unsigned int overflow;
        unsigned int cqes;
        unsigned int flags;
        unsigned int resv;
        unsigned long long user_addr;
    } cq;
};

int sheaf_wal_uring_probe(char *reason, size_t reason_len) {
    struct sheaf_uring_params params;
    memset(&params, 0, sizeof(params));
    params.flags = 0;
    long fd = syscall(__NR_io_uring_setup, 8u, &params);
    if (fd < 0) {
        if (reason != NULL && reason_len > 0) {
            snprintf(reason, reason_len, "io_uring_setup failed: %s", strerror(errno));
        }
        return 1;
    }
    close((int)fd);
    if ((params.features & (1u << 0)) == 0) {
        if (reason != NULL && reason_len > 0) {
            snprintf(reason, reason_len,
                "io_uring is present but SQPOLL setup is not permitted");
        }
        return 1;
    }
    if (reason != NULL && reason_len > 0) {
        reason[0] = '\0';
    }
    return 0;
}
#else
int sheaf_wal_uring_probe(char *reason, size_t reason_len) {
    if (reason != NULL && reason_len > 0) {
        snprintf(reason, reason_len, "not Linux");
    }
    return 1;
}
#endif
