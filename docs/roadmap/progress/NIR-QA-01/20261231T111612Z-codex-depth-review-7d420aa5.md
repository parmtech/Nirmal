# NIR-QA-01 — Emitter expression depth integration

- Blueprint: v1
- Event: CORRECTION
- Earlier event: `20261231T101142Z-donna-tool-safety-fuzz.md`
- Tested revision: `bd3b5a868625767f69c8319984e08739d7cdf835`
- Integrated main: `47273ccd12c79c0e73eff4e678617a84ef40907e` via [#540](https://github.com/parmtech/Nirmal/pull/540)

The rebuilt compiler accepted the 127-depth case, rejected the 128-depth and deep cases with Punjabi diagnostics, and preserved the frozen diagnostics output. CI exercises both `check` and `emit-ir` with a deterministic Nirmal fixture generator. [Exact-head CI](https://github.com/parmtech/Nirmal/actions/runs/52953882143)

Some previously accepted expressions at depths 128–248 now receive a diagnostic. The original Python fuzz sweep is retained in the earlier PR history. Equivalent broad Nirmal fuzz coverage and constrained-stack testing remain open.
