# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-08 (also NIR-LIB-05 path, NIR-LIB-06 DNS, NIR-LIB-10 HTTP basics)
- Event: TESTED
- UTC date/time: 2026-12-30T14:43:18Z
- Worker and role: Donna subagent, JSON/file-path/network-protocol/compression slice
- Unique attempt/event ID: 20261230T144318Z-donna-json-path-http-dns-compress
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: only the missing pieces. Already on main and NOT duplicated: JSON validator + flat-object extraction (lib/json/json.nirmal), hosted file IO + path basename/parent/extension/is-absolute/join (lib/std), TCP loopback sockets (lib/net/net.nirmal). Added: JSON builder/serializer, lexical path normalize + stem, HTTP/1.x request-head parser, DNS query builder + response/A-record parser, RLE (PackBits) + LZ77 encode/decode with bomb caps. No milestone claimed complete.
- Dependencies and evidence paths: lib/json/json_builder{,_test}.nirmal, lib/path/path_norm{,_test}.nirmal, lib/net/http_parse{,_test}.nirmal, lib/net/dns_parse{,_test}.nirmal, lib/compress/rle_lz{,_test}.nirmal, docs/JSON-LIB.md, docs/NET-LIB.md, docs/PATH-COMPRESS-LIB.md
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573
- Tested exact SHA: branch head (see PR)
- Branch / PR: donna/nir-lib-json-path-http-dns-compress, draft PR (see PR link)
- Integrated main SHA (required for COMPLETE): n/a, not complete
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux x86_64; stage0 = Rust compiler built from base SHA (cargo/rustc 1.88, -O2, --single-core after first input); pure kit = gen2 nirmal-self from the pure-kit proof (gen1/gen2 byte-identical, no clang/cc/cargo/rustc in rebuild)
- Approval references (only when required): owner resumed Nirmal 2026-12-30, draft PR only, no merge

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| JSON builder exact output/escaping/misuse | json_builder_test exit 42 | stage0 42, pure 42 | test file in PR |
| Path normalize/stem exact | path_norm_test exit 42 | stage0 42, pure 42 | test file in PR |
| HTTP head parse + smuggling rejects | http_parse_test exit 42 | stage0 42, pure 42 | test file in PR |
| DNS query wire bytes + A-record parse | dns_parse_test exit 42 | stage0 42, pure 42 | test file in PR |
| RLE/LZ roundtrip + bomb/truncation rejects | rle_lz_test exit 42 | stage0 42, pure 42 | test file in PR |
| Regression: existing JSON test | json_test exit 42 stage0 -O2 | 42 | unchanged files |

Pure-kit method, honestly: main's pure native backend does
not yet support cross-module public functions (that is
draft PR #454; combined proof in #458), so each pure run
used a mechanical amalgamation of the exact module+test
sources (module/use lines removed, `Module::` prefixes
stripped, `ਜਨਤਕ ਕੰਮ` -> `ਕੰਮ`, `--single-core`), built and
run with gen2 `nirmal-self`. Same function bodies, no
recursion, no hosted symbols. Direct multi-file pure build
on main fails with "native backend does not support this
IR" — recorded, not hidden.

## Gate results

G1-G7: not claimed for any milestone. Skipped: CI (draft
PR will run it), net socket test (unchanged code),
benchmarks, fuzzing. Caveats: single-instance fixed
buffers everywhere; spellings PROPOSED; HTTP is request
head only (no body/chunked/response/server); DNS is
packet basics (no resolver); compression is PackBits +
custom LZ token format (no DEFLATE compatibility).

## Review and next action

Owner review of draft PR. Next: merge order with #454
(public/cross-module) would let these tests build pure
multi-file directly; then NIR-LIB-08 CBOR/endian/streams
and NIR-LIB-10 HTTP body/server remain open.
