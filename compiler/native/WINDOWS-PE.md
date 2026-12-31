# Windows x64 PE/COFF writer (NIR-CODE-06 slice)

Status: **writer + console sample + structural validation, in pure
Nirmal.** This is one bounded slice of NIR-CODE-06 (depends on
NIR-CODE-03); it does not complete the milestone and does not claim
Windows support. Native Windows execution is the owner's host gate
and has not happened yet.

## What exists

| File | Role |
|---|---|
| `compiler/native/windows-pe.nirmal` | PE32+ image writer, COFF object writer, structural validator, Win64 console sample builder. Module `ਵਿੰਡੋਜ਼ਪੀਈ`, spellings proposed. |
| `compiler/native/windows_pe_test.nirmal` | Acceptance, exit 42 only if exact: sample bytes/displacements, validator, tamper rejection, fail-closed rejects, COFF layout/relocations/symbols, deterministic rebuild folds. |
| `compiler/native/windows_pe_image_test.nirmal` | Hex dump of the emitted PE (no argument) or COFF object (one argument), same pattern as `aarch64_elf_test`. |

Run on a Linux x86-64 host with the pure kit:

```sh
nirmal build compiler/native/windows_pe_test.nirmal \
    compiler/native/windows-pe.nirmal --single-core -o /tmp/pe-test
/tmp/pe-test            # exit 42
nirmal build compiler/native/windows_pe_image_test.nirmal \
    compiler/native/windows-pe.nirmal --single-core -o /tmp/pe-img
/tmp/pe-img | xxd -r -p > hello.exe
/tmp/pe-img coff | xxd -r -p > hello.obj
```

## PE32+ image layout (deterministic)

- DOS header (`MZ`, `e_lfanew=128`, no DOS stub program), PE
  signature, COFF header: machine `0x8664`, 2 sections, timestamp 0.
- Optional header PE32+ (`0x20B`): image base `0x140000000`,
  section alignment `0x1000`, file alignment `0x200`, subsystem
  console (3) or GUI (2), `NX_COMPAT | TERMINAL_SERVER_AWARE`.
  `DYNAMIC_BASE` is deliberately **not** set: there is no `.reloc`
  section yet, so no ASLR claim is made.
- `.text` RVA `0x1000` (code, execute, read — never writable),
  `.rdata` RVA `0x2000` (initialized data, read — never executable).
- Import directory in `.rdata`: one `KERNEL32.dll` descriptor,
  ILT and IAT with `GetStdHandle`, `WriteFile`, `ExitProcess`,
  plus the sample message. IAT data directory is populated.
- Caller-emitted code bytes (up to 4096) go in `.text`; the entry
  offset and subsystem are validated, everything else rejects
  fail-closed with no image left behind. Rebuilds are
  byte-identical (zero timestamp/checksum).

## Console sample and Win64 ABI

`build_console_sample()` emits 63 bytes: `sub rsp,0x38` (32-byte
shadow space, fifth argument slot at `[rsp+0x20]`, bytes-written
DWORD at `[rsp+0x28]`, stack 16-aligned at every call, no red
zone), `GetStdHandle(-11)`, `WriteFile` of
`Sat Sri Akal from Nirmal Windows PE\r\n` through RCX/RDX/R8/R9,
then `ExitProcess(42)`. All calls go through the IAT
(`call qword ptr [rip+disp32]`); no raw syscalls. Exit code 42 is
the native-run proof value, matching the other target samples.

## COFF object

`write_coff(entry)` emits a 487-byte AMD64 COFF object for exactly
the console sample (any manual `emit_byte` invalidates the sample
and the writer rejects): `.text` with four `IMAGE_REL_AMD64_REL32`
relocations (three `__imp_*` calls, one message `lea`, stored
addends patched to the `-4` REL32 convention), `.rdata` with the
message, nine symbols (`nirmal_entry` external function,
`nirmal_message`, three undefined `__imp_*` externals, section
symbols with aux records), and a string table for long names. A
real Windows linker consumes it; see the progress entry for the
`lld-link` evidence. This is the path by which Nirmal code can
later link against Windows import libraries.

## Validator

`validate_pe()` re-parses the emitted image from bytes and returns
0 only if signature, COFF header, optional header, section
layout/entry bounds, W^X section flags, import descriptor, import
names, and ILT/IAT agreement all hold. Distinct nonzero codes per
failure class; the acceptance test tampers each class and requires
rejection.

## Not in this slice (NIR-CODE-06 remainder)

- Native Windows host run (owner machine): run `hello.exe`, expect
  the message and exit code 42. **This is the next gate.**
- x86-64 backend targeting Win64 (today the code buffer is
  caller-emitted bytes; the backend still emits the Linux
  exit-syscall entry).
- `.reloc` base relocations + `DYNAMIC_BASE`/ASLR, `.pdata`/`.xdata`
  SEH unwind (debugger stack metadata), TLS directory/callbacks.
- DLL export directory, delay imports, resources/manifest,
  debug directory/CodeView.
- Windows path/process/console runtime behind `lib/platform`
  (UTF-16 `W` APIs, command line via `GetCommandLineW`).
- General COFF emission from arbitrary code (relocation recording
  in the backend), import-library generation.
