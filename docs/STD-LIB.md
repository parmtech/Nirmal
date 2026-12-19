# lib/std — slice 1 (Phase 4, hosted)

`lib/std/std.nirmal`, module `ਮਿਆਰੀ`, over the hosted runtime
builtins. Spellings PROPOSED.

- Args: `ਦਲੀਲਾਂਗਿਣਤੀਮਿਆਰੀ`, `ਦਲੀਲਮਿਆਰੀ(i)` (empty out of
  range, never a trap).
- IO: `ਛਾਪੋ`, `ਕਤਾਰਛਾਪੋ`, `ਕਤਾਰਪੜ੍ਹੋ`.
- Files: `ਫਾਈਲਪੜ੍ਹੋਮਿਆਰੀ` (empty on missing/invalid/oversize),
  `ਫਾਈਲਲਿਖੋਮਿਆਰੀ` (bytes or -1, atomic replace),
  `ਫਾਈਲਜੋੜੋਮਿਆਰੀ` (bytes or -1, not atomic). Empty path
  rejected explicitly.
- Path: `ਰਸਤਾਨਾਂ` basename, `ਰਸਤਾਮਾਪੇ` parent,
  `ਰਸਤਾਵਿਸਥਾਰ` extension (dotfiles have none),
  `ਰਸਤਾਨਿਰਪੇਖ`, `ਰਸਤਾਜੋੜੋ` join into an owned 4096-byte
  buffer (single instance, all-or-nothing) with
  `ਰਸਤਾਲੰਬਾਈ/ਰਸਤਾਬਾਈਟ/ਰਸਤਾਬਰਾਬਰ`.

Env, time and random have no hosted-runtime hook yet and are
not claimed; process spawning is likewise future work.

Evidence: `std_test.nirmal` exit 42 at -O0/-O2 in CI (path
cases incl. negatives, args bounds, file write/read/append
roundtrip on a CI temp path). Differential parity: ordinary
Nirmal source; stage0 build is the CI evidence, selfhost
emitter compilation of lib/std is not yet claimed.
