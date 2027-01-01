# Kernel 100%: foreign 16 -> 0 (PR #566 final slice)

- Deleted the last 16 foreign kernel code files: asm 3
  (qemu_enforce/qemu_wire/qemu_pt_syscall .s), shell 8, Python 4,
  layout.ld. Kernel code: 97 Nirmal / 97 total excl. docs; foreign 0.
- Native shim writers (modes 35/36/37) in
  compiler/native/kernel-shims-x86-64.nirmal; enforce images
  byte-identical to GNU baseline; wire/pt QEMU exact serial.
- Driver commands kernel-smoke (32 boots), kernel-wire, kernel-pt,
  kernel-terminal, kernel-volume-init replace shell/Python harness.
  Gate extra unchanged at 51.
- Pure-kit CI kernel step now runs nirmal-self kernel-smoke.
- Draft only; owner review/merge. Exact-head CI recorded on PR #566.
