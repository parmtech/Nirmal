# Cross-platform targets: Windows PE and macOS Mach-O feasibility

Status: **feasibility + reference prototype only.** Nothing in this
document claims Nirmal can build Windows or macOS binaries today.
Blueprint mapping: NIR-CODE-03 (target abstraction) is the dependency
for NIR-CODE-06 (Windows x64 PE/COFF) and, with NIR-CODE-04 (AArch64),
NIR-CODE-07 (macOS ARM64 Mach-O; macOS x86-64 optional, separate
evidence). This slice does not complete any of those milestones.

## What exists today (main `169f4ed`, read-only audit)

- `compiler/native/x86-64.nirmal` (~4,600 lines): x86-64 code generator
  consuming LLVM-IR-shaped text. Entry/exit is Linux-shaped: the
  freestanding entry moves the result to the exit-syscall argument and
  emits `mov eax,60; syscall` (Linux `exit`), with `ud2` if it returns.
  The hosted tail is `main(argc, argv)` calling `nirmal_entry`.
- `compiler/native/link-x86-64.nirmal` (~1,050 lines): merges
  Nirmal-written **ELF** objects, resolves direct calls, emits ELF
  segments (text/rodata/bss/kernel-data). `guest-elf.nirmal` validates
  one fixed ELF shape (ET_EXEC, x86-64, load at `0x800000`).
- `compiler/native/backend-linux.nirmal`, `driver-*-linux.nirmal`,
  `emitter-linux.nirmal`: the compiler's own file/console I/O is Linux
  fd-based (`native_open/read/write/close`, EINTR handling).
- `lib/std/std.nirmal`: hosted args/file/path/env/time/process over
  runtime builtins. There is **no window/GUI abstraction anywhere** in
  `lib/` and no AArch64 backend, PE writer, or Mach-O writer in tree.

Conclusion: the gap is not "add two file formats". It is four layers:
(1) target/ABI abstraction in codegen, (2) AArch64 codegen for macOS
ARM64, (3) PE/COFF and Mach-O object+link writers, (4) a platform
runtime (file/console/window) per OS. Each is separately reviewable.

## Target matrix and exact ABI facts

| Target | Container | Codegen | Calling convention | Entry | Imports |
|---|---|---|---|---|---|
| windows-x86_64 | PE32+ | existing x86-64, retargeted | Win64: RCX/RDX/R8/R9, 32-byte shadow space, stack args at `[rsp+0x20...]`, no red zone | image entry point, subsystem console(3)/GUI(2) | import directory → KERNEL32.dll etc. |
| macos-arm64 | Mach-O 64 | **new AArch64 backend (NIR-CODE-04)** | AAPCS64 + Darwin variations (variadic args on stack, `x18` reserved) | `LC_MAIN` file offset, dyld | `LC_LOAD_DYLIB` libSystem + dyld bind/rebase opcodes |
| macos-x86_64 | Mach-O 64 | existing x86-64, retargeted | SysV AMD64 (same registers as Linux) | `LC_MAIN` | same as arm64 |

Non-obvious blockers a backend must handle, none present today:

- **Windows**: no raw syscalls (unstable numbers) — everything goes
  through DLL imports; ASLR needs a `.reloc` base-relocation section
  (without it, do not set `DYNAMIC_BASE`); SEH unwind needs
  `.pdata`/`.xdata`; TLS needs a TLS directory + callbacks; paths are
  UTF-16 (`W` APIs) with `\` separators and drive letters; console
  code pages vs `WriteConsoleW`. DLL export is a separate directory.
- **macOS**: ARM64 binaries **must** carry at least an ad-hoc code
  signature (`LC_CODE_SIGNATURE`, SHA-256 CodeDirectory) or the kernel
  refuses to execute them; hardened-runtime/notarization is a further
  distribution gate (owner/Apple account decision, not code). Symbols
  get a leading `_`. Raw BSD syscalls work in the prototype but Apple
  does not guarantee the syscall ABI — production code must call
  libSystem through dyld binds. Page size is 16 KiB on ARM64, 4 KiB
  on x86-64. `__PAGEZERO`, `LC_BUILD_VERSION` (min OS), `LC_UUID`,
  and `MH_PIE` are expected by modern dyld.
- **Both**: the current Linux exit-syscall entry, ELF segment layout,
  and fd-based runtime cannot be reused as-is; trap/panic reporting,
  stack alignment at entry, and argument passing (Windows: command
  line string via `GetCommandLineW`; macOS: `LC_MAIN` argc/argv/envp/
  apple) all differ.

## Platform abstraction (file / console / window)

One narrow interface, three backends. Draft declarations are in
`lib/platform/platform.nirmal` (interface only, **not compiled or
wired into the compiler** — spellings proposed, owner review needed):

- Console: write bytes to stdout/stderr, read line, is-a-terminal.
  Windows: `GetStdHandle`+`WriteFile`/`WriteConsoleW`; macOS/Linux:
  `write(2)` on fd 1/2. UTF-8 at the Nirmal boundary; Windows backend
  converts to UTF-16 for console APIs.
- File: open/read/write/close/seek/size/remove/rename with explicit
  error codes (no exceptions). Windows: `CreateFileW` handles;
  macOS/Linux: fds. Path separator and case-sensitivity differences
  are documented per backend, never silently normalised.
- Window: create window, poll event (close/resize/key), present a
  pixel buffer. Windows: `CreateWindowExW` + message pump + GDI/D3D
  present; macOS: Cocoa `NSWindow` + `NSView` (Objective-C runtime
  calls from generated code — the hardest backend, needs objc_msgSend
  binding support); Linux: out of scope here. This layer is design
  only in this slice; no window code is prototyped.

## Reference prototype (what was actually built and proven)

`compiler/cross/pe_macho_prototype.py` (Python stdlib only, clearly
not the Nirmal compiler) hand-assembles one fixed sample — write
`Sat Sri Akal from Nirmal cross-target prototype\n`, exit 0 — into:

- `hello.exe`: PE32+ console x86-64, KERNEL32 imports
  (GetStdHandle/WriteFile/ExitProcess), Win64 shadow-space calls.
  No `.reloc`, so no ASLR claim.
- `hello-macos-x86_64` / `hello-macos-arm64`: Mach-O 64,
  `__PAGEZERO/__TEXT/__LINKEDIT`, `LC_MAIN`, libSystem + dyld load
  commands, ad-hoc SHA-256 code signature, BSD-syscall sample code.

Proven on this Linux host: 5/5 structural tests
(`compiler/cross/test_pe_macho_prototype.py`) covering headers,
imports, entry point, signature page hashes, determinism (identical
bytes on rebuild), and tamper detection; `file` identifies all three
formats; GNU `objdump` parses and disassembles the PE.

**Not proven (exact blockers):** execution on real Windows or macOS
(no such host in this environment; Wine/QEMU-user would not be native
evidence anyway), Nirmal-compiled code in any of these containers
(needs NIR-CODE-03 + backend work), AArch64 codegen (NIR-CODE-04),
dyld bind/rebase emission, `.reloc`/SEH/TLS, DLL import/export beyond
the sample, debugger metadata, window backend, signing/notarization
for distribution.

## Staged plan (each stage its own draft PR)

1. NIR-CODE-03: target descriptor (arch/OS/ABI/container) in the
   driver, unsupported-target rejection, reproducible object metadata.
2. PE writer in Nirmal reusing x86-64 codegen with Win64 ABI switch;
   console sample; native Windows host run (owner machine) as gate.
3. Mach-O writer (x86-64 first, reuses codegen) with ad-hoc signing;
   native Mac run as gate. ARM64 follows NIR-CODE-04 codegen.
4. Platform runtime backends (console → file → window) behind
   `lib/platform`, each with per-OS native tests.

## Update: pure-Nirmal Mach-O writer (NIR-CODE-07 slice)

`compiler/native/mach-o-arm64.nirmal` (module `ਮੈਕਓ`) now builds a
signed ARM64 `MH_EXECUTE` Mach-O 64 image in pure Nirmal from the
AArch64 emit buffer, superseding the Python reference prototype
for the Apple side. One writer serves macOS arm64 (platform 1),
iOS arm64 (platform 2) and iOS Simulator arm64 (platform 7) via
`LC_BUILD_VERSION`, with fail-closed target validation (macOS
min-OS floor 11, iOS/Simulator floor 12, SDK must not predate
min-OS). Layout: `__PAGEZERO`, `__TEXT` (`__text` at file offset
16384, r-x), `__LINKEDIT` (r--), `LC_MAIN` pointing at the Nirmal
main itself (its i32 return is the exit status; no raw BSD
syscalls), `LC_LOAD_DYLINKER`, `LC_LOAD_DYLIB` libSystem,
`LC_UUID` (deterministic), `LC_FUNCTION_STARTS`, `LC_DATA_IN_CODE`
and an ad-hoc SHA-256 `LC_CODE_SIGNATURE` (CodeDirectory v0x20400,
16 KiB hash pages; SHA-256 implemented in Nirmal in the same file).

Proven on this Linux host: the sample program (98 AArch64 words,
main returns 42) builds to a 33,004-byte image for both macOS
(min 11.0/SDK 14.0, sha256
`f71f5d9757c730580122612b3062c9b0072f453ab04be9ce20245a4d2e9d04af`)
and iOS (min 14.0/SDK 17.0, sha256
`515e9073e09a8b861a4cf6299373109de3d08aa8f17662c8beaa8a9a232b5f6a`);
rebuilds are byte-identical; `file` identifies both as
"Mach-O 64-bit arm64 executable"; 3/3 structural tests
(`compiler/native/mach_o_arm64_structural_test.nirmal`, pure
Nirmal, replacing the former Python checker; images also
hex-transported by `compiler/native/mach_o_arm64_test.nirmal`
for the pinned hashes above) verify headers, load
commands, segment permissions, entry offset, function-starts
ULEB128, signature page hashes and tamper detection. The
pure-kit CI workflow gains a step pinning both hashes.

**Not proven (exact blockers):** execution on a real Mac,
simulator or iPhone (no Apple host here — this remains the
NIR-CODE-07 exit gate); dyld bind/rebase and chained fixups, so
generated code cannot call libSystem yet (self-contained code
only); MH_OBJECT/static-archive output for embedding; an iOS app
bundle with Info.plist/entitlements and owner-held signing
identity (ad-hoc signing does not install on iOS devices);
Developer ID signing/notarization for macOS distribution;
debugger metadata (dSYM). Windows PE remains as described above.
