# time_date — freestanding time/date (NIR-LIB-01)

Module `ਸਮਾਂਤਾਰੀਖ`. Proleptic Gregorian, astronomical years
(0 = 1 BCE), supported -9999..9999. No timezone, no leap
seconds, no hosted clock: pure conversion arithmetic
(Hinnant civil algorithms) for kernel/serial use.

- Leap year, days-in-month (0 invalid month), date validity.
- Date <-> days since 1970-01-01, weekday 0=Mon..6=Sun,
  day-of-year, signed date difference.
- Time-of-day validity (23:59:60 invalid), seconds split/join.
- Epoch-seconds split with floor semantics (-1s = day -1,
  23:59:59), bounded to the supported date range.
- Invalid input: error cell 1 + explicit return, never
  silently normalized. Result cells are single-instance
  plain cells; caller synchronizes.

Test `time_date_test.nirmal`, exit 42 only if exact.
Spellings PROPOSED.
