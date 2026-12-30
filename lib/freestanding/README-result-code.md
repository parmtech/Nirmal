# Explicit error/result/option codes (NIR-LIB-01)

`result_code.nirmal`: allocation-free stable error codes and
single-instance result/option slots for freestanding code.

## Codes (stable, never renumbered)

| Code | Meaning | Category | Retry unchanged |
|---:|---|---:|---|
| 0 | ok | 0 success | — |
| 1 | invalid argument | 1 caller | no |
| 2 | out of range | 1 caller | no |
| 3 | empty | 2 state | no |
| 4 | full | 2 state | no |
| 5 | overflow | 3 arithmetic/data | no |
| 6 | not found | 2 state | no |
| 7 | busy | 2 state | yes |
| 8 | unsupported | 1 caller | no |
| 9 | device error | 4 device | no |
| 10 | timeout | 4 device | yes |
| 11 | permission denied | 1 caller | no |
| 12 | corrupt data | 3 arithmetic/data | no |

Accessors return each code by name; `ਕੋਡਜਾਇਜ਼` / `ਕੋਡਸਫਲ` /
`ਕੋਡਗਲਤੀ` / `ਕੋਡਸ਼੍ਰੇਣੀ` (invalid code = -1) /
`ਕੋਡਮੁੜਕੋਸ਼ਿਸ਼ਯੋਗ` classify any code explicitly.

## Result and option slots

- Result slot: set success value or error code, read code
  (-1 = no result stored, never mistaken for success),
  value, or value-or-default. An error result forces the
  stored value to 0, so a stale success value is never
  read as data. Invalid codes are rejected and leave the
  slot unchanged.
- Option slot: present value (including 0) is distinct
  from empty; read value-or-default.

No allocation, no hosted IO, plain cells not atomic —
caller serializes (`--single-core`). Single instance each;
multi-instance/generic result types wait for the
generic/aggregate design. Spellings PROPOSED.

Test: build `result_code_test.nirmal` + `result_code.nirmal`
`--single-core` at -O0 and -O2, exit 42 both.
`emit-obj --single-core -O2`: zero undefined symbols.
