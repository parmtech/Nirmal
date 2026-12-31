# lib/std — hosted (Phase 4 slice 1 + Phase 5 hooks)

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

## Env / time / random / process (Phase 5 hooks)

Hosted-runtime builtins (spellings PROPOSED) in
`compiler/src/host_io.c`, stage0 + selfhost emitter parity,
all banned in interrupt context, fail-closed:

- `ਵਾਤਾਵਰਨ(name)` text — `""` when missing, invalid name
  (empty/`=`/NUL/>1024 bytes) or invalid UTF-8 value;
  `ਵਾਤਾਵਰਨਹੈ(name)` ਤਰਕ distinguishes missing from
  present-but-empty. Lib wrappers `ਵਾਤਾਵਰਨਮਿਆਰੀ` /
  `ਵਾਤਾਵਰਨਹੈਮਿਆਰੀ` reject empty names explicitly.
- `ਸਮਾਂ()` ਪੂਰਨ੬੪ unix seconds, -1 on clock failure;
  `ਇਕਸਾਰਨੈਨੋ()` ਪੂਰਨ੬੪ monotonic nanoseconds for
  durations, -1 on failure/overflow.
- `ਸੌਂਵੋ(ms)` 0, or -1 outside 0..3600000 ms / on failure;
  EINTR resumes.
- `ਬੇਤਰਤੀਬਬਾਈਟ()` kernel CSPRNG (`getrandom`) 0..255,
  -1 on failure — no weak `rand()` fallback, ever.
- `ਪ੍ਰਕਿਰਿਆਪਛਾਣ()` pid.
- `ਹੁਕਮਚਲਾਓ(path, arg)` exit code 0..255, -1 when the
  child cannot spawn/exec (reported over a CLOEXEC pipe,
  never confused with a real exit 127), -2 when signalled.
  No shell, no PATH search — explicit path, at most one
  argument (empty = none), stdio/environment inherited.
- `ਹੁਕਮਚਲਾਓ੪(path, arg1, arg2, arg3, arg4)` (v0.12-15,
  spelling PROPOSED, alias `ਹੁਕਮਚਲਾ੪`; lib wrapper
  `ਹੁਕਮਚਲਾਓ੪ਮਿਆਰੀ`) is the bounded multi-argument form:
  up to four argv entries after `argv[0]=path`, each a
  separate text view whose boundary is preserved exactly
  (spaces/metacharacters are data — never split, joined,
  or shell-interpreted; no PATH search). Trailing empty
  arguments are absent; an empty argument before a
  non-empty one is a gap and returns -1 with no spawn,
  rather than silently shifting later arguments — so an
  empty argv entry cannot be passed (same limit as the
  one-argument form; there is no variadic/argv-aggregate
  form in this subset). Same results as `ਹੁਕਮਚਲਾਓ`:
  exit 0..255, -1 spawn/exec/invalid, -2 signalled.
  Invalid, all checked before fork: empty path, path or
  any argument over 4096 bytes, or an embedded NUL in
  path/any argument (a text view can carry one even
  though literals cannot). Banned in interrupt context
  like every hosted hook.

Evidence: `std_test.nirmal` exit 42 at -O0/-O2 in CI (path
cases incl. negatives, args bounds, file write/read/append
roundtrip on a CI temp path, env present/missing/invalid,
time/monotonic/sleep bounds, 64 random bytes in range,
pid, process true/false/missing/empty/no-PATH negatives,
multi-arg `/bin/test` argv-boundary/gap/all-four-args
cases). Differential parity: hosted-hook fixtures in
`differential.py` (env-missing, time, random/pid, process,
process4 + arity/type rejects) run stage0 vs selfhost
emitter;
selfhost emitter compilation of lib/std itself is not yet
claimed.

`ਰਸਤਾਜੋੜੋ` rejects an absolute name and collapses
repeated trailing `/` in dir to exactly one separator.
