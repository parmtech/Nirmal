# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: IN_PROGRESS
- UTC date/time: 2027-01-01T20:00:00Z
- Worker and role: Donna (Muse subagent), continuation of PR #574
- Unique attempt/event ID: 20270101T200000Z-donna-100-slice-c4-continue-expansion-sqlite-p384
- Prior/superseded/reopened event paths: docs/roadmap/progress/NIR-CODE-04/20270101T160000Z-donna-100-slice-c4-android-dictionary.md
- Scope / acceptance slice: expansion audit-corpus, complete build-sqlite/sqlite-lookup, ECDSA P-384/SHA-384 chain + live Wikidata fetch-entity, import differential (wiktextract/wikidata/rights/atomicity), Android callback slot parity, delete-27 gate audit. Draft only.
- Dependencies and evidence paths: PR #574 head a844a74; dictionary.yml, wikidata-pilot.yml, android-emulator.yml
- Base SHA: a844a74a3eddbfe3ecbe062176ab88e8f021f4be
- Tested exact SHA: local uncommitted tree on a844a74 (exact-head CI owed after push)
- Branch / PR: muse/100-slice-c4-android-dictionary-continue / PR #574 (draft, stacked #571)
- Integrated main SHA (required for COMPLETE): n/a (not complete)
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux sandbox, pure-kit driver rebuilt from pinned seed seed-20261231-48bd34b (asset sha256 b386628a... verified), Python 3 + sqlite3 oracle, OpenSSL fixture generation. No emulator/device run in this slice.
- Approval references (only when required): owner resumed Nirmal 2026-12-30; draft only, no merge/publish/spend.

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Expansion audit-corpus parity | `npud $B expansion-audit compiler/tests/fixtures/dialect-forms-2752.tsv` vs `python3 dictionary/npud_expansion.py audit-corpus`, byte-identical | PASS, cmp identical, 235186 bytes; also first-200-lines non-pinned corpus identical; seed audit identical | dictionary.yml diffs added |
| Complete build-sqlite parity | `npud $C complete-build-sqlite` vs Python DB: sqlite3 integrity/foreign_key, exact rows metadata/senses/forms/form_review, exact schema | PASS integrity ok, FK [], all tables + schema exact; Nirmal image 868352 B/212 pages sha256 f3992dd6..., Python 864256 B/211 pages (layout divergence stated); overwrite refused rc=1 | dictionary.yml oracle added |
| Complete sqlite-lookup parity | 8 queries (ਕੱਲ੍ਹ KHOLHNA ਦੇ bai bana unlisted-filename.txt ਖੋਲ੍ਹਣਾ ਸਫ਼ਾ) on both DBs vs Python | PASS byte-identical all 8 on both DBs | dictionary.yml diffs added |
| ECDSA P-384/SHA-384 chain | cert_verify_test with OpenSSL P-384 root->intermediate->leaf (ecdsa-with-SHA384), verify_chain + CertificateVerify 0x0503, wrong host/scheme fail | PASS rc=42 (3.3 s); SHA-384 IV, P-384 constants, secp384r1/ecdsa-SHA384 OIDs, tls13 offers 0x0503 (ClientHello 184->186, tls13_test rc=42) | lib/net/cert_verify.nirmal, cert_verify_test.nirmal |
| Live Wikidata fetch route | `npud_wikidata_offline fetch-entity LID ANCHOR_DER UNIX_TIME RESOLVER OUT` over Nirmal HTTPS (P-384 chain to ISRG Root X1), receipt {id,lastrevid,request_url,response_bytes,response_sha256}, refuse overwrite | Implemented + builds; sandbox direct UDP/TCP blocked (EPERM on sendto, strace) so live proof is CI-only: wikidata-pilot.yml fetches all six pilot lexemes and verifies receipt vs raw bytes/entity. NOT yet run | dictionary/npud_wikidata_offline.nirmal, wikidata-pilot.yml |
| Import differential | Python-vs-Nirmal: two-source, wiktextract (5 tracks/redirect/outside/unindexed), wikidata-lexeme, 6 rights rejections, duplicate records/source/JSON-key, malformed JSON, no-overwrite, limit/injection/limit-0; summary+lookup JSON equal, DB tables exact | PASS all (FAILS: []); found+fixed non-ASCII query echo bug (ਟੁਕੜਾ lone UTF-8 byte) in npud_import.nirmal | dictionary.yml import differential step |
| Android lifecycle parity | arm64_activity callbacks vs payload_shell.c set; store-offset asserts in test | PASS rc=42; fixed slot bug (windowDestroyed/input were at Resized/Redraw/WindowDestroyed slots 8/9/10, now 10/11/12) and added onNativeWindowResized (8) + RedrawNeeded (9) redraw stubs: eleven callbacks | mobile/android/arm64_activity.nirmal + test |
| Emulator evidence | run 53083795667 (head 7d2f6d5) boot step | Still in_progress at recheck, boot step >25 min: unbounded `adb wait-for-device`. Workflow hardened (timeout 120, emulator pid check, log artifact). No emulator proof claimed | android-emulator.yml |
| Delete-27 gates | per-file differential/clean-route/no-caller/test-count/second-check audit | Deleted 0/27: every production foreign file still has tracked callers (workflows/Python imports/C build scripts) and the 8 dictionary tests + test_apk_pack.py are the parity oracle (deleting drops test count). No group passes all gates | caller audit in PR body |
| Regression second-check | Python dictionary tests; sqlite writer test; cert/tls13 tests | PASS 53 tests OK (staging scale 10000/10000/20000); sqlite rc=42; cert rc=42; tls13 rc=42 | local run 2027-01-01 |

Dictionary editorial data untouched: executable 0, production not approved,
owner boli verification untouched. No .tsv changes.

## Gate results

G1-G7: IN_PROGRESS. Exact-head CI (dictionary/pure-kit/wikidata-pilot live
fetch) owed after push. Emulator run owed on new head (manual dispatch).
Real-phone proof owed. Batch/catalog/dump live acquire + lexical metrics
still owed (fetch-entity is the live route proof, not full acquire).
Import bounds remain (sources 4, entries 512, senses 1024, forms 2048).
Complete-sqlite atomic publication weaker than Python temp+hard-link
(existence check then direct write); DB layout differs, contents exact.
Sqlite-lookup ordering bound: first-appearance from forms rowid order.

## Review and next action

Independent second-check: local reruns above; exact-head CI after push is
the independent check. Next: push to PR #574 draft branch, dictionary +
pure-kit CI, dispatch wikidata-pilot (live fetch) and android-emulator
(manual) on exact head, then batch/catalog/dump acquire + lexical metrics,
then re-audit delete-27 gates. Overall INCOMPLETE.
