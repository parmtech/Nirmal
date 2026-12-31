# NIR-QA-01 — Scale emitter local-name checks

- Blueprint: v1
- Event: TESTED
- Base: `1c3d6cb81474e5dc96b3249fbf9db564963a0edc`
- Tested revision: `4f70846` at [#544](https://github.com/parmtech/Nirmal/pull/544)
- Environment: Linux x86-64, pinned seed and rebuilt generation 2, GNU time, one observation per case.

The scoped hash index retains equality checks and the original slot order. In the 8,000-local fixture, `nirmal-self check` used 1.35 seconds of user CPU and 2,076 KiB maximum RSS with the seed. The rebuilt kit used 0.03 seconds and 2,332 KiB. The Nirmal-generated positive fixture runs to exit 42. A canonical duplicate receives a Punjabi diagnostic. [Exact-head CI](https://github.com/parmtech/Nirmal/actions/runs/52954260109)

This measures scalar local-name lookup. Borrow-path scans and broader compiler scaling have separate acceptance work.
