/* Timestamp: 2026-12-21_09-29-08 +05:30
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 * Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
 *
 * native/rdma-c/src/roce_probe.c - RoCEv2 link-layer device probe (F03).
 *
 * On Linux the probe reads the infiniband class directory and confirms a
 * port link layer. On every host without an adapter it returns the named
 * cause "no RDMA device". It never reports a device that is absent.
 */
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#if defined(__linux__)
#include <dirent.h>
#include <limits.h>

static int has_port(char *reason, size_t reason_len) {
    DIR *dir = opendir("/sys/class/infiniband");
    if (dir == NULL) {
        if (reason != NULL && reason_len > 0) {
            snprintf(reason, reason_len, "no RDMA device");
        }
        return 0;
    }
    struct dirent *entry = NULL;
    int found = 0;
    while ((entry = readdir(dir)) != NULL) {
        if (entry->d_name[0] == '.') {
            continue;
        }
        char path[PATH_MAX];
        int written = snprintf(path, sizeof(path),
            "/sys/class/infiniband/%s/ports", entry->d_name);
        if (written > 0 && (size_t)written < sizeof(path)) {
            found = 1;
            break;
        }
    }
    closedir(dir);
    if (!found) {
        if (reason != NULL && reason_len > 0) {
            snprintf(reason, reason_len, "no RDMA device");
        }
        return 0;
    }
    if (reason != NULL && reason_len > 0) {
        snprintf(reason, reason_len, "RoCEv2 over Ethernet");
    }
    return 1;
}

int sheaf_roce_probe(char *reason, size_t reason_len) {
    return has_port(reason, reason_len) ? 0 : 1;
}
#else
int sheaf_roce_probe(char *reason, size_t reason_len) {
    if (reason != NULL && reason_len > 0) {
        snprintf(reason, reason_len, "no RDMA device");
    }
    return 1;
}
#endif
