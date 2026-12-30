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

## Builder slice (NIR-LIB-08)

`lib/json/json_builder.nirmal`, module `ਜੇਸਨਬਣਾਉ`:
bounded serialization into a fixed 1024-byte single-instance
buffer, nesting depth <= 16, no allocation. Object/array
begin/end, key, string (escaped: quote, backslash, named
`\n`/`\r`/`\t`, other control bytes as unicode escapes,
UTF-8 bytes pass through), i32 integer (incl. -2147483648),
bool, null. Misuse (value without key, key in array,
mismatched close, pending key at close, second root value,
overflow) returns ਝੂਠ and latches `ਬਣਾਉਗ਼ਲਤੀ()`.
Not claimed: float serialization, owned output string,
multi-instance builders. Spellings PROPOSED.
Evidence: `lib/json/json_builder_test.nirmal` exit 42
(stage0 -O2 and pure gen2 kit amalgamation; see progress
entry under `docs/roadmap/progress/NIR-LIB-08/`).
