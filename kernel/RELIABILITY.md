# Reliability — best of best, combined, proven

Owner direction (2026-12-12): every part best technology,
combined into one beast, no own limitation, reliability very
high. Reliability is measured, not asserted:

## Fuzzing validators (`fuzz_validators.c`)

2,000,000 iterations of random corruption against ACPI
RSDP/SDT/MADT validators and MMIO/DMA capability validators,
under AddressSanitizer + UBSan:

- **Bug found and fixed**: `rsdp_valid` with revision ≥ 2 and a
  corrupt length field read past the 36-byte structure (ASan
  stack-buffer-overflow). Fix: length must be exactly 36.
- After fix: accepted 198,885 / rejected 1,801,115,
  **bad-accept 0** (no broken-checksum table ever accepted),
  no sanitizer findings.
- Full smoke after fix: shell 176, acpi PASS, 48 boots PASS.

## Reliability stack already in the kernel

W^X identity map, NX everywhere, stack guard pages, typed
MMIO/DMA capabilities, two-step delete, negation guard,
clarification instead of guessing, bounded spin, lock ordering,
checksum-validated ACPI tables, double-free rejection,
overflow traps in generated code, 48-boot gate on every change.

## Rule

Every new validator or parser ships with a fuzz harness and a
bad-accept invariant. Speed work never removes a check without
a static proof replacing it (see CODEGEN-AUDIT.md); reliability
and speed rise together or not at all.
