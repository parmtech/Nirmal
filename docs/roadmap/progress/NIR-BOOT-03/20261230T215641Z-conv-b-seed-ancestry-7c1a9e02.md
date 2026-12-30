# Progress event

- Blueprint: v1
- Milestone ID: NIR-BOOT-03
- Event: TESTED
- UTC date/time: 2026-12-30T21:56:41Z
- Worker and role: conversion B worker (seed/shims replacement audit + proof)
- Unique attempt/event ID: conv-b-seed-ancestry-7c1a9e02
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: C seed/shims (`host_io.c`, `driver_posix.c`)
  inventory, Nirmal replacement mapping, seed-ancestry elimination plan,
  and a fail-closed pure-rebuild proof. No C deleted in this slice.
- Dependencies and evidence paths: `docs/SEED-ANCESTRY.md`,
  `compiler/selfhost/verify-pure-rebuild.sh`
- Base SHA: 91d1650a52803124068c0fd436015d90f343dfc8
- Tested exact SHA: 91d1650a52803124068c0fd436015d90f343dfc8 (source);
  proof script and doc added on branch, no source change
- Branch / PR: conv-b/seed-ancestry (draft PR, owner review, no merge)
- Integrated main SHA (required for COMPLETE): n/a (TESTED, not COMPLETE)
- Test environment: Linux x86_64 VM; seed only: cargo/rustc 1.88.0,
  Ubuntu clang 23.1.8; pure rebuild: no C/Rust toolchain (poisoned PATH)
- Approval references: owner direction 2026-12-31 (repo 100% Nirmal,
  draft PR + owner review, never merge)

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Seed builds from scratch (documented ancestry) | `cargo build --release --offline` + `bootstrap.sh` + `build-self-driver.sh` | PASS bootstrap byte-identical, IR 1,851,104 B sha256 `7acdec68…8559`; SELF_DRIVER_BUILD_OK | seed hashes below |
| Pure rebuild, no C/Rust toolchain | `verify-pure-rebuild.sh seed-kit gen2-kit` (clang/cc/gcc/cargo/rustc/ld poisoned, empty env) | PASS in 72.6 s; no poisoned tool invoked | script output |
| Gen1 = gen2 fixed point | `diff -rq gen1 gen2` inside script | byte-identical, every file | gen2 hashes below |
| No libc interpreter | `readelf -l` PT_INTERP check, 4 executables | none present | script output |
| Kit works | gen2 `nirmal-self build hello.nirmal`, run empty env | exit 42 | script output |
| Poison is real (negative) | invoke poisoned `clang` shim directly | exit 99, attempt recorded | manual check |
| Shim inventory complete | grep `host_io.c`/`driver_posix` over `compiler/` | 8 referencing files, all seed/hosted/test paths; rebuild scripts clean | `docs/SEED-ANCESTRY.md` |

Seed kit SHA-256: nirmal-self `41bb81e1…6a61c`,
nirmal-emitter `e8f2720f…a82`, nirmal-native `dd056208…8e4`,
nirmal-link `8ebdbd74…308`.
Gen2 kit SHA-256: nirmal-self `f21d394b…31e` (54,807 B),
nirmal-emitter `70b804fd…100` (623,333 B),
nirmal-native `770be116…da` (389,156 B),
nirmal-link `691ec531…656` (74,195 B).

## Gate results

G1–G7: not claimed. This slice is TESTED evidence for NIR-BOOT-03
reproducible-bootstrap criteria only. Honest gaps: full hosted
`host_io.c` surface (net/time/random/process/stdio) not yet ported;
seed ancestry reduced by plan (freeze+hash, diverse
double-compiling), not erased; Linux x86-64 only.

## Review and next action

Owner reviews draft PR. Next slices per `docs/SEED-ANCESTRY.md`:
publish frozen seed kit with hashes, second independent seed +
gen2 comparison, port remaining hosted runtime builtins with
differential tests, then delete C shims. Nothing merged by worker.
