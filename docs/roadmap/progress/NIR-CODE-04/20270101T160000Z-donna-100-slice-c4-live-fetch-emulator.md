# NIR-CODE-04 C4 continue: live Wikidata fetch + emulator

Date: 2027-01-01. PR #574 draft, stacked on #571.
Head 449d6e4.

## Live fetch proven in CI

Wikidata pilot run 53091973661 success: Nirmal HTTPS
fetch-entity for six pilot lexemes (L8370, L45436,
L680110, L740318, L750580, L907713) with P-384 chain
verification against ISRG Root X1 anchor, receipt
id/lastrevid/bytes/sha256 verified against raw files;
Python pilot import also success (6 lexemes, 42 senses,
882 indexed forms, 2 lookup probes).

Fixes on the way: EE extension allow-list, SAN bound
128, DER CertificateVerify, ALPN http/1.1, https
path/anchor copied before DNS staging reuse (garbage
request line caused Wikimedia 400), lastrevid int64,
receipt sha hex digit-index API, maxlag retry 12.

## CI on head 449d6e4

- Dictionary success 53091957621 / 53091953455.
- Pure-kit success 53091957612.
- Wikidata pilot success 53091973661.
- Emulator success 53088258332 (x86_64 google_apis,
  debug-signed throwaway APK, C payload shell; not
  arm64_activity.so, not real phone, not release).

## Remaining, not claimed

- Batch/catalog/dump live acquire + lexical metrics.
- Android real-phone proof, payload shell parity.
- Foreign 27, deleted 0: no group passes all delete
  gates (tracked callers / parity oracle remain).
- Dictionary editorial: executable 0, production not
  approved, owner boli verification untouched.
