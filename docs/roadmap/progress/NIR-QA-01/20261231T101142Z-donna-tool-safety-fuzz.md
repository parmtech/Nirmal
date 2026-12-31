# Progress event

- Blueprint: v1
- Milestone ID: NIR-QA-01
- Event: TESTED
- UTC date/time: 2026-12-31T10:11:42Z
- Worker and role: Donna (SAFETY-DICTIONARY slice worker)
- Unique attempt/event ID: donna-tool-safety-fuzz-20261231
- Prior/superseded/reopened event paths: none (extends 20261231T034500Z-donna-security-fuzz-traps.md; its package/selfhost fuzz gap is the gap closed here for the pure-kit driver)
- Scope / acceptance slice: parser/checker/emitter/formatter fuzz + resource-exhaustion regressions against the self-hosted pure-kit driver; malformed/truncated/overflow inputs; trap and diagnostic preservation; dictionary editorial boundary check. No boli form certified; owner verification boundary unchanged. #531-535, #437, #438 untouched.
- Dependencies and evidence paths: compiler/tests/fuzz_safety.py, compiler/selfhost/emitter.nirmal, compiler/tests/fixtures/security-traps.nirmal
- Base SHA: 5457be5c9bd8e54837031e7e4379454714a03ba2 (rebased; originally reproduced on 9a44763935b1b947eaa980d8c71ff7d71bfb4eba)
- Tested exact SHA: base plus this branch's changes (gen2 rebuilt from branch source; see commands)
- Branch / PR: muse/nir-tool-safety-fuzz (draft PR, owner/Codex review)
- Integrated main SHA (required for COMPLETE): n/a (TESTED, not COMPLETE)
- Test environment: Linux x86-64, default 8 MiB stack, pinned seed seed-20261231-48bd34b (asset sha256 b386628ae527a52ce5ba363d51e44addd2f8c3ffb53281c6e53e930c275588a8 verified)
- Approval references: owner resumed Nirmal 2026-12-30; draft PR only, no merge

## Finding and fix

Nested calls crashed the emitter with SIGSEGV instead of a diagnostic:
`f(f(f(...)))` at depth 249 under the default 8 MiB stack (driver
reported "emitter exited unexpectedly", no Punjabi diagnostic).
Root cause: expression-depth cap was 257, but each recursive-descent
level costs ~32 KiB of native stack (first crash at depth 30 with a
1 MiB stack, 14 with 512 KiB; clean diagnostic with 64 MiB), so the
stack overflowed before the cap fired. Paren/unary/block nesting
rejected cleanly; call nesting and mixed block+call crashed.

Fix: expression-depth cap 257 -> 128 at all 11 sites in
compiler/selfhost/emitter.nirmal (factor entry plus the ten checker
expression walkers), keeping worst-case nesting near 4 MiB.
Compatibility: expression depth 128-248, previously accepted for
some forms, is now rejected with the existing diagnostic. Call
depth 127 still accepted. Library 64/64, bootstrap and the full
repo corpus in the library gate are unaffected. Residual: with a
stack limit far below the default (<=1 MiB) deep nesting can still
overflow before the cap; raising the stack at startup remains a
separate host-layer decision.

Also recorded, not fixed here: many-locals checking is quadratic
(1000 locals 0.19 s, 4000 locals 2.21 s, 8000 locals 6.91 s);
gated against hang/crash in the harness, optimization is follow-up.
security_traps.py and check_scaling.py target the deleted stage0
CLI (-O0/-O2, E112 text) and fail identically on unmodified main
(trap_bad=19); trap preservation is now gated through the native
driver in fuzz_safety.py instead.

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Reproduce before fix | fuzz_safety.py vs gen2 built from base 9a44763, --cases 0 | fuzz_bad=8, all crash (deep-call-249/300/5000, mixed-block-call x check/emit-ir), rc 1 | harness output in PR |
| Fuzz structured + mutants | fuzz_safety.py gen2/nirmal-self --repo . (seed 20261231, 300 mutants) | fuzz_runs=1362 dict_runs=5 fuzz_bad=0 slowest 2.01 s, rc 0 | PR |
| Fuzz second seed | --seed 777 --cases 300 | fuzz_runs=1372 fuzz_bad=0, rc 0 | PR |
| Bootstrap parity | verify-pure-rebuild.sh seed gen2 | PASS gen1=gen2 byte-identical, hello 42; emitter sha256 188162fa7dd21e196b0043ea09784599e0db6b56df28361a34be77ca75950b98 | local run |
| Library gate | pure_kit_library_test.py gen2 repo | PASS 64/64, rc 0 | local run |
| Diagnostics preserved | diagnostic_test + diagnostic_cases vs frozen hash | rc 42; sha256 f3ad03f1cb89754c51f90642518ee1f13d3c4e623615d2a5c91d1c50d684039b exact | local run |
| DX | tools/dx/test_dx.py gen2/nirmal-self | 39 passed, 0 failed | local run |
| Traps preserved | fuzz_safety.py trap section (native build, 9 entries + safe-deref + storage gate) | SIGILL for oob/shift/div/overflow, 42/32 in-bounds, rejects hold | harness |
| Dictionary editorial | npud lookup empty/100k/combining-mark queries + summary boundary; dictionary unittests | JSON list, executable_entries=0, approved_entries=0; unittests OK | harness + discover |

## Gate results

G4 security: PARTIAL -> improved. Deep-nesting crash fixed and
gated; quadratic many-locals and sub-default-stack residual remain
open as recorded above. Other gates NOT APPLICABLE to this slice.
No production security claim, no boli certification.

## Review and next action

Second self-review: boundary depths 127 accepted / 128 diagnostic;
mixed block+call, fmt idempotence and fmt --check agreement,
build no-overwrite, missing/directory inputs all in harness.
Independent reviewer: verify on exact PR head, check pure-kit CI,
decide on many-locals optimization and stack-raise follow-ups.
CI wiring of fuzz_safety.py into pure-kit.yml deliberately left
out to avoid colliding with #532; reviewer may add it after.
