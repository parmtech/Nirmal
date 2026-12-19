# Per-boli verification checklist (ready, not done)

No native-speaker claim until each row is signed by an
actual speaker of that variety. Fixture passes are not
native coverage.

| Variety | Script | Speaker | Date | Intent set | Result |
|---|---|---|---|---|---|
| Majhi | Gurmukhi | MANJINDER (owner) | 2026-12-13 | OPEN/negation/ambiguity | in progress, 30/184 forms verified |
| Malwai | Gurmukhi | MANJINDER (owner) | 2026-12-13 | same | in progress, 30/184 forms verified |
| Doabi | Gurmukhi | MANJINDER (owner) | 2026-12-13 | same | in progress, 30/184 forms verified |
| Puadhi | Gurmukhi | MANJINDER (owner) | 2026-12-13 | same | in progress, 30/184 forms verified |
| Pothohari | Shahmukhi | MANJINDER (owner) | 2026-12-13 | same | in progress, 30/184 forms verified |
| Jhangochi | Shahmukhi | MANJINDER (owner) | 2026-12-13 | same | in progress, 30/184 forms verified |
| Hindko (separate track) | Shahmukhi | MANJINDER (owner) | 2026-12-13 | same | in progress, 30/184 forms verified |
| Saraiki (separate track) | Shahmukhi | MANJINDER (owner) | 2026-12-13 | same | in progress, 30/184 forms verified |
| Roman Punjabi | Roman | MANJINDER (owner) | 2026-12-13 | same | in progress, 30/184 forms verified |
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

## Owner-verified forms (2026-12-13)

Owner native check: pehle 10 proposed OPEN forms saare
**sahi** confirm hoye. Eh sirf ehna 10 forms di verification
hai — poori boli coverage da daava nahi, te >=2 speaker
protocol sign-off hale baki hai.

| # | Boli | Shabad | Matlab | Result |
|---|---|---|---|---|
| 1 | Majhi | ਇਹਨੂੰ | ਇਸਨੂੰ | sahi, owner-verified |
| 2 | Majhi | ਖੋਲ੍ਹ ਦੇ | open kar de | sahi, owner-verified |
| 3 | Malwai | ਏਹਨੂੰ | ਇਹਨੂੰ | sahi, owner-verified |
| 4 | Malwai | ਖੋਲ੍ਹਿਓ | ਖੋਲ੍ਹੋ | sahi, owner-verified |
| 5 | Doabi | ਖੋਲ ਦੇ | ਖੋਲ੍ਹ ਦੇ | sahi, owner-verified |
| 6 | Puadhi | ਓਪਨ ਕਰ ਦੇ | open kar de | sahi, owner-verified |
| 7 | Pothohari | ਇਸਨੂੰ | ਇਹਨੂੰ | sahi, owner-verified |
| 8 | Jhangochi | ਖੋਲ੍ਹ ਛੱਡ | ਖੋਲ੍ਹ ਦੇ | sahi, owner-verified |
| 9 | Hindko (separate track) | ਖੋਲ੍ਹਿਓ | ਖੋਲ੍ਹੋ | sahi, owner-verified |
| 10 | Saraiki (separate track) | ਖੋਲ੍ਹ ਡੇ | ਖੋਲ੍ਹ ਦੇ | sahi, owner-verified |

Owner check 2 (2026-12-13): agle 10 forms (11-20) vi saare
**sahi** confirm hoye.

| # | Boli | Shabad | Matlab | Result |
|---|---|---|---|---|
| 11 | Majhi | ਵਿਖਾ | dikha / show karo | sahi, owner-verified |
| 12 | Malwai | ਵਖਾ | ਵਿਖਾ | sahi, owner-verified |
| 13 | Roman Punjabi | dikha | ਵਿਖਾ | sahi, owner-verified |
| 14 | Majhi | ਮਿਟਾ ਦੇ | delete kar de | sahi, owner-verified |
| 15 | Roman Punjabi | mita de | ਮਿਟਾ ਦੇ | sahi, owner-verified |
| 16 | Shahmukhi | ایہنوں کھول دے | ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ | sahi, owner-verified |
| 17 | Shahmukhi | ایہنوں وکھا | ਇਹਨੂੰ ਵਿਖਾ | sahi, owner-verified |
| 18 | Shahmukhi | ایہنوں مٹا دے | ਇਹਨੂੰ ਮਿਟਾ ਦੇ | sahi, owner-verified |
| 19 | Majhi | ਨਾ ਖੋਲ੍ਹ | mat khol | sahi, owner-verified |
| 20 | Majhi | ਮਤ ਖੋਲ੍ਹ | ਨਾ ਖੋਲ੍ਹ | sahi, owner-verified |

Owner check 3 (2026-12-13): forms 21-30 vi saare **sahi**
confirm hoye.

| # | Boli | Shabad | Matlab | Result |
|---|---|---|---|---|
| 21 | Roman Punjabi | ehnu khol de | ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ | sahi, owner-verified |
| 22 | Roman Punjabi | eh file kholo | eh file open karo | sahi, owner-verified |
| 23 | Majhi | ਨਾ ਵਿਖਾ | mat dikha | sahi, owner-verified |
| 24 | Majhi | ਨਾ ਮਿਟਾ | delete na karo | sahi, owner-verified |
| 25 | Majhi | ਨਹੀਂ ਖੋਲ੍ਹਣਾ | nahi kholna | sahi, owner-verified |
| 26 | Majhi | ਕਦੇ ਨਾ ਖੋਲ੍ਹ | kabhi na khol | sahi, owner-verified |
| 27 | Majhi | ਬਿਲਕੁਲ ਨਾ ਖੋਲ੍ਹ | bilkul na khol | sahi, owner-verified |
| 28 | Roman Punjabi | ehnu na khol | ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ | sahi, owner-verified |
| 29 | Shahmukhi | ایہنوں نہ کھول | ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ | sahi, owner-verified |
| 30 | Majhi | ਕੀ ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇਵਾਂ? | sawaal, command nahi | sahi, owner-verified |

## Owner speaker coverage (2026-12-13)

Owner MANJINDER da apna bayan record hai: oh saariyaan
boliyaan aap bol lenda hai — har area vich reha hai te
study kiti hai. Coverage: Majhi, Malwai, Doabi, Puadhi,
Pothohari, Jhangochi, Hindko, Saraiki, Roman Punjabi,
Shahmukhi script. Is layi per-boli check ikalla owner hi
kar reha hai, har boli layi alag speaker labhan di lod
nahi is round vich. Protocol da >=2 speaker sign-off
rule record vich barkarar hai — dooja speaker final
sign-off vele hovega, owner coverage ohdi jagah daava
nahi kardi.

## Owner detailed review 31-130 (2026-12-13)

31-130 sirf mudhle (initial) test ne, pramanit (certified)
dataset NAHI. Owner galtiyaan/sudhaar:

- 31: ਨਾਖੋਲ੍ਹ galat, ਨਾ ਖੋਲ੍ਹ alag likhna hai.
- 32: ਨਾ ਕਰੀਂ manahi (prohibition) hai.
- 39: ਫਲਾਣਾ placeholder hai, asli shabad nahi — unknown
  test layi hi hai.
- Kholho spelling galti 52/69/74/88/107/126: ਖੋਲ੍ਹਓ/ਖੋਲਓ
  di thaan sahi ਖੋਲ੍ਹੋ; 74 ਖੋਲਣਾ di thaan ਖੋਲ੍ਹਣਾ.
- Roman lipi hai, boli nahi — boli te lipi alag field.
- Malwai/Doabi/Puadhi pehchan kamzor: roop zyada miyari
  ne, boli de nishan ghatt ne.
- Pothohari 96-114 dubara jaanch; ਇਸਨੂੰ di thaan ਇਸ ਕੀ
  wala roop jaanchna hai.
- Jhangochi sirf ਛੱਡ laa ke nahi banda; asli roop chahide.
- Command kism alag rakho: conditional, scheduled,
  reported, correction context, sawaal, unclear.
- ਮਤ Hindi-Punjabi hai, khalis boli roop nahi.
- ਹਟਾ (remove) delete (ਮਿਟਾ) ton alag intent hai.

Dataset rule: har vaak de field alag — mool (original),
miyari (standard), boli, lipi, arth, intent, execution.
Sudhaari list: `compiler/tests/fixtures/dialect-owner-review-31-130.tsv`
(100 vaak, owner note samet; mudhla test, pramanit nahi).

## Dobara start-to-end list (owner order 2026-12-13)

Owner order: start to end dobara, ghatto-ghatt 2000 forms.
Tayyar: `compiler/tests/fixtures/dialect-forms-2560.tsv` —
**2560 forms**, har boli 320 (Majhi, Malwai, Doabi, Puadhi,
Pothohari, Jhangochi, Hindko alag, Saraiki alag), 40 intent
kism (open/show/delete/hata alag, negation, sawaal,
conditional, scheduled, reported, correction, unclear,
honorific, code-switch), lipi alag field (Gurmukhi 1280,
Roman 640, Shahmukhi 640 — Roman lipi hai boli nahi).
Har vaak field alag: mool, miyari, boli, lipi, arth,
intent, execution. Boli nishaan: Malwai ਵਖਾ/ਏਹਨੂੰ/ਬਈ,
Doabi ਖੋਲ/ਦਿਖਾ/ਪਿਆ, Puadhi ਏਥੇ-ਓਥੇ/ਹੈਗਾ, Pothohari
اس کی/تساں/کریساں, Jhangochi چھڈ/ہنڑ/اساں, Hindko
دکھا/اسنوں, Saraiki ڈے/ہنڑ. Eh PROPOSED forms ne owner
review layi — pramanit dataset NAHI, verified sirf pehle
30 forms ne.

## NPUD dictionary naal sudhaar (owner zip 2026-12-13)

Owner ditta `Nirmal-Punjabi-Unified-Dictionary-v0.1` zip
(sha256 abdf79f376728e1f4b7ff6d57080241913285274b43e6af28432a3fd594ea434,
andar SHA256SUMS saare OK) per-boli/dialect layi vartna hai.
Dictionary sach: 330 records (279 editorial seed, 9
Wiktionary sample CC BY-SA, 2 Mahan Kosh paraphrase, 40
ASJP CC BY), production-approved 0, Malwai/Doabi/Puadhi/
Jhangochi verified corpus import NAHI hoya, Roman/Shahmukhi
forms candidate ne. ASJP lookup vich nahi vartya.

2560 list is naal sudhaari: har vaak vich dictionary_match column add. Shabad match 8964/12120 = 74.0%; na-mile 69 alag
shabad zyada pronoun/boli nishaan ne (ਓਹਨੂੰ, اے, نہ, ڈے,
ਹੋਵੇ, ਵਾਲੀ) — dictionary gap, boli roop galat da saboot
nahi. Shahmukhi کھول layi dictionary candidate کھولھ
(seed:265) note kitta, mool barkarar. Dictionary content
repo vich copy NAHI kitta (license/provenance alag layer),
sirf reference/locator rakhe ne. List hale PROPOSED hai,
pramanit nahi; verified sirf pehle 30 owner forms.

Owner order: eh saari dictionary hai, is naal check karo,
jithe galtiyaan miln add ya replace vi kar sakde ho.
Kitta: Shahmukhi کھول -> کھولھ replace 272 forms (dictionary
seed:265 candidate, mool note samet); dictionary-attested
12 hor verb add (ਬੰਦ ਕਰ, ਲੱਭ, ਖੋਜ, ਭਾਲ, ਪੜ੍ਹ, ਲਿਖ, ਬਣਾ,
ਰੱਖ, ਕੱਢ, ਦੇਖ, ਵੇਖ, ਮੇਟ) har boli/lipi vich 192 forms.
Kul hun **2752 forms**, phrase-aware shabad match
9536/12720 = 75.0%. Na-mile shabad zyada pronoun/boli
nishaan ne jo dictionary vich hai hi nahi — ohna nu
dictionary de kehn te badleya NAHI, boli roop owner
review te nirbhar hai.

## Handoff v0.2 audit apply (owner files 2026-12-13)

Owner naveen files: master prompt + handoff v0.2 zip
(audit, review_queue, dictionary). SHA256SUMS saare OK,
audit scripts dobara chala ke PASS verify kitta
(structural invariants; linguistic verification nahi).
Audit sach: 2560 rows vich sirf 1869 alag mool, 152 alag
miyari, 150 token (81 dictionary exact match, 69 nahi),
128 mixed-script rows, 32 mool / 80 rows intent collision.
Apply kitta: har form vich audit_flags + review_status
PROPOSED column, lipi detected script naal sudhaari
128 rows (Gurmukhi+Roman / Gurmukhi+Shahmukhi code-switch).
Flag ginati: regional expert review 1472, shared across
varieties 1036, clause scope 448, relative date 192,
compound naturalness 192, location-loss 160, mixed script
128, dialect-marker-not-intent 128, intent collision 80,
placeholder 64, tense/aspect 64, polite-vs-imperative 64,
subject/clause change 48, future-not-progressive 24.
Koi form execution authority nahi dinda; verified sirf
pehle 30 owner forms, baki review_queue vich ne.

Master prompt baki kamm jaari: intent collision sudhaar —
boli-marker-open/show intent label open/show vich badle
128 rows (boli nishaan metadata hai, intent nahi);
collision forms 32/80 rows ton **0** ho gaye. Compiler
integration test add: `compiler/tests/dialect_forms_audit.rs`
2752 rows field/safety invariant (sawaal/shart/taali/
reported/unclear/negation kadey act nahi, delete/hata
confirm) + Majhi Gurmukhi subset asal intent resolver
naal check — test PASS (1/1). Baki: owner/native review
2752 vichon 30 verified, bulk dictionary import license
gate, PR merge approval.

Owner review record (2026-12-13): naveen file pehli naal
100% ikko hai, 2560 vaak, naveen kujh nahi. Complete
dictionary FAIL, production NOT APPROVED, final approve
NAHI karna. Sudhaar round 2 kitta: lipi galat 128 pehlan
sudhaari, intent alag 80 collision 0, boli-intent 128
metadata, vaak banatar compound 192 natural roop
(kar aux hataya), kaal tense/aspect 64 statement label,
bhavikh progressive 24 statement-future label, karta
subject 48 confirm-lazmi label. Mahir jaanch 1280 rows
hale pending hai — oh owner/native review bina band
nahi hovegi. Unique mool hun 1824, collision 0, dataset
test PASS dobara. Status PROPOSED barkarar.

Round 2 review (owner file 2026-12-13): verdict proposed
corpus rakho, production approve NAHI. Normalization
conflicts 129 groups / 368 rows sudhaare: raw_original
alag immutable field (664 rewrites record), corrected_
surface alag, canonical_normalization alag (kar aux
hataya), conflict groups hun **0**. Shared forms layi
boli_candidates column (ik boli zor naal nahi), split
canonical group hisaab naal (152 group, train 2304 /
review 448, leakage rok). Dataset test PASS dobara.
Status PROPOSED, final approve nahi.

Round 3 correction (owner 2026-12-13): production NOT
APPROVED barkarar. Mool vaak 424 badle si — mool hun
raw_original column vich barkarar hai, sudhaar
corrected_surface alag column vich hai, mool overwrite
nahi hunda. Arth badal sudhaar: thaan/location 160
canonical vich ethe/othe wali barkarar, karta/subject
48 canonical vich haiga/asaan/tusaan barkarar, kaal
miyari 24 future canonical reha ton karesaan. Roman
banatar sudhaar corrected_surface vich hai, raw alag.
Canonical group 242, split train 2302 / review 450,
normalization conflict 0, test PASS. PROPOSED corpus.

Fix kit v0.4 (owner 2026-12-13): consolidated master hi
current editorial master hai, sha256 6289996b...444
verify, build_master.py dobara chala ke 31 assertions
PASS. 2752 rows: proposed normalization 2420, held 332
(canonical khaali, guess nahi), split development_only
872 / review 1880, group 242, runtime executable 0,
gold eligible 0, native verified 0. Sudhaar record:
light-verb regression 208, Roman imperative 48, spatial
160, now-emphasis 80, actor clause held 64, haiga 16,
future 24, chhadd scope held 228. Fixture hun master
projection hai, dataset test PASS. Production NOT
APPROVED, proposed corpus hi hai.
