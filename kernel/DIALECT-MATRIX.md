# Dialect coverage matrix — shell commands

Owner requirement: every Punjabi boli must be understood; if unsure,
ask `ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?` and execute nothing. This file is the
honest coverage record. It does **not** claim all dialects are
covered: forms below are standard/completive variants, and formal
native-speaker verification per boli is still pending.

## Current lexicon (`shell.nirmal`; regression tests in `shell_test.c`)

| Op | Meaning | Forms |
| --- | --- | --- |
| 0 | run | ਪ੍ਰੋਗਰਾਮ ਚਲਾਓ, ਚਲਾਓ, ਚਲਾ ਦਿਓ, ਸ਼ੁਰੂ ਕਰੋ, ਸ਼ੁਰੂ ਕਰ ਦਿਓ, ਚਲਾ ਲਓ, ਚਲਾ ਲਵੋ, ਸ਼ੁਰੂ ਕਰ ਲਓ, ਸ਼ੁਰੂ ਕਰ ਲਵੋ, run |
| 1 | list | ਫਾਈਲਾਂ ਵਿਖਾਓ, ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ, ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ, ਫਾਈਲਾਂ ਦਿਖਾਓ, ਵਖਾਓ, ਦਿਖਾ ਦਿਓ, ਸੂਚੀ ਵਿਖਾਓ, ਸੂਚੀ ਦਿਖਾਓ, ਵਿਖਾ ਦਿਓ, ਸੂਚੀ ਵਿਖਾ ਦਿਓ, ਸੂਚੀ ਦਿਖਾ ਦਿਓ, ਫਾਈਲਾਂ ਵਿਖਾ ਦਿਓ, ls |
| 2 | new file | ਫਾਈਲ ਬਣਾਓ, ਫ਼ਾਈਲ ਬਣਾਓ, ਫ਼ਾਈਲ ਬਣਾਓ, ਬਣਾਓ, ਬਣਾ ਦਿਓ, ਬਣਾ ਲਓ, ਬਣਾ ਲਵੋ, ਨਵੀਂ ਫਾਈਲ ਬਣਾਓ, ਨਵੀਂ ਫਾਈਲ ਬਣਾ ਦਿਓ, ਨਵੀਂ ਫਾਈਲ ਬਣਾ ਲਓ, new |
| 3 | write | ਫਾਈਲ ਲਿਖੋ, ਫ਼ਾਈਲ ਲਿਖੋ, ਫ਼ਾਈਲ ਲਿਖੋ, ਲਿਖੋ, ਲਿਖ ਦਿਓ, ਲਿਖ ਲਓ, ਲਿਖ ਲਵੋ, ਫਾਈਲ ਲਿਖ ਦਿਓ, ਲਿਖ ਲੈ, ਫਾਈਲ ਲਿਖ ਲਓ, write |
| 4 | read | ਫਾਈਲ ਖੋਲ੍ਹੋ, ਫ਼ਾਈਲ ਖੋਲ੍ਹੋ, ਫ਼ਾਈਲ ਖੋਲ੍ਹੋ, ਖੋਲ੍ਹੋ, ਪੜ੍ਹੋ, ਪੜ੍ਹ ਲਓ, ਪੜ੍ਹ ਲਵੋ, ਖੋਲ੍ਹ ਦਿਓ, ਪੜ੍ਹ ਦਿਓ, ਖੋਲ੍ਹ ਲਓ, ਖੋਲ੍ਹ ਲਵੋ, ਪੜ੍ਹ ਲੈ, ਖੋਲ੍ਹ ਲੈ, cat |
| 5 | delete | ਮਿਟਾਓ, ਫਾਈਲ ਮਿਟਾਓ, ਫ਼ਾਈਲ ਮਿਟਾਓ, ਫ਼ਾਈਲ ਮਿਟਾਓ, ਮਿਟਾ ਦਿਓ, ਮਿਟਾ ਲਓ, ਮਿਟਾ ਲਵੋ, ਮਿਟਾ ਲੈ, rm |
| 6 | mkdir | ਫੋਲਡਰ ਬਣਾਓ, ਫੋਲਡਰ ਬਣਾ ਦਿਓ, ਫੋਲਡਰ ਬਣਾ ਲਓ, ਫੋਲਡਰ ਬਣਾ ਲਵੋ, ਫੋਲਡਰ ਬਣਾ ਲੈ, ਨਵਾਂ ਫੋਲਡਰ ਬਣਾਓ, ਨਵਾਂ ਫੋਲਡਰ ਬਣਾ ਦਿਓ, ਨਵਾਂ ਫੋਲਡਰ ਬਣਾ ਲਓ, mkdir |
| 7 | help | ਮਦਦ, ਮਦਦ ਕਰੋ, ਸਹਾਇਤਾ, ਸਹਾਇਤਾ ਕਰੋ, ਮਦਦ ਕਰ ਦਿਓ, ਸਹਾਇਤਾ ਕਰ ਦਿਓ, ਮਦਦ ਦਿਓ, ਸਹਾਇਤਾ ਦਿਓ, help |
| 8 | exit | ਬੰਦ ਕਰੋ, ਬਾਹਰ, ਬਾਹਰ ਜਾਓ, ਬੰਦ ਕਰ ਦਿਓ, ਬੰਦ ਕਰ ਲਓ, ਬੰਦ ਕਰ ਲਵੋ, ਬਾਹਰ ਜਾ ਦਿਓ, ਬਾਹਰ ਜਾ ਲਓ, exit |
| 9 | info | ਸਿਸਟਮ ਦੀ ਜਾਣਕਾਰੀ ਵਿਖਾਓ, ਜਾਣਕਾਰੀ, ਜਾਣਕਾਰੀ ਵਿਖਾਓ, ਜਾਣਕਾਰੀ ਦਿਓ, ਜਾਣਕਾਰੀ ਦਿਖਾਓ, ਜਾਣਕਾਰੀ ਵਿਖਾ ਦਿਓ, ਜਾਣਕਾਰੀ ਦਿਖਾ ਦਿਓ, ਸਿਸਟਮ ਦੀ ਜਾਣਕਾਰੀ ਦਿਖਾਓ, ਸਿਸਟਮ ਦੀ ਜਾਣਕਾਰੀ ਦਿਓ, info |
| A | rename/move | ਨਾਂ ਬਦਲੋ, ਨਾਮ ਬਦਲੋ, ਨਾਂ ਬਦਲ ਦਿਓ, ਨਾਮ ਬਦਲ ਦਿਓ, ਲਿਜਾਓ, ਹਿਲਾਓ, ਹਿਲਾ ਦਿਓ, ਲਿਜਾ ਦਿਓ, ਨਾਮ ਬਦਲ ਲਓ, ਨਾਮ ਬਦਲ ਲਵੋ, mv, rename |
| B | copy | ਕਾਪੀ ਕਰੋ, ਨਕਲ ਕਰੋ, ਨਕਲ ਬਣਾਓ, ਨਕਲ ਕਰ ਦਿਓ, ਕਾਪੀ ਕਰ ਦਿਓ, ਕਾਪੀ ਬਣਾਓ, ਕਾਪੀ ਬਣਾ ਦਿਓ, ਨਕਲ ਬਣਾ ਦਿਓ, cp |

Variant classes present: dotted-F encodings (ਫ਼ / ਫ਼ / ਫ), completive
forms (ਦਿਖਾ ਦਿਓ, ਬਣਾ ਦਿਓ, ਲਿਖ ਦਿਓ, ਖੋਲ੍ਹ ਦਿਓ, ਮਿਟਾ ਦਿਓ,
ਕਾਪੀ ਕਰ ਦਿਓ, ਬੰਦ ਕਰ ਦਿਓ), short forms (ਵਖਾਓ, ਬਾਹਰ),
synonyms (ਨਾਂ/ਨਾਮ, ਨਕਲ/ਕਾਪੀ, ਲਿਜਾਓ/ਹਿਲਾਓ).

## Safety rules covered by shell regression tests

- Remove/dismiss (`ਹਟਾਓ`, `ਹਟਾ ਦਿਓ`, `ਹਟਾ ਲਓ`) → clarification, never delete. No generic remove operation exists in the prototype.
- Unknown spelling → clarification, executes nothing. Never guesses.
- Negation (ਨਾ / ਨਹੀਂ / ਮਤ) anywhere in command words → asks,
  executes nothing.
- Delete is two-step: first asks, identical repeat confirms, any
  other command cancels the pending delete.
- Exact byte matching only; fuzzy matching may one day suggest,
  never execute.

## Gaps, honestly

- Every op now has at least 3 forms; mkdir (3) is thinnest.
- No per-boli verification yet (Majhi, Malwai, Doabi, Puadhi,
  Pothohari, Saraiki-adjacent forms must be checked by native
  speakers before being added; invented forms are not added).
- Shahmukhi (Arabic-script Punjabi) input is not supported by the
  shell lexicon at all.
- Test matrix target: every intent × every verified boli form in
  `shell_test.c`, wrong-execution count must stay 0, per-boli
  scores reported separately, never averaged away.

## Owner review 2026-12-13 (forms 31-130)

Owner speaks all bolis himself and is verifying alone
(30/184 verified; 131-184 unreviewed). Errors found in
31-130: spelling (e.g. ਖੋਲ੍ਹਓ -> ਖੋਲ੍ਹੋ), placeholder words
are not unknown forms, Roman is script not boli, weak
Malwai/Doabi/Puadhi markers, Pothohari set needs recheck,
ਹਟਾ (remove) is not ਮਿਟਾ (erase) — intent differs.
31-130 are basic command-recognition tests only, NOT a
certified dialect dataset. Keep mool form, standard form,
boli, lipi (script), arth (meaning), intent and execution
rules separate in every record.
