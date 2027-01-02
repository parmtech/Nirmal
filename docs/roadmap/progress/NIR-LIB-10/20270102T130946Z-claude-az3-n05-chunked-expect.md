# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-10 (assignment N05; needs NIR-LIB-07/08/09)
- Event: TESTED
- UTC date/time: 2027-01-02T13:09:46Z
- Worker and role: Muse (implementation, N01-N05 worker)
- Unique attempt/event ID: claude-az3-n05-chunked-expect
- Prior/superseded/reopened event paths: NIR-LIB-10 20270102T034105Z-claude-az2-n05-http-pool.md (extended; its "chunked request bodies remain 400" is superseded by this slice)
- Scope / acceptance slice: chunked request-body decoding, Expect handling, framing-smuggling refusals
- Dependencies and evidence paths: lib/net/http_server.nirmal, lib/net/http_parse.nirmal, lib/net/http_server_test.nirmal, lib/net/http_parse_test.nirmal (existing gate entries, gate stays 84/84)
- Base SHA: fba331501e06a2e14e4a025355baf703aa7843e1 (PR #586 head)
- Tested exact SHA: working tree of this commit
- Branch / PR: muse/nirmal-n01-n05-20270102 (sub-branch for PR #586 integration; main untouched)

## Changes and evidence

First-party Nirmal only. lib/net/http_parse.nirmal gains a
header-name count (case-insensitive) so duplicate framing
headers are visible instead of reading only the first.
lib/net/http_server.nirmal decodes chunked request bodies
in both the sequential path (decoded <= 32768) and the
cooperative pool (decoded <= 4096): scan-then-decode in
place, chunk extensions accepted, trailers validated
(<= 32 token lines) and dropped, malformed framing 400,
oversize decoded body 413 before the body is read.
Transfer-Encoding with Content-Length, duplicate
Transfer-Encoding, and non-chunked Transfer-Encoding are
400. Expect: 100-continue gets an interim 100 while the
body is outstanding (pool-proven before body send); any
other or duplicate Expect is 417. Keep-alive/pipelining
and TLS integration are still not claimed.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Chunked echo | two chunks + extension + trailer, exact 11-byte echo; uppercase hex, case-insensitive TE; empty chunked body exact empty 200; chunked on static route | PASS | http_server_test cases 23, 47, 201-204, 213-214 |
| Smuggling refusals | TE+CL 400, duplicate TE 400, TE gzip 400 | PASS | http_server_test 205-207 |
| Malformed/oversize chunks | bad size line 400, data without CRLF 400, 32769 declared 413, pool 4097 declared 413 exact body | PASS | http_server_test 208-210, 232-235 |
| Expect | unknown Expect 417 exact body; pool interim 100 read exact before body send, final echo exact | PASS | http_server_test 211-212, 224-231 |
| Pool chunked | split chunk across steps completes, exact echo | PASS | http_server_test 217-223 |
| Header count | duplicate TE count 2, case-insensitive, absent 0, malformed/empty -1 | PASS | http_parse_test 30-34 |
| Regression | full pure-kit gate: bootstrap byte-identical, library 84/84, differential mismatch 0; library-test aggregate 136/136 | exit 0 / PASS 136/136 | local run of pure-kit.yml bootstrap step + gen2 library-test |

## Gate results

G2 PASS for this slice (real loopback sockets, cleanup,
negative cases). N05 stays IN PROGRESS: NIR-LIB-07/08/09
prerequisites, keep-alive/pipelining, live TLS interop,
hardware, signing, soak and independent security review
remain open/BLOCKED, not simulated.

## Review and next action

Independent review pending (Codex, owner-dispatched).
Next: keep-alive or prerequisite review.
