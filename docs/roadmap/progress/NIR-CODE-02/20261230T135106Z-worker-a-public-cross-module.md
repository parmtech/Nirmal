# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-02 (enables NIR-LIB-01 library acceptance on the pure native path)
- Event: TESTED
- UTC date/time: 2026-12-30T13:51:06Z
- Worker and role: Donna worker A, native backend
- Unique attempt/event ID: worker-a-public-cross-module-20261230
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: pure native backend support for public
  (ਜਨਤਕ) function definitions and cross-module calls
  (`@pub<hash>m<module-hash>`), previously rejected with
  "native backend does not support this IR" in executable and
  entry-object modes, and uncallable in driver-library mode
- Dependencies and evidence paths: NIR-CODE-01 calling convention;
  library fixtures from draft PR #439 (byte_ring) and #440
  (byte_slice), used unchanged and not included in this change
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573
- Tested exact SHA: base SHA plus this branch's diff
  (compiler/native/x86-64.nirmal sha256
  3e6400bcd734af1f24a0b8c508bd7632638086c4719cd83e0c0bd79edea5cc70,
  compiler/selfhost/test_self_driver.py sha256
  fd51d4486d85789c61c304238d4fc2412b9d984895494c0deec33d78f5f5e885)
- Branch / PR: donna/nir-code-02-public-cross-module, draft PR
- Integrated main SHA (required for COMPLETE): not applicable, not merged
- Test environment: Linux x86-64 shared VM; pure kit rebuilt from
  the proven gen2 seed kit with rebuild-native-driver.sh (no
  clang/cc/cargo/rustc in the pure rebuild); hosted driver test
  additionally used clang for its hosted-path cases
- Approval references: owner approved compiler changes 2026-12-31;
  draft PR only, owner review, do not merge

## Changes and evidence

`compiler/native/x86-64.nirmal` only (backend), plus regression
tests in `compiler/selfhost/test_self_driver.py`. The backend now
pre-scans IR for public definitions (`@pub<hash>` in one module,
`@pub<hash>m<module-hash>` across modules, each hash bounded by
the emitter's 33000321 name-hash limit), registers them in a
1024-entry table, compiles them in executable, entry-object,
library-object and driver-library modes, exports them as global
symbols in object modes, and resolves direct calls to them
(including forward calls from the entry function, emitted first)
with the same machine ABI and signature validation as internal
`@f<id>` callees. Undefined callee, wrong arity, wrong result
kind, out-of-bound or leading-zero hash, and duplicate definition
all fail closed with no partial output. Address-of-public
(closure worker) remains rejected, as before.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| PR #439 as-is pure build+run | `nirmal-self build byte_ring_test.nirmal byte_ring.nirmal --single-core` (gen2 pure kit), run exit 42 | PASS exit 42, 4112 B, compile median 7.34 ms / run 0.28 ms (15 runs); old kit rejected rc 1 | fixture sha256 byte_ring 2f9de6fd…, test 6adae4e3… |
| PR #440 as-is pure build+run | `nirmal-self build byte_slice_test.nirmal byte_slice.nirmal --single-core`, run exit 42 | PASS exit 42, 5863 B, compile median 8.17 ms / run 0.27 ms; old kit rejected rc 1 | fixture sha256 byte_slice e9a4972b…, test 91060c1f… |
| Hello regression | build+run exit 42, size unchanged | PASS exit 42, 192 B before and after; compile median 2.63 ms before, 2.46 ms after (shared VM, noise-level) | median of 15 |
| Public types/arity | cross-module public i32/bool/i64/text/void, public-to-public, 7-arg stack spill | PASS exit 42; entry object exports `_start` + 8 `pub…m…` symbols, no undefined, links alone exit 42; library object exports 8 publics, no undefined | new test_self_driver.py section |
| Negative IR | undefined/arity/result/hash-bound/duplicate mutations | PASS all rejected rc 2, empty stdout | new test_self_driver.py section |
| Pure rebuild fixed point | rebuild-native-driver.sh seed→gen1→gen2 | PASS gen1 and gen2 kits byte-identical (`diff -rq` clean); nirmal-native 368002→372098 B, sha256 9dd4e29d…; emitter/driver/linker hashes unchanged | rebuild ~2.3 s per generation |
| Full self-driver suite | `test_self_driver.py <kit> <repo>` | PASS `SELF_DRIVER_PASS modes=4 rust_runtime_dependency=0 self_rebuild=2 safety=pass generations=3` | includes closure public-worker rejection unchanged |
| Benchmark regression | 6 benchmarks/src workloads, pure kit | PASS exits 226/175/94/154/8/107 and sizes 869/526/876/755/1232/741 B, identical to pre-change report | no codegen change for existing shapes |

## Gate results

G1 PASS for this slice (tests above). Other gates NOT APPLICABLE
to this backend slice. No speed claim beyond the measured
compile/run medians on a shared VM. Remaining gaps: extern
(public-declared) calls in a standalone executable still reject
(imports need object/link mode, unchanged); address-of-public
closure workers still reject; public definitions beyond the
1024-entry table reject. The other 9 library PRs (441-447, 449)
were not retested here.

## Review and next action

Owner review of the draft PR. Not merged; no blueprint or
milestone change. Next: retest remaining library PRs as-is on
the pure kit once this lands or on this branch.
