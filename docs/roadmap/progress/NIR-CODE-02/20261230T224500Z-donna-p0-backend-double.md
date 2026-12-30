# Progress event

- Blueprint: v1 (not modified)
- Milestone ID: NIR-CODE-02
- Event: TESTED
- UTC date/time: 2026-12-30T22:45:00Z
- Worker and role: Donna, P0 pure compiler failures worker
- Unique attempt/event ID: donna-p0-backend-double-20261230
- Scope / acceptance slice: PR #488 pure-kit failures (43/51); fix root cause, separate draft PR, owner merges, no merge/delete old system.
- Base SHA: 91d1650 (main, parmtech/Nirmal)
- Branch / PR: donna/p0-backend-double / draft PR (link in PR body)
- Test environment: Linux x86-64 VM, pure kit rebuild from seed, no Rust/C/Clang in rebuild

## Changes and evidence

Root cause: pure native backend had no float/double function parameter/return ABI and no double/float storage globals, so lib/quantum (and part of lib/alloc) failed with 'native backend does not support this IR'. Fix: internal ABI passes double bits in integer register/stack word (param kind 3, result kind 6), public/helper double defines, call/ret double, double/float storage globals + GEP + load/store through storage pointers, spill-before-operand-load for pending XMM slot.

Proof: with quantum emitter slice, quantum_test exit 42; double param/return and storage probes exit 42. Combined pure-kit proof (all five P0 slices together): rebuild gen1 from seed, gen2 from gen1, gen3 from gen2; gen2==gen3 byte-identical all 4 tools (nirmal-emitter 92676980, nirmal-link 691ec531, nirmal-native b41b19c9, nirmal-self f21d394b). Library suite with correct dependencies: 47/51 exit 42 (was 43/51 in PR #488); remaining BUILDFAIL alloc/concurrency/net/std (backend aggregate+malloc and hosted runtime, separate slices). kv_cli passes 42 with its storage dependency (PR #488 invocation omitted it); game_loop needs framebuffer+audio_mixer deps.

Changed file: `compiler/native/x86-64.nirmal` plus this progress entry.

## Gate results

Draft only. Blueprint unchanged. Remaining P0 blockers recorded in PR body; no completion claim beyond evidence above.

## Review and next action

Owner review/merge. Emitter slices touch the same file and may conflict textually when merged sequentially; each diff is minimal and scoped.
