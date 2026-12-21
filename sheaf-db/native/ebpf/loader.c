/* Timestamp: 2026-12-21_09-29-08 +05:30
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 * Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
 *
 * native/ebpf/loader.c - eBPF VFS loader capability probe (F04).
 *
 * This translation unit owns the native capability probe. On Linux it checks
 * the BPF filesystem and privilege boundary. On every other platform it
 * returns the named unsupported reason. A missing load path is never reported
 * as an attached program.
 */
#include "sheaf_ebpf.h"

#include <stdio.h>
#include <string.h>

#if defined(__linux__)
#include <unistd.h>
#endif

int sheaf_ebpf_capability(char *reason, size_t reason_len) {
    if (reason != NULL && reason_len > 0) {
        reason[0] = '\0';
    }
#if defined(__linux__)
    if (access("/sys/fs/bpf", 0) != 0) {
        if (reason != NULL && reason_len > 0) {
            snprintf(reason, reason_len,
                "eBPF VFS interception requires a mounted BPF filesystem at /sys/fs/bpf");
        }
        return 1;
    }
    if (geteuid() != 0) {
        if (reason != NULL && reason_len > 0) {
            snprintf(reason, reason_len,
                "eBPF VFS interception requires Linux with CAP_BPF and a clang BPF target");
        }
        return 1;
    }
    if (reason != NULL && reason_len > 0) {
        snprintf(reason, reason_len,
            "eBPF loader object is not linked into the current host build");
    }
    return 1;
#else
    if (reason != NULL && reason_len > 0) {
        snprintf(reason, reason_len,
            "eBPF VFS interception requires Linux with CAP_BPF and a clang BPF target");
    }
    return 1;
#endif
}

int sheaf_ebpf_load(const char *object_path, char *reason, size_t reason_len) {
    (void)object_path;
    (void)sheaf_ebpf_capability(reason, reason_len);
    return -1;
}

int sheaf_ebpf_decide(int op, const char *path, int read_only) {
    if (path == NULL) {
        return 1;
    }
    /* Protected prefix policy is supplied by the Rust RuleSet; this C entry
     * point covers only the read-only write gate for callers in C. */
    if (read_only != 0 && op == 1) {
        return 2;
    }
    return 0;
}
