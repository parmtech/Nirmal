# Per-boli verification — finish-line support (2026-12-12)

Owner finish-line first: per-boli verification, bootstrap
proof support, conformance deferred parts.

## Verification protocol (kernel shell lexicon)

1. Each candidate form records: boli (Majhi, Malwai, Doabi,
   Puadhi, Pothohari, Saraiki-adjacent), intent op, exact
   spelling, source (native speaker / published dictionary),
   verifier, date.
2. Invented forms are never added. A form enters
   `shell.nirmal` only with a recorded source.
3. Test: form added to `shell_test.c` dialect script with
   expected reply and changed flag; wrong-execution must be 0.
4. Per-boli score = verified forms passing / forms submitted
   for that boli, reported separately, never averaged.
5. Unknown/ambiguous form → `ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?`, executes
   nothing. Negation guard and two-step delete unchanged.

## Current state, honestly

- Lexicon 92 entries, shell 204 commands, 48 boots PASS
  (last full run before QEMU wipe; re-verify on return).
- Forms are standard/completive variants; **no form is yet
  native-speaker verified per boli** — that verification is
  the open finish-line item and needs speakers, not code.
- Shahmukhi input unsupported; design queued (transliteration
  layer before lexicon match, never fuzzy execution).

## Bootstrap proof support (kernel side)

Kernel islands (scheduler, frames, shell lexicon) are the
bootstrap consumers: when the self-hosted compiler emits
them, byte-identical output vs stage0 is checked by the
existing smoke gate (shell count, scheduler PASS, 48 boots).
Any mismatch blocks merge.
