# Full-compiler bootstrap proof (N1, 2026-12-13)

One command, fail-closed:

```sh
compiler/selfhost/bootstrap.sh compiler/target/release/nirmal
```

Chain: stage0 (Rust bridge) builds stage1 from
`compiler/selfhost/emitter.nirmal`; stage1 emits IR for its own
source; clang links stage2; stage2 emits IR; clang links stage3
from stage2's IR; stage3 emits IR. PASS only if every emit exits
42 and stage1/stage2/stage3 IR is byte-identical (fixed point —
stage0 is involved only in building stage1).

The self-hosted emitter uses literal LLVM result structs for checked
arithmetic intrinsics. LLVM 19 rejects a named result struct, so the
emitter uses the literal type in the intrinsic call and both field
extractions. The overflow flag still controls the trap. Set
`NIRMAL_CLANG=clang-19` to run the same proof with that backend.

Measured 2026-12-13 (shared VM, noisy):

- PASS bootstrap byte-identical (stage1 = stage2 = stage3)
- source 489,513 B, IR 1,365,308 B
- IR SHA-256 `6bde622a43f44b16af1b86c26ddb706d6f27b79afc6b07dde520e6e0ce49a565`
- stage1 217,920 B, stage2 225,632 B, stage3 225,632 B
- self-emit stage1 72 ms, stage2 78 ms, stage3 159 ms

Scope honesty: the self-hosted emitter is the compiler front end
+ IR emitter written in Nirmal; clang still links native code and
`host_io.c` is the host runtime shim. Differential stage0-vs-emitter
and conformance status live in `docs/SELF-HOSTING.md` and
`docs/CONFORMANCE.tsv` (127 covered / 4 partial / 4 deferred of
135 at last recount; partial = real-device MMIO, kernel lock/
emulator, negation native corpus; deferred = per-boli native
verification — no native-speaker claim without speakers).
Release remains experimental; publishing needs owner approval.
