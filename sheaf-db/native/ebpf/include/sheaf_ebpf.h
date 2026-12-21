/* Timestamp: 2026-12-21_09-29-08 +05:30
 * Remote: origin https://github.com/nithin12342/shelf-db.git
 * Branch: combined-stack-feature-improvement
 * Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
 *
 * native/ebpf/include/sheaf_ebpf.h - C ABI for the eBPF VFS loader (F04).
 *
 * The loader reports an explicit capability reason when the host cannot
 * attach a BPF program. It never returns success without an attach.
 */
#ifndef SHEAF_EBPF_H
#define SHEAF_EBPF_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Return 0 when the host can attach a VFS BPF program, 1 otherwise. */
int sheaf_ebpf_capability(char *reason, size_t reason_len);

/* Load and attach one BPF object. Return 0 on success, -1 on failure. */
int sheaf_ebpf_load(const char *object_path, char *reason, size_t reason_len);

/* Return the policy decision for one VFS event: 0 allow, 1 deny protected,
 * 2 deny read-only. The evaluate hook delegates to the Rust rule set. */
int sheaf_ebpf_decide(int op, const char *path, int read_only);

#ifdef __cplusplus
}
#endif

#endif /* SHEAF_EBPF_H */
