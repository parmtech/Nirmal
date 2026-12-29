# lib/json (Phase D slice 1)

Module `ਜੇਸਨ` (spellings PROPOSED), `lib/json/`. Bounded
validation and flat-object extraction over borrowed text;
no allocation, no owned DOM.

- `ਜੇਸਨਠੀਕ(s)`: whole-document validation, nesting depth
  ≤ 32, string escapes incl. `\uXXXX` hex checked, control
  bytes in strings rejected, strict number grammar.
- Top-level object extraction by byte-exact raw key:
  `ਜੇਸਨਖੇਤਰਹੈ`, `ਜੇਸਨਪੂਰਨ` (integer only, i32 range,
  fallback otherwise), `ਜੇਸਨਤਰਕ` (1/0/-1),
  `ਜੇਸਨਲਿਖਤਸ਼ੁਰੂ`/`ਜੇਸਨਲਿਖਤਲੰਬਾਈ` (raw span inside
  quotes, escapes intact).

Not claimed: owned DOM, nested extraction, float
extraction, escape decoding, serialization, duplicate-key
policy (first match wins).

Evidence: `lib/json/json_test.nirmal` exit 42 -O0/-O2 CI.
