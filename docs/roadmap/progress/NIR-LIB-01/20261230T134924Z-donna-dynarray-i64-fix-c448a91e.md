# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01
- Event: TESTED
- UTC date/time: 2026-12-30T13:49:24Z
- Worker and role: Donna, worker B (PR #448 type issue decision)
- Unique attempt/event ID: c448a91e
- Prior/superseded/reopened event paths:
  docs/roadmap/progress/NIR-LIB-01/20261230T131315Z-donna-dynarray-d4cb98c4.md
  (this entry adds the type-fix evidence; it does not edit that record)
- Scope / acceptance slice: decide implicit i32->i64 widening vs
  explicit typing for PR #448 dynamic_array_test line 52, apply the
  minimal fix. No compiler semantics change, no blueprint change.
- Dependencies and evidence paths: PR #448 head
  bb9d627e60f598ed69df95f6b623092cb6e17464; language rules below.
- Base SHA: bb9d627e60f598ed69df95f6b623092cb6e17464 (PR #448 head)
- Tested exact SHA: branch donna/nir-lib-01-dynamic-array-i64-fix
  (see stacked draft PR head; local tree identical to pushed files)
- Branch / PR: donna/nir-lib-01-dynamic-array-i64-fix, stacked
  draft PR against donna/nir-lib-01-dynamic-array
- Integrated main SHA (required for COMPLETE): not applicable, TESTED
- Test environment (OS, hardware or emulator, compiler/toolchain
  versions): Linux x86-64 shared VM; pure Nirmal gen2 kit rebuilt
  from 169f4ed plus the NIR-CODE-02 u64 backend slice (PR #452).
- Approval references (only when required): owner resumed Nirmal
  2026-12-30; draft PR only, owner merges.

## Decision: no implicit widening; type the variable i64

Implicit widening is not specified; the opposite is:

- docs/spec/DATA-TYPES-v0.3.md:38 "No implicit integer width
  changes, signedness changes, float/integer conversions or
  truthiness. Context determines unsuffixed literal type when
  unambiguous, otherwise signed 32-bit for integer..."
- docs/spec/FUNCTIONS-MODULES-v0.5.md:5 "No implicit narrowing,
  coercion, default arguments or overload resolution..."
- docs/LANGUAGE-RULES.md:40 "No implicit narrowing or
  signed/unsigned conversion; explicit casts..."
- compiler/selfhost/checker.nirmal:75 "No implicit conversion
  anywhere", :326 "exact match, no implicit conversion".
- docs/CONFORMANCE.tsv v0.3-06 covered by
  check::tests::v03_no_implicit_width_or_signedness_conversion.

So the pure frontend correctly rejects `ਬਦਲ i = 0;` (inferred
ਪੂਰਨ੩੨) passed to ਸੂਚੀਪਾਓ's ਪੂਰਨ੬੪ parameter. Inventing widening
would contradict the spec. Minimal fix, one line in
lib/freestanding/dynamic_array_test.nirmal:52:
`ਬਦਲ i = 0;` -> `ਬਦਲ i: ਪੂਰਨ੬੪ = 0;`

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Original failure reproduced | nirmal-self check dynamic_array_test.nirmal dynamic_array.nirmal --single-core (PR #448 as-is) | FAIL exit 1, invalid function body near expanded source byte 6810 | local run |
| Fix passes frontend | same check with i: ਪੂਰਨ੬੪ | PASS exit 0 | local run |
| Behaviour exact | diagnostic single-module concatenation (module/use/public stripped, labelled diagnostic) build+run | PASS exit 42, 14151-byte binary | local run; not a claim about PR #448 as-is |
| PR #448 as-is native build | nirmal-self build test+lib --single-core | FAIL native backend does not support this IR (public-function IR shape; another worker's slice) | local run |

## Gate results

Gates G1–G7: NOT APPLICABLE as a whole-milestone claim; TESTED
slice only. No compiler change in this branch, so no gen1/gen2
rebuild owed here (kit used was rebuilt under PR #452).

## Review and next action

Owner/reviewer: merge this stacked fix into the PR #448 branch (or
cherry-pick the one-line change), then PR #448 still needs the
public/cross-module backend slice before it builds as-is on the
pure kit. Do not add implicit widening without a spec change.
