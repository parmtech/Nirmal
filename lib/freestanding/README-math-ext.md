# math_ext — freestanding integer math (NIR-LIB-01)

Module `ਗਣਿਤਵਧ`. Allocation-free, no globals, no floating
point. Beyond PR #445 `bits` (popcount/rotate/min/max/clamp/
saturating add-sub-mul/floor-ceil div):

- gcd, lcm (0 on zero input or u64 overflow).
- Floor integer sqrt exact for all u64, exact-square check.
- Saturating u64/i64 power (negative exponent explicit 0;
  saturation sign follows full exponent parity).
- Saturating factorial (20! largest exact) and Fibonacci
  (fib(93) largest exact); negative n explicit 0.
- Floor log2 (-1 for 0), decimal digit count.
- Overflow-safe floor/ceil average of two u64.

Every function total; overflow is documented saturation or
explicit 0, never trap/wrap. Test `math_ext_test.nirmal`,
exit 42 only if exact. Spellings PROPOSED.
