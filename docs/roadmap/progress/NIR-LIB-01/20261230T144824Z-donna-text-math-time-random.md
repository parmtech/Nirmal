# NIR-LIB-01: string/text + math + time/date + random libraries

Date: 2026-12-30 (UTC). Base: main
`169f4ed6048ad1fd3a8e3bcf21f69768e57df573`. Draft PR for owner
review; do not merge. No blueprint/milestone edit, no spend.

## Duplicate check (main + PR #437-#466)

Main `lib/` has alloc/concurrency/core/freestanding(percpu,
privileged)/json/net/std only. Open draft PRs #437-#466 add
byte_ring/byte_slice/fixed_buffer/memory_align/checksum16/
utf8_validator/bits/text_search/result_code/dynamic_array/
task_queue (#439-#449), kernel/OS and native-backend slices;
none adds string-build/parse-format, extended integer math,
time/date, or random. This slice complements #445 `bits` and
#446 `text_search` without duplicating their functions.

## Added (all freestanding, allocation-free, spellings PROPOSED)

- `lib/freestanding/text_ascii.nirmal` (`ਲਿਖਤਅਸਕੀ`) + test +
  README: ASCII classify/case/hex-value, lexicographic and
  ASCII-fold compare, trim bounds, whole-text i64/u64/hex
  parse with explicit error cell (empty/invalid/overflow),
  i64/u64/hex format into a single-instance buffer.
- `lib/freestanding/math_ext.nirmal` (`ਗਣਿਤਵਧ`) + test +
  README: gcd/lcm, exact u64 floor sqrt + square check,
  saturating u64/i64 power, saturating factorial/Fibonacci,
  floor log2, digit count, overflow-safe floor/ceil average.
- `lib/freestanding/time_date.nirmal` (`ਸਮਾਂਤਾਰੀਖ`) + test +
  README: proleptic Gregorian -9999..9999, leap/month/valid,
  date<->epoch-days, weekday, day-of-year, date diff,
  time-of-day split/join, epoch-seconds floor split.
  Invalid input is explicit error, never normalized.
- `lib/freestanding/random.nirmal` (`ਬੇਤਰਤੀਬ`) + test +
  README: xorshift64 deterministic PRNG (explicitly NOT
  cryptographic/entropy), seed-0 remap, state save/restore,
  unbiased bounded range by rejection, signed range incl.
  full i64 span.

Single-instance result/state cells are plain cells, not
atomic; caller synchronizes (documented per module).

## Proof (exit 42 = every exact/boundary check passed)

Each `*_test.nirmal` built with its module and run:

- Pure kit: integration gen2 `nirmal-self build <test>
  <lib> --native --single-core` (the self-built kit carrying
  PR #454/#452 public cross-module + u64 backend, as used to
  prove PR #439-#449; main's kit alone lacks public
  cross-module calls). text_ascii/math_ext/time_date/random:
  build rc 0, run exit 42 (4/4). Pure binary sizes:
  20691 / 13181 / 15870 / 10298 bytes.
- Stage0 (Rust `nirmal build <test> <lib> --single-core`,
  clang link): same 4/4 exit 42.

Bugs found by the tests during development and fixed:
format buffer scratch overflow at 20 digits; signed-power
saturation sign must follow full exponent parity; Fibonacci
saturation must not trigger when the exact term is the last
needed; date lower bound -4371587 (not -4371588).

Pure-kit emitter limits worked around in source (stage0
accepts all forms): no u64 global array element (random
state is hi/lo i64 cells), no direct return of an i64 global
element (year cell is i32), checked-cast of an i64 expression
needs a typed temp, untyped i64 locals from calls need type
annotations, two i64-global assignments in one body rejected
(state write split per cell).

## Not proven / limits

- No statistical randomness test; random is deterministic
  and predictable from seed by design.
- No timezone/leap-second/clock source in time_date.
- ASCII only in text_ascii; UTF-8 remains #444's module.
- Spellings PROPOSED, owner review required.
