# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-12
- Event: TESTED
- UTC date/time: 2026-12-31T15:39:01Z
- Worker and role: Donna conversion worker
- Unique attempt/event ID: 16e97ae9
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: kernel/files.c (+ files.h + utf8.h)
  16-slot file store converted to kernel/files_store.nirmal with
  identical inputs/outputs/errors; old C kept.
- Dependencies and evidence paths: kernel/files_store_test.nirmal,
  gate extra 10 -> 11
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: draft PR head (see PR)
- Branch / PR: muse/convert-files-aarch64so-nirmal (draft)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86-64, pure kit rebuilt from base
  (gen1 = gen2 byte-identical), host cc for C goldens only
- Approval references (only when required): owner conversion
  direction; draft only, owner merges

## Changes and evidence

Goldens computed by compiling the C original on the host and
running the same operation sequence: bad pid/op, create/write/
read, directory errors, other-owner, missing, orphan, invalid
paths (dot, dotdot, edge space, empty component), Punjabi text
round-trip, delete-nonempty, list ordinals, move/copy subtree,
move-below-self, invalid UTF-8 bytes, save image weighted sum
10075687 with 100 nonzero bytes, load round-trip, corrupt owner,
duplicate slot and bad text length loads rejected with state
intact, zero image, fill all 16 slots, copy-full -28, move-full
success, final weighted sum 5831682.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Logic parity | files_store_test exit 42 | exit 42 | local gen2 kit build+run |
| Gate | pure_kit_gate PASS extra 11 | PASS, gate test exit 42 | local gen2 kit |

## Gate results

Deletion BLOCKED: the kernel still links files.c; the C file is
deleted only when the Nirmal kernel payload carries this module
and consumers are parity-proven. TESTED is not COMPLETE.

## Review and next action

Independent review of the draft PR. Next conversion slices are
recorded in the PR body inventory.
