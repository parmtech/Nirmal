# C / Shell / Assembly / Zig / linker-script boundary inventory

> Historical snapshot only. PR #488 has since merged. The pure Android
> sample and the separate mixed-language Muse payload are described in
> mobile/android/native and mobile/android/payload respectively.

Conversion D, base `main` `48bd34b155fcd55ecf35e5dcb024cb0195d27977`
(verified via Parmtech GitHub Remote, 2026-12-31). Context: PR #488
(open draft, delete old Rust/C/Python system), PR #493 (merged,
seed-ancestry inventory + fail-closed pure-rebuild proof), PR #494
(merged, `nirmal-self rebuild|bootstrap` driver equivalents of the
shell rebuild scripts). This document deletes nothing and converts
nothing by itself; it is the exact map of what remains in these five
languages, which parts are production, which are proof/comparator
only, and where the unavoidable machine/firmware/ABI boundary sits.
Each conversion slice below still needs its own tested draft PR and
owner merge.

## Measured inventory at 48bd34b

799 blobs in tree. By extension: `.nirmal` 268, `.md` 246, `.c` 83,
`.py` 49, `.rs` 33, `.sh` 22, `.h` 18, `.zig` 12, `.s`/`.S` 12,
`.ld` 4, plus data/docs/config. The five languages in scope total
152 files (83 C + 18 headers + 22 shell + 12 asm + 12 Zig + 4 linker
scripts + 1 `.ll.in` template). Split by role (path-based:
`benchmarks/`, `bench*`, `*_test.c`, `*/tests/` = proof/test):

| Lang | Production/other | Bench/comparator | Test |
|---|---|---|---|
| C (83) | 22 | 43 | 18 |
| Headers (18) | 18 | 0 | 0 |
| Shell (22) | 19 | 1 | 2 |
| Asm (12) | 12 | 0 | 0 |
| Zig (12) | 0 | 12 | 0 |
| Linker (4) | 4 | 0 | 0 |

## Zig: no production path (12/12 comparator)

All 12 Zig files are C-faster proof baselines, not product code:
`benchmarks/src/{array,branch,call,divmod,float,workload}.zig`,
`benchmarks/dreamer/{chains,jobs,rules}.zig`,
`kernel/{bench_zig,bench_frames_zig,bench_frames_1ns}.zig`.
Deleting them would delete the comparison evidence for the
"C-faster" claim, not convert anything. Boundary: keep as
comparator, or retire only with an owner decision that the
benchmark proof is no longer needed. Same logic covers the 43
bench C files and `lib/freestanding/gdt_bench.c` (a Nirmal
`gdt_bench.nirmal` already exists beside it).

## Linker scripts: 4, all machine-layout boundary

- `kernel/layout.ld` — Multiboot kernel image at 1 MiB, W^X PT_LOAD
  split, `nirmal_start/nirmal_end/bss_*` symbols consumed by
  `kernel/start.s`, ASSERT bootstrap mappings ≤ 2 MiB.
- `kernel/shell.ld`, `kernel/user.ld` — shell/user image layouts.
- `compiler/dreamer/x86_64-linux.ld` — dreamer experiment layout.

These are not logic; they are the ELF section-placement contract
with firmware/bootloader and with the asm entry stubs. The native
kit already has a Nirmal linker (`compiler/native/link-x86-64.nirmal`)
for kit executables, but it does not yet emit Multiboot kernel
images with these symbols/ASSERTs. Conversion = teach
`link-x86-64.nirmal` (or `guest-elf.nirmal`) a kernel-image mode and
prove byte/layout equivalence in QEMU; until then the `.ld` files
are an unavoidable boundary, not laziness.

## Assembly: 12 files, three distinct boundaries

1. **Firmware entry (unavoidable until backend emits it):**
   `kernel/start.s` — Multiboot v1 header, 32→64-bit transition,
   page tables, CR0/CR3/CR4/EFER, GDT, stack, COM1 init. No
   high-level language runs before this; conversion means the
   Nirmal backend emitting these exact bytes (precedent:
   `compiler/native/kernel-shims-x86-64.nirmal` already emits
   interrupt/switch machine code from Nirmal), then QEMU boot proof.
2. **CPU-state ABI stubs:** `kernel/switch.s`, `kernel/timer.s`,
   `kernel/ap.s` (SMP AP trampoline), `kernel/rings.s`,
   `kernel/user.s`, `kernel/window.s`, `kernel/shell.s` (169 B:
   `cld; call shell_main; ud2`), `kernel/calc.s` (entry + `int 0x80`
   exit). Small and mechanical; `shell.s`/`calc.s` are the cheapest
   first slice for backend-emitted entry stubs.
3. **QEMU harness:** `kernel/qemu_wire.s`,
   `kernel/qemu_pt_syscall.s` (test harness with `.nirmal` mirrors
   already present). The hosted runtime assembly
   (`compiler/native/hosted-runtime.S`, 35,096 B) was retired
   after byte-identical parity proof against
   `hosted-runtime.nirmal` (6,306 B, 45 relocations, 28 offsets).

## C production: 22 files, four groups

1. **Seed/host shims (PR #493 map):** `compiler/src/host_io.c` +
   `utf8.h`, `compiler/selfhost/driver_posix.c`. Pure rebuild path
   uses neither; deletion gated on hosted-surface parity
   (net/time/random/process/stdio) + frozen seed + diverse
   double-compiling. See `docs/SEED-ANCESTRY.md`.
2. **Kernel prototype:** `kernel/{ap,app_io,console,files,guest,
   loader,map,memory,migrate,process,rings,shell,smp,tasks,volume}.c`
   + 16 kernel headers (`acpi,context,files,guest,handle,lapic,
   loader,map,mmio,queues,ring,rings,shell,spinlock,volume,
   volume_poll`). Several already have `.nirmal` mirrors
   (`app_io, loader, map, shell, queues, volume_image, handle_table,
   scheduler, timer, user, boot, frames, ipc_endpoint`); the C side
   is the host-testable prototype. Retirement is NIR-OS-12's slice:
   per-module differential parity, then delete C+header together.
   `kernel/fuzz_validators.c` is test support.
3. **Android ABI boundary:** converted and deleted
   (PR #574 cont. 2-3): `native_activity.c`,
   `payload_shell.c`, `sample/{hello_native.c,hello_core.h,
   hello_core_test.c}` gone; `arm64_activity.nirmal` emits
   `libnirmal_shell.so` forwarding to `libnirmal_mobile.so`,
   hello logic twin + build_driver gated in pure-kit,
   emulator run proven, real-phone proof still owed.
4. **Dreamer experiment:** `compiler/dreamer/linux-host.c` +
   `linux-primitives.ll.in`. Experiment, not production path;
   retire-or-port is an owner decision (PR #488 deletes it).

## Shell production: 19 files, mostly already equivalent

- **Converted by PR #494 (equivalents exist, shell not yet deleted):**
  `rebuild-native-driver.sh`, `rebuild-native-emitter.sh`,
  `rebuild-native-tools.sh`, `native-tool-ir.sh`,
  `bootstrap.sh --from-emitter` → `nirmal-self rebuild|bootstrap`.
  Deletion is now an owner decision, not a conversion task.
- **Seed creation (no equivalent yet):** `bootstrap.sh` stage0 mode
  (Rust stage0 + clang links `host_io.c`) and `build-self-driver.sh`
  (clang links driver/host-io/driver-posix, builds backend+linker
  seeds). These are the bootstrap-from-scratch recipe; they become
  deletable only after a frozen, hashed seed kit is published
  (PR #493 plan step 1). `verify-pure-rebuild.sh` is the fail-closed
  proof harness — converting the proof harness itself to the thing
  it proves would weaken it; keep or port last.
- **Not converted, feasible:** `compiler/selfhost/emit-cache.sh`
  (928 B: sha256 cache key over emitter+source, hit/miss, emitter
  exit-42 contract). Needs SHA-256 + process spawn + env in the
  hosted Nirmal surface; smallest clean shell→Nirmal slice.
- **Kernel QEMU harness:** `kernel/{console,memory,migrate,
  qemu_pt_syscall,qemu_wire,scheduler,smoke,user}.sh` — build/boot/
  assert scripts around QEMU. Convertible to a Nirmal test driver
  once process-spawn + file IO parity lands; they are harness, not
  shipped product.
- **Android packaging:** `build_sample.sh`,
  `payload/build_payload_apk.sh`, `sample/build_signed_test.sh`
  deleted (PR #574 cont. 2-3); `build_driver.nirmal`
  plan/check-env/run-tool + `android-emulator.yml`
  zipalign/apksigner glue remain, SDK signing boundary
  unchanged (apksigner + owner keystore).
- `compiler/dreamer/build.sh` — experiment, see above.

## Ordered conversion queue (each: tested draft PR, owner merges)

1. Owner decision: delete PR #494-converted shell scripts (5 paths)
   or keep as reference. Zero conversion work.
2. `emit-cache.sh` → Nirmal (needs hosted SHA-256/spawn/env parity
   proof vs shell version, hit+miss+failure cases).
3. `kernel/shell.s` + `kernel/calc.s` entry stubs → backend-emitted
   bytes from Nirmal, QEMU/exit-code proof.
4. Kernel-image mode in `link-x86-64.nirmal` replacing
   `layout.ld`/`shell.ld`/`user.ld`, layout-equivalence + QEMU proof.
5. `start.s`/`switch.s`/`timer.s`/`ap.s` emitted from Nirmal
   (kernel-shims precedent), boot/SMP QEMU proof.
6. Kernel C prototype retirement per module (NIR-OS-12) where
   `.nirmal` mirrors exist; headers die with their C.
7. Hosted-surface parity → delete `host_io.c`/`utf8.h`/
   `driver_posix.c` + seed shell (PR #493 plan).
8. AArch64 backend → Android C/shell boundary.
9. Bench/comparator C/Zig: keep while C-faster proof is required;
   retire only by owner decision. Not conversion work.

## Honest limits

Inventory is tree/API-measured at 48bd34b; role split is path-based
(`fuzz_validators.c` and `qemu_*.s/.sh` are harness despite
"production/other" bucket). No file was deleted, no code converted,
and no build/boot test was run for this document — it is the map
that makes each numbered slice above independently testable.
Linux x86-64 is the only proven native target; Android/AArch64 and
Windows/Mac boundaries above are stated, not solved.
