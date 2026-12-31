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
