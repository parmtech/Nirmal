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
be 100% Nirmal. So the backend core is pure Nirmal; Python here is
used for the experimental Android payload build and tests, to be retired as the container writer
and driver integration are ported.

## What is here

| File | What it is |
|---|---|
| `compiler/native/aarch64.nirmal` | **Pure-Nirmal backend core**: instruction encoders (fail-closed, 0 = invalid), emit buffer with branch patching, shortest `movz/movn+movk` constant loading, AAPCS64 prologue/epilogue + frame-slot helpers, sample program builder. |
| `compiler/native/aarch64_test.nirmal` | Acceptance, exit 42 only if exact: encodings, rejects, sample word fold identical to the reference. |
| `compiler/cross/aarch64_codegen.py` | Reference codegen (small typed integer IR → AArch64) + ELF64 writers: `ET_DYN` `.so` with no `DT_NEEDED` for `lib/arm64-v8a/`, and static `ET_EXEC` with raw `svc` exit for emulator runs. Test harness until ported to Nirmal. |
| `compiler/cross/test_aarch64_codegen.py` | 14 tests: clang-assembler encoding differential, generated-code semantics interpreter, ELF/symbol/hash structure, determinism, APK packaging integration. |
| `compiler/cross/nirmal_frontend.py` | Fail-closed Nirmal source frontend (i32/bool subset, fixed i32-array globals) lowering actual `.nirmal` files to the codegen IR; explicit ASCII export map. |
| `compiler/cross/build_mobile_payload.py` + `test_mobile_payload.py` | Compiles the real mobile sources (`mobile.nirmal` + `hello.nirmal` + `shell.nirmal`) into `libnirmal_mobile.so` (53 exports + relocated callback table, 16 KiB pages, RW data/BSS page, no `DT_NEEDED`) + static acceptance execs; tests incl. interpreter execution of `mobile_test`/`hello_mobile`/`android_test` mains = 42 and source-mutation → APK-byte proof. |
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
3. **Frontend is a prototype, not driver/emitter wiring**:
   `mobile.nirmal` now compiles into the payload `.so` through
   `nirmal_frontend.py` (fail-closed subset), so the C logic mirror
   is retired; but the backend does not yet consume emitter IR
   like `x86-64.nirmal` does, the ELF writer and frontend are
   still Python reference code, and the NativeActivity shell is
   still C glue (needs external-symbol support to port). Porting
   all three to pure Nirmal is the next slice.
4. **No release signing/install**: debug-signed test APK only;
   release signing needs the owner-held keystore; no store
   publishing in this slice.

## Run

```sh
python3 compiler/cross/aarch64_codegen.py /tmp/nirmal-aarch64-out
python3 -m unittest discover -s compiler/cross -p 'test_*.py' -v
# pure-Nirmal acceptance (pure kit or repo driver):
nirmal build compiler/native/aarch64_test.nirmal \
    compiler/native/aarch64.nirmal --single-core -o /tmp/a64-test
/tmp/a64-test   # exit 42
```

## Native static Linux images (NIR-CODE-04)

After emitting functions, call `static_elf(main_at, bss)` with a byte
offset to a no-argument entry returning the exit code and the number of
zero-initialized bytes. The caller must address text at 0x401000 and BSS
at the next 4096-byte boundary after text including the 12-byte exit stub.
The single-core writer snapshots up to 8189 instructions and returns a
byte length or -1. Read the result with `elf_byte(i)`. A failed call
invalidates the previous view. The sample checks header and payload
bytes against the original Python reference for both BSS layouts.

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
