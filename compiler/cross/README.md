# compiler/cross — PE / Mach-O reference prototype

Feasibility prototype for NIR-CODE-03/06/07. See
[docs/CROSS-PLATFORM-TARGETS.md](../../docs/CROSS-PLATFORM-TARGETS.md)
for the full audit, ABI facts, blockers and staged plan.

This is **not** the Nirmal compiler and these are **not**
Nirmal-compiled binaries. `pe_macho_prototype.py` (Python 3 stdlib
only) hand-assembles one fixed console sample (write a message, exit
0) into three containers so the exact format/ABI requirements are
pinned down in testable form before any backend work:

- `hello.exe` — Windows x86-64 PE32+ console, KERNEL32 imports
  (GetStdHandle / WriteFile / ExitProcess), Win64 shadow space.
  No `.reloc` section, so no ASLR claim.
- `hello-macos-x86_64`, `hello-macos-arm64` — Mach-O 64 with
  `LC_MAIN`, libSystem/dyld load commands and an ad-hoc SHA-256
  code signature (mandatory for ARM64 execution). Sample code uses
  raw BSD syscalls; a real backend must call libSystem via dyld
  binds instead.

Run:

```sh
python3 compiler/cross/pe_macho_prototype.py /tmp/nirmal-cross-bins
python3 -m unittest discover -s compiler/cross -p 'test_*.py' -v
file /tmp/nirmal-cross-bins/*
```

Proven: container structure, imports, entry points, code-signature
page hashes, byte-for-byte determinism, tamper detection (5 tests).
Not proven: execution on real Windows/macOS hosts, Nirmal-compiled
code in these containers, AArch64 codegen, dyld binds, `.reloc`/SEH/
TLS, window backend, distribution signing/notarization.
