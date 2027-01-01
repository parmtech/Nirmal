# NIR-CODE-04 — 100% slice C4 cont. 2: chunked dump IO, live catalog 10001, caller retirement, Android deletions

Base PR #574 head `2644ed9` (foreign 26, deleted 1, CI all
success). Draft only, no merge/publish/spend. Owner boli
verification untouched; dictionary editorial executable 0,
production not approved.

| Item | Evidence | Result |
|---|---|---|
| Chunked file IO | new hosted primitive `nirmal_bin_chunk(path,len,offset,cap,out)` in `hosted-runtime.S` (appended, old offsets unchanged), regenerated `hosted-runtime.nirmal` (decode == assembled .text, reloc sites exact), emitter builtin `ਬਾਈਨਰੀਫਾਈਲਟੁਕੜਾ`, backend index 40, `binary_io` `ਪੜ੍ਹੋਟੁਕੜਾ`; local C harness tail/EOF/past/missing/neg-offset/cap0 exact | PASS local asm; CI builds on this head |
| Dump chunked | `dump-verify`/`dump-bz2`/`sha1` stream 64 KiB chunks, total <=1 GiB, whole-file SHA-1 even after bz2 stream end; dictionary CI: >16 MiB (20,000,000 B) verify+sha1 vs hashlib, 3000-entity dump scanned/target/accepted=3000 | PASS differential in dictionary.yml; full 498,895,044 B pinned dump = `wikidata-dump.yml` dispatch on this head |
| Live catalog 10001 | HTTPS response bound 1 MiB -> 2 MiB (`hc_resp` 2097152); pilot + catalog workflows fetch-catalog limit 10001, receipt/catalog/capped/sorted verified | dispatch proof on this head (not claimed until run success) |
| Dictionary caller retirement | pilot/batch/catalog/dump workflows call Nirmal routes only; no Python dictionary tool caller in workflows | PASS grep audit; Python 16 remain as dictionary.yml oracle + unit tests only, delete gate NOT passed |
| Android delete gates | apk_pack callers retired to `apk_pack_cli` (pure-kit build/verify/mutated, emulator verify), manifest golden sha256 `8411711e...` pinned, cross tests structural zip checks (36 tests OK local), native_activity/build_sample no tracked callers, replacements arm64_activity + lifecycle/pack/verify Nirmal tests | Deleted 5: `apk_pack.py`, `test_apk_pack.py`, `native_activity.c`, `native_activity_test.c`, `build_sample.sh`; foreign 26 -> 21 (dictionary 16 + Android 5) |

Remaining, exact: dictionary Python 16 golden-fixture
oracle conversion; Android 5 (payload/sample shell +
hello C sample, NDK layout proof/signing glue);
real-phone proof; editorial production approval (owner).
Overall 100% INCOMPLETE.
