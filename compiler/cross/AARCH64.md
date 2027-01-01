# AArch64 backend codegen slice (NIR-CODE-04, Android first)

Status: **first codegen slice. No Android/AArch64 support is claimed,
nothing is store-published, and NIR-CODE-04 is not complete.** The
frozen blueprint requires AArch64 Linux AAPCS64 + freestanding
little-endian support with ELF machine code, ABI differential with C,
atomics and trap tests in emulation, and a physical ARM64 board
before native support is declared. This slice is the codegen core
that work builds on; it removes PR #470's blocker 3 ("no AArch64
Nirmal backend yet") only at the encoder/codegen level.

Owner direction 2026-12-31: the whole repo, Android included, is to
be 100% Nirmal. The backend core, frontend, ELF writers and payload
driver are pure Nirmal; the Python reference harness was retired
after byte-identical parity proof (payload sha256 goldens pinned
in CI).

## What is here

| File | What it is |
|---|---|
| `compiler/native/aarch64.nirmal` | **Pure-Nirmal backend core**: instruction encoders (fail-closed, 0 = invalid), emit buffer with branch patching, shortest `movz/movn+movk` constant loading, AAPCS64 prologue/epilogue + frame-slot helpers, sample program builder. |
| `compiler/native/aarch64_test.nirmal` | Acceptance, exit 42 only if exact: encodings, rejects, sample word fold identical to the reference. |
| `compiler/native/aarch64_so.nirmal` | Pure-Nirmal ELF64 `ET_DYN` writer: no `DT_NEEDED` for `lib/arm64-v8a/`, SysV hash, relocations, `DT_SONAME`. |
| `compiler/cross/frontend_aarch64.nirmal` | Fail-closed Nirmal source frontend (i32/bool subset, fixed i32-array globals) + IR codegen; explicit ASCII export map. |
| `compiler/cross/frontend_aarch64_test.nirmal` | Golden word-count/fold tests captured from the retired Python reference on identical sources + fail-closed error cases; exit 42 only if exact. |
| `compiler/cross/payload_driver.nirmal` | Compiles the real mobile sources (`mobile.nirmal` + `hello.nirmal` + `shell.nirmal`) into `libnirmal_mobile.so` (53 exports + relocated callback table, 16 KiB pages, RW data/BSS page, no `DT_NEEDED`) + static acceptance execs, hex on stdout. Byte-identical to the retired Python builder (sha256 goldens in CI). |
| `mobile/android/payload/` | NativeActivity shell glue (no app logic) linking the payload `.so`, manifest, signed-test APK build script, separate gate table. |

## Model

Mirrors `compiler/native/x86-64.nirmal`: every value in a frame
slot, x9/x10 scratch operands, checked signed division traps
(`brk #1`) on a zero divisor. AAPCS64: arguments x0–x7, result x0,
x29 frame pointer, x30 link register, 16-byte stack alignment.
Slots are 64-bit; i32 parameters sign-extend on entry (`sxtw`), an
i32 result is the low half of x0. Shift counts use hardware mod-64
masking. Sample program: `square_add` (internal call),
`nirmal_aarch64_probe(n) = sum_{i=1..n} (i*i+1)`, `-1` if `n < 0`;
`nirmal_mobile_tap(taps, state)` increments only while resumed
(state 2, the `mobile/` contract); `main() = 42` iff `probe(4) = 34`.

## Proven (host side; see progress entry for exact numbers)

- Every encoder form matches clang 23.1.8's integrated AArch64
  assembler byte for byte (43 forms + branch forms).
- Pure-Nirmal core compiles with the pure kit and its acceptance
  test exits 42; its sample output is word-for-word identical to
  the reference codegen (98 words, rotate-xor fold 1144844932).
- Generated-code semantics verified by executing the emitted
  machine code in a reference interpreter: loop + internal call,
  i32 sign extension, lifecycle gate, arithmetic ops, division-by-
  zero trap, large-frame (>512 B) path.
- `.so` is ELF64 `ET_DYN`, `e_machine=183`, exports resolve through
  the SysV hash, no `DT_NEEDED`, 16 KiB `PT_LOAD` alignment,
  `R_AARCH64_RELATIVE` relocations for the callback table,
  deterministic bytes, and packages through
  `mobile/android/apk_pack.py` verify (16384-aligned stored libs,
  manifest/ELF/packaging errors explicit).

## Exact blockers / gaps (not hidden)

1. **No emulator or device run**: no `qemu-aarch64`, no
   `/dev/kvm`, `adb devices` empty on the build host. The payload
   APK builds/packages/debug-signs/verifies with the real SDK/NDK,
   and static `ET_EXEC` acceptance forms are built, but emulation
   + physical-board evidence is a NIR-CODE-04 exit criterion and
   remains open. Gates are listed separately in
   `mobile/android/payload/README.md`.
2. **No AAPCS64 differential against C yet**, no atomics, no
   float/SIMD, no stack arguments (>8 params rejected), no
   text/pointer/closure kinds, signed-division overflow
   (`INT64_MIN / -1`) not yet trapped.
3. **Frontend is a subset, not driver/emitter wiring**:
   `mobile.nirmal` compiles into the payload `.so` through
   `frontend_aarch64.nirmal` (fail-closed subset), so the C logic
   mirror is retired; but the backend does not yet consume emitter
   IR like `x86-64.nirmal` does, and the NativeActivity shell is
   still C glue (needs external-symbol support to port).
4. **No release signing/install**: debug-signed test APK only;
   release signing needs the owner-held keystore; no store
   publishing in this slice.

## Run

```sh
# pure-Nirmal acceptance (pure kit or repo driver):
nirmal build compiler/native/aarch64_test.nirmal \
    compiler/native/aarch64.nirmal --single-core -o /tmp/a64-test
/tmp/a64-test   # exit 42
nirmal build compiler/cross/frontend_aarch64_test.nirmal \
    compiler/cross/frontend_aarch64.nirmal \
    compiler/native/aarch64.nirmal --single-core -o /tmp/fe-test
/tmp/fe-test   # exit 42
# mobile payload (run from repo root; hex on stdout):
nirmal build compiler/cross/payload_driver.nirmal \
    compiler/native/aarch64_so.nirmal \
    compiler/cross/frontend_aarch64.nirmal \
    compiler/native/aarch64.nirmal --single-core -o /tmp/payload-driver
/tmp/payload-driver so | xxd -r -p > libnirmal_mobile.so
```

## Native static Linux images (NIR-CODE-04)

After emitting functions, call `static_elf(main_at, bss)` with a byte
offset to a no-argument entry returning the exit code and the number of
zero-initialized bytes. The caller must address text at 0x401000 and BSS
at the next 4096-byte boundary after text including the 12-byte exit stub.
The single-core writer snapshots up to 8189 instructions and returns a
byte length or -1. Read the result with `elf_byte(i)`. A failed call
invalidates the previous view. The sample checks header and payload
bytes against the retired Python reference goldens for both BSS layouts.

```sh
"$N" build compiler/native/aarch64_elf_test.nirmal compiler/native/aarch64.nirmal --single-core -o ./elf-test
./elf-test | xxd -r -p > probe
chmod u+x probe
qemu-aarch64 ./probe
echo "$?"  # 42
```

The test uses hex for transport over text stdout. This covers static
ET_EXEC only. Android shared library packaging, dynamic symbols, the full
Nirmal front end to ARM64 pipeline and physical-board validation are separate.
