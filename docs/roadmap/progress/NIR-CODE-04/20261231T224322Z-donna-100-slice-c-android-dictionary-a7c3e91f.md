# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: TESTED
- UTC date/time: 2026-12-31T22:43:22Z
- Worker and role: Donna slice C worker (Android + dictionary 100% conversion)
- Unique attempt/event ID: a7c3e91f
- Prior/superseded/reopened event paths: none; append-only, supersedes nothing
- Scope / acceptance slice: 100% conversion slice C per owner plan; Nirmal replacements + differential parity gates, no deletion without gate pass
- Dependencies and evidence paths: dictionary/NIRMAL_CONVERSION.md, mobile/android/APK_PACK_NIRMAL.md
- Base SHA: 6e4d6dab1fa8f948e468c42e502a56cb57a0451c
- Tested exact SHA: branch head of this PR (CI exact head)
- Branch / PR: donna/100-slice-c-android-dictionary (draft)
- Integrated main SHA (required for COMPLETE): not applicable, not COMPLETE
- Test environment: Linux x86-64 host, pure kit rebuilt from pinned seed, no emulator/device (not claimed)
- Approval references: owner 100% order 2027-01-01; draft PR only, no merge/publish/spend/flash

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Dictionary seed CLI parity | npud.nirmal summary/export-jsonl/lookup vs npud.py byte-identical | identical (310 B summary, 169639 B export, 5+ lookups incl Shahmukhi/whitespace) | dictionary.yml differential step |
| Pin rejection | mutated seed.tsv rejected, empty stdout | exit 1, 0 bytes | dictionary.yml step |
| Streaming SHA-256 | FIPS vectors + 1M x a, exit 42 | exit 42 | sha256_stream_test.nirmal |
| APK verify report parity | driver vs apk_pack.py verify identical incl sha256 line | identical, VERIFY_OK exit 0 | pure-kit.yml step |
| Mutation failure | mutated lib byte / truncated APK fail both | exit 1 VERIFY_FAIL both | pure-kit.yml step |
| Regression | dictionary 53 tests, apk_pack 15 tests, android Nirmal tests exit 42 | all pass | local + CI |

## Gate results

INCOMPLETE for 100%: 27 foreign code files in mobile+dictionary
at base, none deleted in this change because tracked callers
remain. Blockers named in dictionary/NIRMAL_CONVERSION.md:
audit-corpus, SQLite writer, TLS/Wikidata client, bzip2,
hosted binary file IO, general ARM64 .so backend (compiler
cross slice). Signing boundary exact: SDK apksigner + owner
keystore external, unsigned reported. No emulator/device claim.

## Review and next action

Independent second-check + Codex/owner review of draft PR.
Next slices in dependency order per ledger. Do not merge
without owner approval.
