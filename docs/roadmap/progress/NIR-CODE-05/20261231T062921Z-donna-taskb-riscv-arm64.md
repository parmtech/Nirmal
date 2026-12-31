# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-05 (also NIR-CODE-04 ARM64 Linux slice)
- Event: TESTED
- UTC date/time: 20261231T062921Z
- Worker and role: Donna (Task B platform/compiler targets)
- Unique attempt/event ID: taskb-riscv-arm64-20261231T062921Z
- Prior/superseded/reopened event paths: stacked on muse/nir-code-06-07-pe-macho
- Scope / acceptance slice: RV64I+M encoders + static Linux ELF console writer; ARM64 Linux/Armbian console image over existing AArch64 encoders; descriptor support update. Not atomics/float/privileged, not emulator/board runs.
- Dependencies and evidence paths: compiler/native/riscv64.nirmal, riscv64_test.nirmal, aarch64_console.nirmal, aarch64_console_test.nirmal, target descriptor update, docs/CROSS-PLATFORM-TARGETS.md
- Base SHA: 40c0adcd44360455f6c453a722b7f4b775ae3fa7 plus stacked branches
- Tested exact SHA: stacked branch head (SHA in PR)
- Branch / PR: muse/nir-code-05-04-riscv-arm64 (draft PR stacked on muse/nir-code-06-07-pe-macho)
- Integrated main SHA (required for COMPLETE): n/a
- Test environment: Linux x86-64 host, seed pure kit 48bd34b, clang 23.1.8 riscv64 assembler differential, llvm-objdump-23; NO qemu-riscv64/qemu-aarch64 on host, no board/device run
- Approval references: owner Task B assignment 2026-12-31

## Changes and evidence

RISC-V: R/I/shift/load/store/branch/jal/jalr/U encoders,
fail-closed (0 = illegal), emit buffer, static ET_EXEC
(e_machine 243, LP64D e_flags) console image, Linux
write(64)/exit(93) syscalls. ARM64: console image via
aarch64.nirmal encoders + static_elf (ET_EXEC 183, static,
same shape for Armbian/glibc and musl). Common program with
varied message/exit; oversize/bad exit/NUL (ARM64) reject -1.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Encoder exactness | riscv64_test exit 42; constants from clang --target=riscv64-linux-gnu -march=rv64imafd | exit 42 | assembler differential 15 forms |
| RISC-V ELF structure | file + llvm-objdump -d | ELF RISC-V double-float static; li a0/a7, auipc msg, ecall write/exit | sha256 f2a04c5805c2b447bdac51a130c299df89a29b64ec8a37180f45174b00291d62 (4157B) |
| ARM64 console | aarch64_console_test exit 42; file/objdump | ELF ARM aarch64 static; mov x0/x2/x8, svc, ret to exit stub | sha256 738568f6d33c1ad1179287710197ba1a6ea5e3e6db635f282649f7a777248eef (4168B) |
| Descriptor | target_test exit 42, riscv/musl support 1 | exit 42 | seed-kit run |
| Regression | aarch64_test (base) exit 42 | exit 42 | unchanged base files |

## Gate results

BLOCKED/open: qemu-riscv64 + qemu-aarch64 emulator runs
(not installed on host), physical RISC-V/ARM64 board
(Armbian) run, AAPCS64/LP64D C ABI differential, atomics,
float/SIMD, trap tests, full frontend-to-backend wiring.
No merge/release/spending. Android files untouched.

## Review and next action

Owner review; merge stacked order 03 -> 06/07 -> 05/04.
Emulator/board evidence is the next gate before any native
support claim for RISC-V/ARM64.
