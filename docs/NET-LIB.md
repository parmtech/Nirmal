# lib/net — TCP loopback only (v0.12-13)

`lib/net/net.nirmal`, module `ਜਾਲ`, over the networking
hosted hooks in `compiler/src/host_io.c`. Spellings
PROPOSED (canonical + dialect alias, like the Phase 5
env/time/random/process hooks). All hooks are banned in
interrupt context and fail closed with explicit results.

**Scope, honestly:** TCP on `127.0.0.1` only. The hooks
take no address at all, so nothing here can reach a
non-loopback peer. There is **no DNS, no TLS, no UDP, no
IPv6, no hostname resolution and no non-loopback
connect/bind** in this slice, and none is claimed.
Async/event-loop networking is also not claimed; every
connect, accept, send and receive call is synchronous with a bounded timeout.

## Hooks (intrinsics)

| Hook | Alias | Signature | Result |
|---|---|---|---|
| `ਜਾਲਸੁਣੋ` | `ਜਾਲਸੁਣ` | `(port: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨` | nonblocking listener fd bound to 127.0.0.1:port, or -1. Port 0 = kernel ephemeral port. No `SO_REUSEADDR`: a port in use fails closed. |
| `ਜਾਲਪੋਰਟ` | `ਜਾਲਨੰਬਰ` | `(fd) -> ਪੂਰਨ੩੨` | bound local port, or -1 |
| `ਜਾਲਮੰਨੋ` | `ਜਾਲਕਬੂਲੋ` | `(fd, timeout_ms) -> ਪੂਰਨ੩੨` | accepted connection fd, or -1 on timeout/error. Requires a nonblocking listener. Peer address is not exposed (loopback-only by construction). |
| `ਜਾਲਜੁੜੋ` | `ਜਾਲਜੋੜੋ` | `(port, timeout_ms) -> ਪੂਰਨ੩੨` | connected fd to 127.0.0.1:port, or -1. Nonblocking connect + poll: a silent peer cannot block past the deadline. |
| `ਜਾਲਭੇਜੋ` | `ਜਾਲਘੱਲੋ` | `(fd, text: ਲਿਖਤ, timeout_ms) -> ਪੂਰਨ੩੨` | bytes sent (all of them), or -1. On -1 a prefix may already have been sent. `MSG_NOSIGNAL`: a closed peer is -1, never a SIGPIPE death. |
| `ਜਾਲਲਓ` | `ਜਾਲਪੜ੍ਹੋ` | `(fd, max, timeout_ms) -> ਪੂਰਨ੩੨` | bytes received, 0 on orderly EOF, -1 on timeout/error. One bounded receive: may return fewer than `max` (TCP is a byte stream). |
| `ਜਾਲਬਾਈਟ` | `ਜਾਲਬਾਈਟਲਓ` | `(index) -> ਪੂਰਨ੩੨` | byte `index` of the calling thread's last successful receive, or -1 |
| `ਜਾਲਬੰਦਕਰੋ` | `ਜਾਲਬੰਦ` | `(fd) -> ਪੂਰਨ੩੨` | 0, or -1 |

Bounds, all explicit -1 (never a trap, never a silent
fallback, errno is not exposed — timeout and error are
both -1): listen port 0..65535, connect port 1..65535,
timeout 0..3600000 ms (0 polls once, the same bound as
`ਸੌਂਵੋ`), send length 1..65536 bytes, receive `max`
1..65536. Longer sends are chunked by the caller with
`ਟੁਕੜਾ`.

A descriptor is accepted only when it is a `SOCK_STREAM`
socket whose local address is 127.0.0.1 (checked with
`getsockopt`/`getsockname` on every call). So
`ਜਾਲਬੰਦਕਰੋ(1)` refuses and does **not** close stdout, and
an inherited non-loopback socket cannot be used or
closed through these hooks.

## lib/net wrappers

`ਸੁਣੋਜਾਲ`, `ਪੋਰਟਜਾਲ`, `ਮੰਨੋਜਾਲ`, `ਜੁੜੋਜਾਲ`, `ਭੇਜੋਜਾਲ`,
`ਲਓਜਾਲ`, `ਬਾਈਟਜਾਲ`, `ਬੰਦਜਾਲ` re-check the bounds above
so invalid input is -1 before any socket is touched
(the runtime checks again).

## Known limits

- The fd is a plain `ਪੂਰਨ੩੨`: no ownership type yet.
  Double close is -1 unless the fd number was reused by
  a new net socket in between, in which case the stale
  value would close the new socket. Do not close or change a
  descriptor's flags while another thread is using it. An
  owning handle type needs the aggregate-ownership design
  and is not claimed.
- Each calling thread has its own 64 KiB receive buffer.
  The next receive in the same thread, on any socket, replaces
  it. A failed/EOF receive clears only that thread's view.
  Read or copy the bytes on that thread before receiving again.
- Received bytes are raw bytes via `ਜਾਲਬਾਈਟ`, not
  `ਲਿਖਤ`: no UTF-8 validation is done or claimed.
- Backlog is fixed at 16; no socket options, no
  shutdown-half-close, no peer-address query.

Evidence: `net_test.nirmal` exit 42 at -O0/-O2 in CI
(ephemeral loopback listen/connect/accept, exact-byte
roundtrip both ways incl. Gurmukhi, accept/recv timeout
-1, EOF 0, double-close and closed-port connect -1,
invalid fd/port/length/timeout negatives, stdio close
refused). Checker negatives: arity/type/interrupt
(direct and transitive) in `check.rs`. Differential
parity: `hosted-net-loopback`, `hosted-net-invalid`,
`hosted-net-arity`, `hosted-net-type` fixtures in
`differential.py` run stage0 vs selfhost emitter (flag
17 declares); selfhost emitter compilation of lib/net
itself is not yet claimed. The hosted C regression suite checks
thread-local receive state, concurrent accepts on one listener
and the nonblocking listener requirement.

## Protocol parsers slice (NIR-LIB-06/10 basics)

`lib/net/http_parse.nirmal` (module `ਐਚਟੀਟੀਪੀ`): strict
HTTP/1.0-1.1 request-head parser over borrowed text —
method code, target span, header count, case-insensitive
header value span, Content-Length, head-end offset.
CRLF only, no space before colon, no line folding, no
control bytes; duplicate Content-Length must agree
(smuggling guard). No body, response, chunked, or server
claim. `lib/net/dns_parse.nirmal` (module `ਡੀਐਨਐਸ`):
512-byte packet buffer, A/AAAA query builder (label
validation, RD, class IN), header fields, first A record
extraction with bounded compression-pointer following.
No resolver/network claim. Spellings PROPOSED.
Evidence: `http_parse_test.nirmal` + `dns_parse_test.nirmal`
exit 42 (stage0 -O2 and pure gen2 kit amalgamation).

`ਭੇਜੋਟੁਕੜਿਆਂਜਾਲ(fd, s, chunk, timeout_ms)` sends all
of `s` in byte chunks (may split UTF-8; bytes exact),
0 for empty, -1 invalid/failure with a possible prefix
sent; timeout bounds each chunk, not the total.
