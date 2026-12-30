# Storage, CLI sample, web core sample

Four bounded slices, all in Nirmal, all allocation-free with
explicit failure results (ਝੂਠ/-1/status codes), never traps.
Spellings are PROPOSED. Single-instance plain cells: build
with `--single-core` and call from one thread (or serialize).

## lib/storage/kv.nirmal — key-value store

64 entries, key 1..32 bytes, value 0..64 bytes, copied in.
Linear scan (bounded, deterministic). Insert/overwrite
(`ਕੁੰਜੀਪਾਓ`), lookup length/byte/equality, delete with slot
reuse, clear. Full store refuses new keys but still allows
overwriting existing ones. Empty value (length 0) is distinct
from missing (-1). Distinct from lib/alloc's hosted growing
map: this one is freestanding.

## lib/storage/page.nirmal — page/block store

16 pages x 256 bytes: the block layer under a future database
file format. Alloc zeroes and returns the lowest free id (or
-1 when full), free is explicit (double free is ਝੂਠ), byte and
all-or-nothing text write/read, modulo-65536 byte sum
(`ਪੰਨਾਜੋੜ`, a corruption check, not cryptographic). Persisting
pages to a file/device is a later slice; no hosted IO here.

## samples/cli — CLI tool sample

`kv_cli.nirmal` is the command core over the kv store, one
command per line: `put <key> <value>`, `get <key>`,
`del <key>`, `count`, `clear`. Codes: 0 ok, 1 usage,
2 not found, 3 store refused; reply text in a fixed buffer.
`kv_cli_main.nirmal` wires argv/stdout:
`kv_cli "put name nirmal"` prints `ok`. The store is
per-process in the sample; persistence comes with the page
store + file IO slice.

## samples/web — web server core sample

`web_core.nirmal` is the per-connection core with no IO:
parses the HTTP/1.1 request line (bounded 512 bytes), routes
`GET /` and `GET /health` to 200, other GET paths to 404,
non-GET to 405, malformed lines to 400, and builds the exact
response bytes (status line, Content-Type, Content-Length,
Connection: close, body) into a fixed 1024-byte buffer.
`web_main.nirmal` demos it (`web_main /health`). The socket
loop belongs to lib/net (loopback listener) and is the next
slice; request headers/body are ignored in this sample.

## Tests

Each core has an exit-42 acceptance test beside it
(`kv_test.nirmal`, `page_test.nirmal`, `kv_cli_test.nirmal`,
`web_core_test.nirmal`), proven on the pure self-hosted kit
(`--native --single-core`) and on stage0. The two hosted
mains are stage0-proven; the pure native backend currently
rejects their hosted argv/write IR ("native backend does not
support this IR"), recorded honestly in the progress entry.
