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

E116: v0.10-17 intake protocol + validator tayyar.
`compiler/tests/fixtures/dialect-native-intake.tsv` SYNTHETIC
example rows ne (native data nahi, daava nahi);
`dialect_native_intake_validator` asli intake layi check
karda hai: per-boli >=2 speaker, speaker ik boli naal,
intake text training fixture ton disjoint (held-out),
per-boli score alag, safety invariant. Held-out set
10 -> 16 navi combination. Asli protocol: speaker consent,
self-declared boli/region, anonymized speaker id, held-out
split tuning ton pehlan freeze, fail te clarify/abstain
fix karke navi held-out set naal retest (purani set te
tune karke pass daava nahi). Native speakers hale pending.
