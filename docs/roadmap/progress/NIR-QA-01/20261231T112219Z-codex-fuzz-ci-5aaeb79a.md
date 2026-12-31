# NIR-QA-01 — Deterministic parser and formatter fuzz gate

- Blueprint: v1
- Event: TESTED
- Scope: Generated source cases through rebuilt `nirmal-self`, including malformed byte sequences.
- Initial tested revision: `4bf916373536ec17db9384c885ebb96c1d8bf973`
- PR: [#546](https://github.com/parmtech/Nirmal/pull/546)
- Environment: Linux x86-64, pinned seed and rebuilt generation 2.

The Nirmal generator emits 15 structured cases and 256 mutations from seed 1337. The CI gate observed 271 passing inputs. Each input runs through `check` and `emit-ir`. Readable formatter inputs are checked for idempotence and agreement with `fmt --check`. Raw NULs and invalid UTF-8 reach the driver through hex transport. [Exact-head CI](https://github.com/parmtech/Nirmal/actions/runs/52955231284)

Oversized-source resource stress, low-stack qualification, dictionary fuzzing and broader package-parser fuzzing remain outside this gate.
