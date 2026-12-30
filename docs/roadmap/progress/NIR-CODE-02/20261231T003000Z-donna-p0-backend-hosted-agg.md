# Progress event

- Blueprint: v1 (not modified)
- Milestone ID: NIR-CODE-02
- Event: TESTED
- UTC date/time: 2026-12-31T00:30:00Z
- Worker and role: Donna, P0 pure compiler failures worker
- Unique attempt/event ID: donna-p0-backend-hosted-agg-20261231
- Scope / acceptance slice: PR #488 pure-kit failures (43/51); fix root cause, separate draft PR, owner merges, no merge/delete old system.
- Base SHA: 91d1650 (main, parmtech/Nirmal)
- Branch / PR: donna/p0-backend-hosted-agg / draft PR (link in PR body)
- Test environment: Linux x86-64 VM, pure kit rebuild from seed, no Rust/C/Clang in rebuild

## Changes and evidence

Root causes for std/net/concurrency/alloc backend failures: (1) pure-kit executables had no hosted runtime (nirmal_write/read/file/env/time/process/net, pthread_create/join, malloc/free declares were unsupported); (2) no atomics (atomic load/store, cmpxchg, pause) or spin-loop branch shape; (3) no aggregate ABI (params/returns/insert/extract/alloca/load/store/GEP, internal aggregate helpers, drop functions), no i8 param/return ABI, no %x descriptor-array storage, no i128 ordering compares with constants, no select i64/i8, no ptrtoint/inttoptr; (4) 1MiB code buffer overflowed on alloc's unrolled aggregate copies (raised to 16MiB); (5) push/pop around rsp-relative slot loads in store-%x and i128 compare read wrong offsets (now registers). Fix: hand-written x86-64 hosted runtime (compiler/native/hosted-runtime.S, assembled offline, embedded as generated emit chunks in hosted-runtime.nirmal; backend emits it, captures argc/argv/envp at entry, blocks SIGPIPE, appends runtime BSS) plus backend ABI support in x86-64.nirmal and build wiring. Semantic deviations vs host_io.c: write unbuffered, read error prefix 'read:' vs Punjabi, write_file temp suffix random hex vs mkstemp name, env is initial-envp snapshot.

Proof: this slice alone on main 91d1650: rebuilt pure kit from seed; std, net, concurrency, kv_cli exit 42 (alloc/core/game_loop/quantum still need emitter PRs #504-#507). Combined stack (emitter PRs + this backend): all 8 original failures exit 42; full library suite 51/51 exit 42 with correct dependencies; generation proof gen1 from seed, gen2 from gen1, gen3 from gen2, gen2==gen3 byte-identical all 4 tools (nirmal-emitter 611d3775, nirmal-link 3320045e, nirmal-native ed3ed1bf, nirmal-self 7bf57594; gen1 differs, seed older).

Changed files: `compiler/native/x86-64.nirmal`, `compiler/native/hosted-runtime.S`, `compiler/native/hosted-runtime.nirmal`, `compiler/selfhost/build-self-driver.sh`, `compiler/selfhost/native-tool-ir.sh` plus this progress entry.

## Gate results

Draft only. Blueprint unchanged. No completion claim beyond evidence above.

## Review and next action

Owner review/merge. Backend slices touch compiler/native/x86-64.nirmal and may conflict textually with PR #508 when merged sequentially; merge order in PR body.
