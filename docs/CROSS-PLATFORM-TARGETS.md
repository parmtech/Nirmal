# Cross-platform targets: descriptor, PE and Mach-O writers

Status: **target descriptor + console container writers in pure
Nirmal, cross-built/structural evidence only.** Nothing in this
document claims a binary has run on Windows, macOS, an iOS
simulator, or an iOS device. Blueprint mapping: NIR-CODE-03
(target abstraction) is the dependency for NIR-CODE-06 (Windows
x64 PE/COFF) and, with NIR-CODE-04 (AArch64), NIR-CODE-07
(macOS ARM64 Mach-O; macOS x86-64 optional, separate evidence).
No milestone is complete.

Claim boundary (enforced in `compiler/native/target.nirmal`,
`target_support()`): 0 = native-verified (Linux x86-64 only),
1 = cross-built container with host structural checks, not run
on the target, 2 = descriptor-only, 3 = signing/device-gated
(iOS device). Raising a level needs a progress entry naming
the native host, emulator, or device that ran it.

## What existed at the feasibility audit (main `169f4ed`)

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

## Writers in tree now (pure Nirmal)

The earlier Python reference prototype was deleted in the
100%-Nirmal purge; its format/ABI facts are now implemented in
Nirmal itself:

- `compiler/native/target.nirmal` — shared descriptor for
  Linux x86-64, AArch64 Linux gnu/musl (Armbian), RISC-V64
  Linux, Windows x64, macOS ARM64/x86-64, iOS device and
  simulator (ARM64/x86-64): arch/OS/ABI/container/machine,
  page size, stack alignment, shadow space, entry kind,
  handle kind, path separator, signature need, evidence level,
  and explicit rejection reasons for unknown/mismatched/
  unimplemented/device-gated selections. No silent fallback
  to the host target.
- `compiler/native/pe.nirmal` — deterministic PE32+ console
  writer: KERNEL32 imports (GetStdHandle/WriteFile/
  ExitProcess), Win64 shadow-space startup, message + exit
  code inputs. No `.reloc` (no ASLR claim), no SEH/TLS/DLL
  export, no UTF-16 paths yet.
- `compiler/native/macho.nirmal` — Mach-O 64 writer for macOS
  ARM64/x86-64 and iOS device/simulator ids: `__PAGEZERO/
  __TEXT/__LINKEDIT`, `LC_MAIN`, exact `LC_BUILD_VERSION`
  platform, dyld/libSystem load commands, ad-hoc SHA-256
  code signature computed in Nirmal. Startup uses raw BSD
  syscalls; production must move to libSystem dyld binds.
  iOS device output is not installable without owner-held
  signing identity and provisioning.
- `compiler/native/riscv64.nirmal` — RV64I+M encoders
  (fail-closed) + static Linux ELF console writer
  (e_machine 243, LP64D flags, write/exit syscalls).
  Encodings match clang's riscv64 assembler; no emulator or
  physical RISC-V run yet. Atomics/float/privileged reject
  at the caller until those slices land.
- `compiler/native/aarch64_console.nirmal` — ARM64 Linux
  (Armbian/glibc and musl static shape) console image over
  the AArch64 encoders + `static_elf`. No qemu-aarch64 or
  board run yet.
- `lib/platform/platform_linux.nirmal` — first real platform
  backend (console/file) over hosted builtins, with explicit
  -2 unsupported / -3 invalid results (stderr, is-terminal,
  remove, window) instead of faked success.

Proven on the Linux build host: `target_test`,
`platform_linux_test` (native Linux run) and
`containers_test` exit 42; extracted PE/Mach-O images are
identified by `file`, disassembled by llvm-objdump (imports,
Win64 calls, ARM64/x86-64 startup, LC_BUILD_VERSION platform
ids), and every ad-hoc signature page hash verifies against
an independent SHA-256.

**Not proven (exact blockers):** execution on real Windows or
macOS (no such host here; Wine/QEMU-user would not be native
evidence anyway), iOS simulator/device run, full backend
codegen retargeted to Win64/Darwin ABI (writers emit the fixed
console startup, not arbitrary Nirmal programs), dyld
bind/rebase, `.reloc`/SEH/TLS, DLL import/export beyond the
console sample, debugger metadata, window backend,
signing/notarization for distribution.

## Staged plan (each stage its own draft PR)

1. Done in slices: target descriptor + rejection, PE/Mach-O
   console writers, Linux platform backend (this document).
2. Driver `--target` selection wired to the descriptor, then
   x86-64 codegen Win64 ABI switch + COFF object/link;
   native Windows host run (owner machine) as gate.
3. AArch64 codegen to Mach-O object/link with dyld binds;
   native Mac run as gate; iOS only with owner signing.
4. Platform runtime backends per OS (console → file → window)
   behind `lib/platform`, each with per-OS native tests.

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

## Update (NIR-CODE-06 slice, main `40c0adc` base)

Stage 2 has started in pure Nirmal: `compiler/native/windows-pe.nirmal`
is a deterministic PE32+ writer (console/GUI subsystem, KERNEL32
imports, W^X sections, no `DYNAMIC_BASE` until `.reloc` exists), a
COFF object writer for the Win64 console sample (REL32 relocations
against `__imp_*` externals), and a structural validator with
tamper-rejection tests. The sample writes one line via
`GetStdHandle`/`WriteFile` and exits 42. See
`compiler/native/WINDOWS-PE.md`. Still not proven: native Windows
execution (owner host gate), backend Win64 codegen, `.reloc`/SEH/TLS,
DLL export, debugger metadata. The Python prototype above remains
reference only; the Nirmal writer supersedes it for the PE target.

### Writer selection for integration

Use windows-pe.nirmal for PE/COFF and mach-o-arm64.nirmal for signed
ARM64 images. The separate pe.nirmal and macho.nirmal modules exercise
the shared target descriptor against console fixtures in containers_test.
Keep these fixtures separate from production driver selection. Passing
structure checks alone does not establish native OS support.
