# Per-boli verification checklist (ready, not done)

No native-speaker claim until each row is signed by an
actual speaker of that variety. Fixture passes are not
native coverage.

| Variety | Script | Speaker | Date | Intent set | Result |
|---|---|---|---|---|---|
| Majhi | Gurmukhi | pending | | OPEN/negation/ambiguity | |
| Malwai | Gurmukhi | pending | | same | |
| Doabi | Gurmukhi | pending | | same | |
| Puadhi | Gurmukhi | pending | | same | |
| Pothohari | Shahmukhi | pending | | same | |
| Jhangochi | Shahmukhi | pending | | same | |
| Hindko (separate track) | Shahmukhi | pending | | same | |
| Saraiki (separate track) | Shahmukhi | pending | | same | |
| Roman Punjabi | Roman | pending | | same | |
| Held-out speakers/regions | mixed | pending | | held-out set | |

Per variety: same intent resolves identically, negation
blocks, ambiguity clarifies ("tuhada matlab eh si?"),
destructive confirms, unknown abstains, per-variety score
reported separately (no average hiding a failing dialect).

E112: held-out harness ready hai —
`compiler/tests/fixtures/dialect-heldout.tsv` (10 navi
combination) + per-boli alag score + safety invariant
(unknown/ambiguous/negated te kadey act nahi). Harness ne
Roman "kal/kall" deferred bug labhya, stage0 + selfhost fix.
Held-out native speakers hale pending ne; coverage daava nahi.
