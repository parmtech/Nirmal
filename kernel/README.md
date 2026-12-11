# Freestanding x86-64 boot and trap probes

Run from the repository root on Linux with the Rust compiler, Clang 18,
GNU binutils, GNU coreutils and `qemu-system-x86_64` installed.

```sh
cargo build --release --offline --manifest-path compiler/Cargo.toml
NIRMAL_CLANG=clang-18 NIRMALC="$PWD/compiler/target/release/nirmal" bash kernel/smoke.sh
```

## Boot contract

QEMU's Multiboot v1 loader enters `_start` in 32-bit protected mode. The
wrapper in `start.s` checks the magic in EAX, clears BSS and identity maps
the low 2 MiB with one writable large page. It installs a GDT, enables
long mode and aligns the 32 KiB stack to 16 bytes before each SysV AMD64
call. The linker places the image at 1 MiB and enforces the mapping limit.
The final ELF32 container lets the loader find the 32-bit entry. All
relocations, including those for the 64-bit Nirmal code, are resolved
before conversion.

The smoke test uses one emulated CPU, 64 MiB RAM and the PC machine under
TCG. Interrupts stay masked. This experiment assumes a known CPU and
memory map. It does not consume a firmware memory map, enable page
protections, implement UEFI or provide a deployable OS.

## Test oracle

- In `boot.nirmal`, `ਮੁੱਖ` sums 1 through 5 and checks the final byte.
  The exported `nirmal_entry()` returns the byte count in EAX. The shim
  passes each index in EDI to `ਸੁਨੇਹਾ`, currently exported by source
  order as `nirmal_fn_0`. This provisional ABI requires that function to
  stay first. COM1 transmits the low byte of each validated result.
  Two independent boots must each return status 33 and produce exactly
  `NIRMAL_BOOT_OK` followed by LF.
- In `trap.nirmal`, signed addition overflows. Only this image installs
  an invalid-opcode gate. The handler verifies that the faulting RIP is
  in generated code and the instruction is UD2. It terminates with
  status 35 and no serial output. A normal return is a failure.
- QEMU's ISA debug-exit device maps a 32-bit write of `v` to process
  status `2*v+1`. Explicit guest failure returns 65. Each boot has a
  15-second timeout. A timeout, reset or missing emulator fails the run.

`kernel/build/` contains the ELF images, SHA-256 checksums, symbol and
section reports, generated object disassembly, serial logs, stderr and
status log. Run `(cd kernel/build && sha256sum -c SHA256SUMS)` to
verify the images against the recorded hashes.
