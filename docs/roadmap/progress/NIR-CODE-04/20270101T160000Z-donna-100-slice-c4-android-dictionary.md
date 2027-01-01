# 100% slice C4: cert/TLS/HTTPS, dictionary, Android (stacked #571)

Milestone: NIR-CODE-04. Branch
`muse/100-slice-c4-android-dictionary-continue` stacked on
PR #571 head `ff2da5c`. Draft only; no merge, publish or
signing. Library gate 67 -> 69 (cert_verify + tls_handshake
tests). Foreign code in `mobile/` + `dictionary/` remains
27 files, deleted 0: no group has passed its full parity
gate yet, so no legacy file was removed.

## Delivered and locally verified

- X.509 chain + CertificateVerify (Ed25519, ECDSA P-256,
  RSA PKCS#1/PSS, Montgomery bignum, SHA-512): exit 42.
- TLS 1.3 handshake state machine + key schedule, ChaCha
  suite only: synthetic oracle byte-match, exit 42.
- HTTPS GET client: loopback TLS 1.3 server (X25519,
  ChaCha, Ed25519 leaf / ECDSA intermediate / RSA root),
  status 200, body exact, exit 42. Live official endpoint,
  trust-anchor source and time source still owed.
- bzip2 chunked block draining, 900k blocks, concatenated
  streams, truncated-stream error: exit 42.
- Runtime intrinsics: non-loopback TCP connect, UDP
  bind/send/recv/sender, DNS A resolve logic, binary file
  IO, process run8. UDP echo blocked by local sandbox
  EPERM; CI must prove it.
- apk_pack binary CLI build/verify: verify report identical
  to Python on the Nirmal-built APK; APK bytes differ from
  Python (DEFLATE), not byte-identical.
- Android ARM64 activity: lifecycle logging, window
  geometry, software drawing, input queue/looper touch,
  libandroid+liblog DT_NEEDED, 12 PLT imports (readelf).
  No device/emulator proof claimed.
- Android build orchestration driver: plan / check-env /
  run-tool / build-unsigned; signing stays SDK apksigner
  + owner keystore.
- Dictionary: audit-corpus, expansion summary/lookup/
  export, complete summary/export byte-identical to
  Python; JSON DOM, canonical JSON serializer, shared
  text normalize/script, SQLite writer (8 tables, 16
  indexes, BLOB), SQLite reader with overflow, Wikidata
  lexeme projection, import staging build/summary/lookup
  (DB integrity/FK ok, summary byte-identical, candidates
  equal; baseline via --baseline file), SHA-1, Wikidata
  discover/catalog/partition/dump-scan offline CLI.

## Still owed (INCOMPLETE)

- Dictionary: expansion audit-corpus, complete
  build-sqlite/sqlite-lookup, import differential coverage
  (wiktextract/wikidata/rights/atomicity), Wikidata live
  fetch/pilot/batch/catalog/dump acquire + lexical metrics.
- Android: device/emulator proof, exact lifecycle/bar
  parity, payload shell parity, full SDK orchestration.
- Deletions: 0 of 27. Each group needs differential
  parity, clean route, no tracked caller, test count not
  dropping, independent second-check before deletion.
- Dictionary editorial data remains draft: executable 0,
  production not approved, owner boli verification
  untouched.
