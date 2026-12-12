# Syscall ABI v1 — versioned contract

Blueprint M-B step: a versioned syscall ABI so user programs can
detect what the kernel speaks instead of guessing. Current version
is **1**, returned by service 9 (`ABI_VERSION`) and shown in the
shell `info` line (`abi=1`).

## Calling convention

- Trap: `int $0x80` (vector 128), ring 3 only.
- `RAX` = service number, `RDI` = pointer or argument,
  `RSI` = length. Result returns in `RAX` as a signed value.
- Every user pointer and length is validated against the caller's
  own mapped frames before any copy; an invalid range is rejected,
  never partially copied. One process cannot name another's memory.

## Services (v1)

| Number | Name | Argument | Result |
| --- | --- | --- | --- |
| 1 | PRINT | ptr, len | 0 or negative error |
| 3 | QUIT | exit code in RDI (shell: 0) | does not return |
| 4 | LINE | buffer ptr, capacity | bytes read or negative |
| 5 | FILE_OP | request ptr (196 bytes), len | 0, byte count, or negative |
| 6 | CALCULATE | — | child result or negative |
| 7 | INFO | — | 0, prints kernel line |
| 8 | GREET | — | child result or negative |
| 9 | ABI_VERSION | — | 1 |

Number 2 was never assigned in v1 and stays reserved. Child
processes receive a reduced set (calculator: exit only; greeting:
PRINT/LINE/exit); calling outside the granted set returns `-38`.

## Errors

Negative results are errors. `-38` means unknown or ungranted
service. File-operation errors keep their existing negative codes
from `files.c`; shell-level codes `-22` (malformed) and `-23`
(unknown spelling, clarify) never cross the syscall boundary.

## Versioning rules

1. Service numbers are never reused or renumbered within a version.
2. New services take the next free number and bump the version only
   when semantics of an existing service change incompatibly.
3. A user program checks `ABI_VERSION` first; a kernel that does
   not know service 9 returns `-38`, which means pre-v1.
4. Struct layouts crossing the boundary (the 196-byte file request)
   are static-asserted in `shell.h`; changing one is an ABI change.
