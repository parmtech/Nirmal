# Dictionary + Android 100% conversion ledger (slice C)

Base main `6e4d6da`. Owner rule: 100% matlab 100%, no foreign
dependency left unowned; delete only when the parity gate
(tests-first golden, differential identical outputs, clean
route, no tracked caller, second-check) passes for that group.

## Slice C inventory (exact, base)

Foreign code in `mobile/` + `dictionary/`: **27 files**
(dictionary Python 16 = 8 tools + 8 tests; Android Python 2,
C/header 6, shell 3). Plus CI YAML config
(`dictionary.yml`, `android-emulator.yml`, wikidata-*.yml),
`.tsv`/`.json` dictionary data and `AndroidManifest.xml`:
config/data, listed separately from code, never hidden.

## Converted in this change (Nirmal replacements created)

- `dictionary/sha256_stream.nirmal` — streaming SHA-256
  (FIPS 180-4), because `crypto_chain.nirmal` caps input at
  1024 bytes and pin/APK hashing needs whole files.
  Acceptance `dictionary/sha256_stream_test.nirmal` exit 42:
  empty, `abc`, 56-byte FIPS vector, slice feeding, invalid
  byte/range fail-closed, 1,000,000 x `a` streamed.
- `dictionary/npud.nirmal` — seed dictionary CLI parity with
  `npud.py`: `summary`, `lookup TEXT`, `export-jsonl`
  **byte-identical** to Python (279 senses, 274 headwords,
  705 alias links, 958 normalized keys, 26 ambiguous),
  including SHA-256 pin rejection of mutated seed (exit 1,
  empty stdout), sense-id identity, script validation,
  gloss matching. Differential gate in `dictionary.yml`.
- `mobile/android/apk_verify_driver.nirmal` — verify report
  parity with `apk_pack.py verify`, including the sha256
  line Nirmal lacked: report **byte-identical** on the
  Nirmal-built sample APK (66389 bytes, sha256
  `1722c290...`), mutated lib byte and truncation fail in
  both (exit 1, `VERIFY_FAIL`). Gate in `pure-kit.yml`.
  `apk_verify.nirmal` gained entry/signed-kind getters;
  v1 vs v2 signing presence now distinguished.

## Not deleted yet, and why (gate not passed)

Nothing is deleted in this change. Deleting now would break
tracked callers; each group below names its blocker and the
smallest next step. This is INCOMPLETE for 100%, honestly.

### Dictionary Python (16 files remain)

- `npud.py`: `audit-corpus` (2752-row gap audit, sorting +
  reporting) not yet in Nirmal; also imported by every other
  dictionary tool. Next: corpus audit in `npud.nirmal`.
- `npud_expansion.py`, `npud_complete.py`: v0.3/v0.4 views;
  complete also writes a **SQLite** snapshot — Nirmal has no
  SQLite file-format writer yet. Next: summary/export parity
  first, then own SQLite writer or owner decision on format.
- `npud_import.py`: staging/manifest validation, SQLite.
- `npud_wikidata*.py` (4): live HTTPS to Wikidata — Nirmal
  has no TLS/HTTP client yet (network service is external,
  named; the client must become Nirmal). Dump tool also
  needs bzip2 decompression in Nirmal.
- `test_npud*.py` (8): stay as the oracle until each tool's
  Nirmal replacement passes; test count must not drop
  (baseline 53 dictionary tests, all passing).

### Android Python/C/shell (11 files remain)

- `apk_pack.py` + `test_apk_pack.py` (15 tests): binary-file
  CLI; Nirmal drivers take hex text because hosted file IO
  is UTF-8 text, not binary. Next: binary file IO facility
  in hosted Nirmal, then CLI parity and deletion gate.
- C: `native_activity.c` + test, `payload/payload_shell.c`,
  `sample/hello_native.c`, `sample/hello_core.h` + test.
  Nirmal equivalents exist for logic (`hello_core.nirmal`,
  `shell.nirmal`, `mobile.nirmal`, lifecycle test) and a
  fixed-sample NativeActivity APK generator
  (`mobile/android/native/`), but not a general
  source-to-`.so` Android backend with the wider
  sensor/queue/logging ABI. That depends on the compiler
  cross slice (AArch64 frontend in Nirmal). Next: general
  ARM64 `.so` emission from Nirmal mobile modules.
- Shell: `build_sample.sh`, `payload/build_payload_apk.sh`,
  `sample/build_signed_test.sh`: orchestrate clang/NDK,
  `aapt2`, `zipalign`, `apksigner`. Next: Nirmal driver
  orchestration once the `.so` route is Nirmal; SDK tools
  below remain external.

## Unavoidable boundaries (named, exact)

- **Signing**: SDK `apksigner` + owner keystore. No signing
  material in tree; unsigned is reported, never hidden.
  Cryptographic signature verification is apksigner's job.
- **Android platform**: `libandroid.so` NativeActivity/input/
  window APIs, platform loader and OS are Android's, called
  through the public ABI — not code in this repo.
- **CI YAML**: GitHub Actions config format; steps run
  Nirmal programs, the YAML itself is platform config.
- **Data**: dictionary `.tsv`/`.json`, `AndroidManifest.xml`
  samples — data/config, not code.
- **Wikidata service**: external CC0 data source; the client
  code must still become Nirmal (TLS blocker above).
- **Seed ancestry**: first seed built via the old route;
  provenance, not a build dependency of these tools.

## Baseline counts (base main, before this change)

- Dictionary Python tests: 53 ran, OK.
- `test_apk_pack.py`: 15 ran, OK.
- Android Nirmal tests in pure-kit gate: build/deflate/
  lifecycle/pack/test/verify + hello_core, exit 42 each.

## Slice C2 (stacked on #567): own bzip2/SQLite/TLS/ARM64

Created, each with differential parity tests wired in CI
(dictionary.yml / pure-kit.yml), deleted 0 of 27:

- `lib/compress/bzip2.nirmal` — full bzip2 decompressor
  (Huffman groups/selectors, MTF, RUNA/RUNB, inverse
  BWT, RLE1, block + combined CRC) vs Python bz2 vectors
  (empty/1B/text/4200B/all-bytes/runs), mutated/truncated/
  trailing/cap fail closed. Bounded input 8192 / output
  16384: a real lexeme dump needs streaming + larger
  buffers before `npud_wikidata_dump.py` can go.
- `lib/storage/sqlite.nirmal` — SQLite file writer +
  structural reader (header, schema B-tree, table
  leaf/interior B-trees, varint/record, NULL/int/TEXT).
  CI oracle: real sqlite3 opens the emitted image,
  integrity_check ok, exact 2+300 rows. No overflow
  pages, no index B-trees (PRIMARY KEY autoindex still
  owed), so `npud_complete.py`/`npud_import.py` stay.
- `lib/net/tls13.nirmal` — TLS 1.3 record protect/
  unprotect, ChaCha20-Poly1305 (RFC 8439 vector),
  HKDF/HKDF-Expand-Label (RFC 5869 + 8448 vectors),
  ClientHello builder, ServerHello parser. X25519,
  certificate verification, handshake machine and
  sockets still owed; no live HTTPS claimed, wikidata
  Python stays.
- `mobile/android/arm64_activity.nirmal` — AArch64
  encoder + ANativeActivity_onCreate installing the
  nine callback slots hello_native.c installs, packaged
  via `aarch64_so.nirmal`. Callback window/input/logging
  behaviour (libandroid DT_NEEDED/PLT) still owed; C
  shell stays, no device run claimed.

Foreign count in mobile+dictionary remains 27 files;
deletion gate (parity + no tracked caller + clean route)
passes for none of the 27 yet. Overall INCOMPLETE.

## Slice C3 (stacked on #570): X25519, large bzip2,
## SQLite overflow/index, Android DT_NEEDED/PLT

Created/extended, each with differential parity tests
wired in CI (dictionary.yml / pure-kit.yml), deleted
0 of 27:

- `lib/net/x25519.nirmal` — X25519 Montgomery ladder
  (radix-2^16 limbs, clamping, small-order rejection)
  vs RFC 7748 vectors. Certificate verification,
  handshake machine and sockets still owed: hosted
  net hooks are loopback-only (no DNS/non-loopback),
  so no live HTTPS is claimed; wikidata Python stays.
- `lib/compress/bzip2.nirmal` — caps raised: input /
  block / output 262144, selectors 18432, multi-block
  200000-byte level-1 stream byte-exact in test.
  Chunked block-at-a-time output draining for a full
  dump still owed; dump Python stays.
- `lib/storage/sqlite.nirmal` — overflow pages (table
  + index local-payload formulas, chains) and index
  B-trees (leaf 10 / interior 2, divider entries,
  autoindex schema NULL sql). CI oracle: real sqlite3
  integrity_check ok, 121-row PRIMARY KEY table,
  10000-byte overflow body exact, index used in plan.
  Dictionary snapshot logic itself (expansion/
  complete/import tool behaviour) still Python.
- `compiler/native/aarch64_so.nirmal` +
  `mobile/android/arm64_activity.nirmal` — DT_NEEDED
  libandroid.so, undefined imports, DT_PLTGOT/JMPREL
  R_AARCH64_JUMP_SLOT, PLT stubs; window-created
  callback locks/unlock-posts via PLT. CI parses the
  emitted .so ELF dynamic/JMPREL exactly. Input
  queue, logging, drawing, device run still owed;
  C/shell stays.

Foreign count in mobile+dictionary remains 27 files;
deletion gate passes for none yet: dictionary tool
logic (audit/expansion/complete/import/wikidata
x4 + tests), apk_pack binary-file CLI (hosted IO is
UTF-8 text), Android C/shell behaviour above.
Overall INCOMPLETE.

## Update (PR #574 cont.): batch/catalog/dump/metrics + payload shell

- Bounded Nirmal routes now exist and are differential-gated
  in `dictionary.yml`: `decode-batch`/`fetch-batch` (1-20 IDs,
  exact-set, int64 revisions, accepted/rejected partition),
  streaming `catalog`/`discover` (full 10,001-ID fixture,
  779,030 B) + live `fetch-catalog` (SPARQL, limit 1-10001;
  pilot live proof bounded at 1001), bounded `dump-bz2`
  (compressed <=8 MiB, line <=256 KiB) + `dump-verify`
  (<=16 MiB). Full 498,895,044 B dump extraction is NOT
  claimed: hosted binary read cap 256 MiB, chunked file IO
  still owed. Dictionary Python 16 stay: `dictionary.yml`
  oracle + pilot import caller remain, delete gate not passed.
- `npud complete-metrics` lexical metrics parity vs Python
  `lexical_metrics` on bounded staging DBs (differential in
  `dictionary.yml`). Editorial executable 0, production not
  approved, owner boli verification untouched.
- Android payload shell parity: `arm64_activity.nirmal` now
  emits `libnirmal_shell.so` forwarding lifecycle/window/
  input/frame/motion/key/Back to `libnirmal_mobile.so`
  (40 imports, DT_NEEDED libandroid+liblog+libnirmal_mobile).
  Callers retired in `android-emulator.yml`, `pure-kit.yml`
  and `payload/build_payload_apk.sh`; `payload_shell.c`
  deleted (1/27). Foreign remaining 26 (dictionary 16 +
  Android 10). Real-phone proof still owed; emulator proof
  is the manual workflow run on this head.

## Update (PR #574 cont. 2): chunked dump IO, live catalog 10001, caller retirement

- Chunked file IO: new hosted primitive `nirmal_bin_chunk`
  (asm + regenerated `hosted-runtime.nirmal`, byte-identical
  decode check; emitter builtin `ਬਾਈਨਰੀਫਾਈਲਟੁਕੜਾ`, backend
  index 40, `lib/io/binary_io.nirmal` `ਪੜ੍ਹੋਟੁਕੜਾ`).
  `dump-verify`/`dump-bz2`/`sha1` stream 64 KiB chunks,
  total <= 1 GiB; full 498,895,044 B pinned dump is in
  range. `wikidata-dump.yml` now runs Nirmal chunked
  verify + full scan (dispatch proof on this head);
  dictionary CI gates >16 MiB verify/sha1 + 3000-entity
  dump differential.
- Live catalog 10001: HTTPS response bound 1 MiB -> 2 MiB;
  pilot + catalog workflows fetch at limit 10001 and verify
  receipt/catalog/sorted IDs (dispatch proof on this head).
- Dictionary caller retirement: pilot/batch/catalog/dump
  workflows no longer call Python dictionary tools (Nirmal
  fetch-batch/fetch-catalog/dump routes). Dictionary
  Python 16 remain ONLY as `dictionary.yml` differential
  oracle + their own unit tests; delete gate still not
  passed for them (golden-fixture conversion owed).
- Android delete gates: `apk_pack.py`, `test_apk_pack.py`,
  `native_activity.c`, `native_activity_test.c`,
  `build_sample.sh` deleted (callers retired to
  `apk_pack_cli` in pure-kit/emulator, cross tests to
  structural zip checks, manifest golden sha256 pinned).
  Foreign remaining 21 (dictionary 16 + Android 5:
  payload/sample shell scripts + hello C sample, NDK
  layout proof + signing glue). Real-phone proof owed.
  Editorial executable 0, production not approved.

## Update (PR #574 cont. 3): golden fixtures, dictionary 16 + Android 5 deleted

Base head `6c4a115`: foreign 21, CI green (dictionary,
pure-kit, pilot, catalog, dump; emulator on `1129251`),
full pinned dump proven. Delete gates now pass for all 21:

- Dictionary Python 16 deleted (8 tools + 8 tests).
  Golden-fixture conversion first: outputs generated from
  the Python oracle at `6c4a115` into `dictionary/golden/`
  (small outputs whole; exports/audits/SQLite dump as
  bytes+SHA-256 pins in `pins.txt`; import fixture
  packages as data files). `dictionary.yml` no longer
  calls any Python dictionary tool/test: Nirmal summary/
  export/audit/lookups (seed/expansion/complete/SQLite),
  import summary/lookup/table dump, rights/duplicate/
  malformed atomic rejections, query limit/injection,
  batch/catalog/dump/chunked-IO and lexical metrics all
  check against goldens. The wikidata-lexeme fixture has
  no `lastrevid`: Python rejected it, Nirmal rejects it —
  rejection parity is the golden, not a silent pass.
  Python-only internal tests (discovery/catalog/dump
  bookkeeping, 10,000-entry Python staging scale) retire
  with their tools; the Nirmal routes they oracled are
  gated above plus live pilot/catalog/dump workflows.
- Android 5 deleted: `payload/build_payload_apk.sh`,
  `sample/build_signed_test.sh`, `sample/hello_core.h`,
  `sample/hello_core_test.c`, `sample/hello_native.c`.
  Twins/gates: `hello_core.nirmal` + `hello_core_test`
  exit 42 (pure-kit extra_test), `arm64_activity.nirmal`
  shell .so (40 PLT imports, DT_NEEDED exact, emulator
  run on `1129251`), `build_driver.nirmal` plan/
  check-env (fail-closed rc 3)/run-tool now gated in
  pure-kit, signed-APK route in `android-emulator.yml`
  (Nirmal driver + zipalign/apksigner glue). No tracked
  executable caller of the five remained (grep audit;
  historical progress entries only).
- Foreign remaining in mobile+dictionary: **0 of 27**.
  Boundaries unchanged: SDK apksigner + owner keystore,
  Android platform ABI, CI YAML config, dictionary
  data, Wikidata service, seed ancestry. Real-phone
  proof still owed; editorial executable 0, production
  not approved, owner boli verification untouched.
  Overall 100% still INCOMPLETE (other slices remain).
