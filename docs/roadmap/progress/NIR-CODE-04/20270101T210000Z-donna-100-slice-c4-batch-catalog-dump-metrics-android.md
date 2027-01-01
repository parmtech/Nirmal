# NIR-CODE-04 — 100% slice C4 cont.: batch/catalog/dump bounded, lexical metrics, Android payload parity, caller retirement

Base PR #574 head `e61b8d6` (stacked #571). Draft only, no
merge/publish/spend. Owner boli verification untouched;
dictionary editorial executable 0, production not approved.

| Item | Evidence | Result |
|---|---|---|
| Batch bounded | `decode-batch`/`fetch-batch` 1-20 IDs, exact-set, int64 `lastrevid`, partition; fixture L8370/L2 accepted + L3 quarantined, revs 2300000001-3, missing-ID rc=1; differential vs Python `decode_batch`/`partition` in `dictionary.yml` | PASS fixture; live 6-pilot batch in `wikidata-pilot.yml` dispatch on this head |
| Catalog bounded | streaming SPARQL scan (no DOM node bound); 10,001-ID fixture 779,030 B, `catalog=10001 capped=true`, sorted exact vs Python `parse_catalog`, duplicate rc=1; `discover` same scanner | PASS fixture; live `fetch-catalog` limit 1001 in pilot dispatch (full 10001 live not claimed) |
| Dump bounded | `dump-bz2` compressed <=8,388,608 B, line <=262,144 B, streaming bzip2; fixture scanned=3 target=2 accepted=1 quarantined=1, truncated rc=1; `dump-verify` <=16,777,216 B exact size+SHA-1, bad SHA-1 rc=1 | PASS bounded; full 498,895,044 B dump extraction NOT claimed (hosted binary read cap 256 MiB, chunked file IO owed) |
| Lexical metrics | `npud complete-metrics` vs Python `lexical_metrics`, two staging fixtures parsed-equal (distinct keys, baseline overlap, scripts, gloss languages, form IDs, held keys, corpus 2752 rows raw 12720/corrected 12556 tokens) | PASS bounded staging DBs (SQLite reader bounds) |
| Android payload parity | `arm64_activity.nirmal` emits `libnirmal_shell.so`: 11 callbacks, lifecycle/window/input/frame/motion (float coords)/key/Back-finish forwarding to `libnirmal_mobile.so`, tap colour/bars, `NirmalPayload` logcat; ELF DT_NEEDED libandroid+liblog+libnirmal_mobile, SONAME libnirmal_shell.so, 40 JMPREL imports exact, PLTGOT 32856, PLTRELSZ 960; arm64 test exit 42 | PASS host/ELF; emulator = manual workflow dispatch on this head; real-phone NOT claimed |
| ELF builder | `aarch64_so.nirmal`: imports cap 16->64, third DT_NEEDED | PASS (existing output preserved when unused) |
| Caller retirement | `android-emulator.yml`, `pure-kit.yml`, `payload/build_payload_apk.sh` build shell from Nirmal; no tracked executable caller of `payload_shell.c` remains (grep audit, historical progress/docs only) | PASS |
| Delete-27 gates | per-file differential/clean-route/no-caller/test-count/second-check | Deleted 1/27 (`mobile/android/payload/payload_shell.c`); foreign remaining 26 = dictionary Python 16 (oracle + pilot import callers) + Android 10 (apk_pack/test, native_activity+test, sample C/header/test, 3 shell scripts) |

Remaining, exact: full dump chunked IO; live catalog 10001
proof; dictionary Python oracle/import caller retirement;
Android remaining 10 gates; real-phone proof; editorial
production approval (owner). Overall 100% INCOMPLETE.
