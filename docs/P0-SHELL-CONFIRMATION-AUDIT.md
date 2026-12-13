# P0 shell confirmation regression — 2026-12-13

Baseline: eb59e95a4e40870b9c1fd59eb7d23680a7b5a89f; shell.c Git blob 58e0fa0663eb963418bd53effc094bfc1adb472c.

Reproduced on the real C shell adapter with mocked vocabulary and syscalls (no real file deletion). An intervening blank, spaces-only, unknown, negated, malformed, extra-argument, failed-read or oversized-input event left a stale pending delete. Eight of thirteen host cases failed on the original source.

Fix: consume confirmation authority before parsing each input; re-arm only for a fully parsed new delete request. Clear pending confirmation on failed input and at session entry. Keep existing adjacent, same-byte-path confirmation behavior. No ABI change.

Local evidence on patched adapter: GCC and Clang at O0/O2, 13/13 each; GCC/Clang ASan+UBSan, 13/13 each. This is a focused mock-syscall test, not a full compiler/real kernel/QEMU proof. Dedicated CI workflow runs the same cases independently of the compiler workflow. Do not merge until required checks and full native/QEMU suites pass.

Reproduce: `cc -std=c11 -O2 -Wall -Wextra -Werror -DHOST_SHELL kernel/shell.c kernel/shell_confirmation_test.c -o /tmp/nirmal-shell-confirmation && /tmp/nirmal-shell-confirmation`.

Remaining P0: investigate sync-mp.nirmal exit 1 under CI and cross-x86/interrupt/aarch64-linux-gnu differential mismatch. Existing PRs are preserved. No release approval.
