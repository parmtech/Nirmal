# OS slice: page tables, syscall ABI, device registers

Pure, allocation-free Nirmal libraries for the OS milestones.
Each file computes and validates register/entry values in
plain cells; none of them touches MMIO, a port, CR3, or a
trap instruction. Platform/kernel wiring (copying a table
into a frame, OR-ing NX bit 63, TLB shootdown, `int 0x80`,
device register writes through a typed MMIO capability as in
`kernel/mmio.h`) stays with the kernel and is **not** claimed
here. No hardware, QEMU-device, or real-device MMIO claim is
made for any file below; STATUS.md remains the truth.

| File | Milestone slice | What it proves in its exit-42 test |
|---|---|---|
| `pagetable.nirmal` | NIR-OS-02 | x86-64 PTE encode/decode, canonical 4-level indices, reserved-bit rejection, W^X (writable ⇒ NX), PS 2 MiB alignment, no overwrite of a live entry, access decisions |
| `syscall_abi.nirmal` | NIR-OS-04 | `kernel/SYSCALL-ABI.md` v1 service set (2 reserved), shell/calculator/greeting grant masks, `-38` unknown/ungranted, `-22` malformed, user-pointer range below 2^47, 196-byte FILE_OP shape, ABI handshake |
| `uart16550.nirmal` | NIR-OS-05 | 16550 divisor/baud-error (refuses >2.5%), LCR/FCR/IER/MCR encodings, LSR decode, ordered 8-step init sequence |
| `gpio.nirmal` | NIR-OS-05 | 2×32-pin direction/latch/input model, all-or-nothing masked writes, pull packing, interrupt modes |
| `i2c.nirmal` | NIR-OS-05 | reserved 7-bit address refusal, SCL half-period divider + error, command/address words, transfer-plan steps, status decode |
| `spi.nirmal` | NIR-OS-05 | mode CPOL/CPHA, power-of-two prescaler choice under a clock ceiling, frame mask, control-word encode/decode, single-CS rule, status decode |

Conventions follow `percpu.nirmal`: fixed storage, explicit
`ਝੂਠ`/`-1`/`0` on invalid input, never a guessed value, no
partial writes, caller serializes (plain cells, not atomics).
Spellings are PROPOSED.

Tests are wired into `compiler/tests/native.rs`
(`os_slice_exit_42`): each `*_test.nirmal` plus its library
is built with the stage0 compiler at `-O0` and `-O2` and must
exit exactly 42. That is hosted proof of the pure logic only;
it is not a boot, device, or paging proof.
