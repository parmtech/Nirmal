# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-10 (assignment N05; needs NIR-LIB-07/08/09)
- Event: TESTED
- UTC date/time: 2027-01-02
- Worker and role: Muse (implementation, A-Z continue slice N01-N05)
- Unique attempt/event ID: claude-az2-n05-http-pool
- Prior/superseded/reopened event paths: NIR-LIB-10 20270102T015402Z-claude-az-n05-http-server.md (extended)
- Scope / acceptance slice: HTTP concurrency, streaming, body boundary, graceful shutdown/restart
- Dependencies and evidence paths: lib/net/http_server.nirmal, lib/net/http_server_test.nirmal (existing gate entry, gate stays 82/82)
- Base SHA: d83e53fb0a52d374a5474bf538fa932e650f4f14
- Tested exact SHA: working tree of this commit
- Branch / PR: muse/nirmal-platform-readiness / PR #586 draft

## Changes and evidence

First-party Nirmal only, in lib/net/http_server.nirmal: cooperative
4-slot connection pool (interleaved bounded steps; a stalled slot delays
a step by at most wait_ms and cannot block a ready client; per-slot
state; stall reap after max_stall empty steps; pool shutdown closes
in-flight slots; pool bounds head/body/total 4096/4096/8192), chunked
streaming responses (<=1024-byte chunks written separately), HEAD on
GET routes and HEAD error responses headers-only, bounded serve loop
with stop-flag graceful shutdown (listener always closed) and restart
on a fresh listener. Dispatch and head validation were extracted and
shared by the sequential and pool paths. This is single-core
interleaved concurrency, not threads; chunked request bodies remain
400; keep-alive/pipelining not claimed.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Regression | existing http_server_test cases | exit 42 exact | gate 82/82 in both clean builds |
| HEAD | /health, /missing 404, /echo 405, /stream: headers only exact | PASS (in test) | http_server_test |
| Streaming | GET /stream 2500-byte body, chunks 1024+1024+452+0, payload exact at boundaries | PASS | http_server_test |
| Body boundary | 32768-byte echo exact; 32769 declared = 413 | PASS | http_server_test |
| Concurrency | stalled client first, ready client completes while stalled slot active; stalled then completes; split-body pool echo | PASS | http_server_test |
| Stall/shutdown | reap after max_stall (EOF, no response); pool shutdown closes in-flight | PASS | http_server_test |
| Serve loop | serve 2 then listener closed; idle bound 0; stop flag 0 without serving; clear + restart serves 1; invalid input -1 leaves listener open | PASS | http_server_test |
| Metrics | final 24 responses, 16x2xx, 8x4xx, 0x5xx | PASS | http_server_test |
| Two processes | separate server process (serve loop, /health) + client process over loopback, exact bytes | both exit 42 | fixture outside repo, recorded here |

## Gate results

G2 PASS for this slice (real loopback sockets, cleanup, negative
cases). N05 stays IN PROGRESS: NIR-LIB-07/08/09 prerequisites, chunked
request decoding, keep-alive and TLS integration remain open.

## Review and next action

Independent review pending. Next: chunked request-body decoding or
keep-alive, after prerequisite review.
