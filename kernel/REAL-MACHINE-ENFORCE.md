# Real-machine test package: page enforcement + block persistence

Status: **prepared, NOT run on physical hardware.** All evidence so far is
QEMU with a disposable IDE image (`kernel/smoke.sh --native-boot`, enforce
6/6 boots). Do not claim physical-device proof from this document.

## Exact hardware needed

- x86-64 PC with legacy BIOS boot (Multiboot v1 image, no UEFI shim yet),
  NX bit available (EFER.NXE), at least 64 MiB RAM.
- COM1 serial port (0x3f8) or a serial-to-USB adapter wired to COM1 header,
  plus a second computer to capture 115200 8N1 output. There is no display
  driver in this payload; serial is the only evidence channel.
- One **disposable** PATA/IDE disk (or IDE-to-CF/SD adapter) as primary
  master, at least 1 MiB, that may be fully overwritten. The payload speaks
  ATA PIO LBA28 on ports 0x1f0-0x1f7 only: no AHCI, NVMe, USB storage or
  SATA-native mode. A SATA disk behind an IDE-emulation BIOS mode may work
  but is unproven; record the exact controller mode if tried.
- Boot medium separate from the disposable disk (USB stick with a Multiboot
  loader such as GRUB, or PXE), so the test disk is never the boot disk.
- A way to cut power or reset between boots without touching the disk.

## Safety rules (mandatory)

1. Physically disconnect every disk that holds real data. Only the
   disposable disk stays attached.
2. Record the disposable disk model/serial/capacity from its label and from
   BIOS setup; confirm it is the only storage device BIOS lists.
3. Write the marker sector from a separate machine before first boot:
   sector 0 starts with `NIRMAL-ENFORCE-DISPOSABLE-v1\n`, sectors 1-4 zero.
   The payload refuses to write any image/disk without this marker, and
   never writes sector 0.
4. Never run this payload on the owner's machine or any live disk.

## Steps

1. Build on a clean host: pure-kit gate, then
   `bash kernel/smoke.sh --native-boot <gen2-kit> <out>` and confirm the
   QEMU enforce 6/6 boots pass first. Use `enforce-native.elf` from `<out>`.
2. Copy the ELF to the boot medium; boot it via the Multiboot loader with
   the disposable disk as primary IDE master.
3. Capture COM1 output for six consecutive boots, power-cycling (or hard
   reset) between boots, touching nothing else. Each boot must print, in
   order: `ENFORCE_BOOT`, `PAGE_A_PRIVATE_OK`, `PAGE_B_PRIVATE_OK`,
   `PAGE_A_INTACT_OK`, `PF_KERNEL_OK`, `PF_RO_OK`, `PF_NX_OK`,
   `PF_GUARD_OK`, `PF_REVOKE_OK`, then exactly one journal tail:
   boot 1 `PERSIST_GEN1_COMMITTED`; boot 2 `PERSIST_GEN2_INTERRUPTED`;
   boot 3 `PERSIST_RECOVERED_GEN1` + `PERSIST_GEN2_COMMITTED`;
   boot 4 `PERSIST_GEN2_CORRUPTED`;
   boot 5 `PERSIST_FALLBACK_GEN1` + `PERSIST_GEN3_COMMITTED`;
   boot 6 `PERSIST_GEN3_FINAL`; each ending `ENFORCE_OK`.
4. Any `ENFORCE_FAIL`, missing marker, triple fault or hang is a failure:
   stop, keep the disk untouched, and record the last marker printed.
5. After boot 6, image the disposable disk on a separate machine and
   archive the image hash plus all six serial logs.

## Evidence to record

Machine model, CPU, RAM, BIOS version/mode, disk model/serial/capacity,
controller mode, boot medium/loader, ELF SHA-256, six serial logs verbatim,
final disk image SHA-256, date, operator. A new append-only progress entry
under `docs/roadmap/progress/NIR-OS-02/` and `NIR-OS-06/` records the run;
TESTED is not COMPLETE and an independent reviewer decides completion.

## Known blockers before physical proof

- ATA PIO polling only; no IRQ, DMA, AHCI, NVMe, USB, or error-recovery
  beyond fail-closed timeout. Real disks with write cache rely on the
  FLUSH (0xe7) ordering used here; cache behaviour varies by device.
- No UEFI boot path, no ACPI/APIC, single CPU, no timer IRQ gate.
- Page enforcement proof covers two address spaces and one private page;
  no SMP TLB shootdown, no demand paging, no copy-on-write yet.
