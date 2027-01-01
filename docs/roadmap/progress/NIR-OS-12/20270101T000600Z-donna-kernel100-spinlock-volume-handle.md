# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-12
- Event: TESTED
- UTC date/time: 2027-01-01T00:06:00Z
- Worker and role: Donna subagent, slice B kernel conversion
- Unique attempt/event ID: kernel100-spinlock-volume-handle-20270101
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: spinlock.h, volume_poll.h, handle.h Nirmal parity twins + golden tests, gate extra 24->27
- Dependencies and evidence paths: kernel/KERNEL-100-BOUNDARY.md (appended section)
- Base SHA: 6e4d6dab1fa8f948e468c42e502a56cb57a0451c (main), PR #566 head 32fc7f0
- Tested exact SHA: this commit (see PR head)
- Branch / PR: muse/nirmal100-kernel-b / #566 draft
- Integrated main SHA (required for COMPLETE): n/a, not complete
- Test environment: Linux x86-64, rebuilt gen2 pure kit (seed sha verified), gcc for C originals; no local QEMU
- Approval references: owner 100% order, draft PR only

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| spinlock parity | C spinlock_test.c + Nirmal twin exit 42, 2 threads x 100000 = 200000 tickets | both PASS | local run |
| volume_poll parity | C volume_poll_test.c + Nirmal twin exit 42, exact 9 scripted cases | both PASS | local run |
| handle parity | C handle_test.c + Nirmal twin exit 42, exact handle values | both PASS | local run |
| deletion gate | caller search | scheduler.sh + volume.c callers remain, deleted 0 | grep in boundary doc |

## Gate results

Gates: parity PASS locally; QEMU/CI on exact PR head pending CI;
deletion BLOCKED (C callers remain); fetch-add/variable-CAS native
backend gap recorded in kernel/spinlock.nirmal header.

## Review and next action

Independent second-check + Codex/owner review of draft #566.
Next: C drivers one at a time, physical-memory surface,
encoder byte-proof for .s files. Not complete, no merge claim.
