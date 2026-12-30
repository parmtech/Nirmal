/* SPDX-License-Identifier: Apache-2.0 */
/* C baseline for ipc_endpoint_bench.nirmal: same endpoint
 * logic (4x16, owner check, drop/reject counters), same
 * 20,000,000 send+receive pairs, same checksum exit.
 * Benchmark only; not part of the OS. */
#include <stdint.h>
static int32_t senders[64], tags[64], firsts[64], seconds[64];
static int32_t head_[4], count_[4], open_[4], owner_[4], gen_[4];
static int32_t drops_[4], rejects_[4];
static int32_t got_sender[4], got_tag[4], got_a[4], got_b[4];
static int valid(int ep) { return ep >= 0 && ep < 4; }
static int ep_open(int ep, int owner) {
    if (!valid(ep) || owner < 1 || owner > 9999 || open_[ep]) return 0;
    open_[ep] = 1; owner_[ep] = owner; head_[ep] = 0;
    count_[ep] = 0; drops_[ep] = 0; rejects_[ep] = 0; return 1;
}
static int send_msg(int ep, int sender, int tag, int a, int b) {
    if (!valid(ep) || sender < 1 || sender > 9999 || tag < 0) return -1;
    if (!open_[ep]) { rejects_[ep]++; return -1; }
    if (count_[ep] == 16) { drops_[ep]++; return 0; }
    int at = ep * 16 + (head_[ep] + count_[ep]) % 16;
    senders[at] = sender; tags[at] = tag; firsts[at] = a; seconds[at] = b;
    count_[ep]++; return 1;
}
static int recv_msg(int ep, int owner) {
    if (!valid(ep) || !open_[ep] || owner_[ep] != owner) return -1;
    if (count_[ep] == 0) return 0;
    int at = ep * 16 + head_[ep];
    got_sender[ep] = senders[at]; got_tag[ep] = tags[at];
    got_a[ep] = firsts[at]; got_b[ep] = seconds[at];
    head_[ep] = (head_[ep] + 1) % 16; count_[ep]--; return 1;
}
int main(void) {
    if (!ep_open(0, 10)) return 1;
    long total = 0;
    for (int i = 0; i < 20000000; i++) {
        if (send_msg(0, 7, 3, i, -i) != 1) return 2;
        if (recv_msg(0, 10) != 1) return 3;
        total += got_a[0] % 7;
    }
    (void)gen_; (void)got_sender; (void)got_tag; (void)got_b;
    return (int)(total % 251);
}
