# NIR-LIB-01 storage + CLI/web samples — progress entry

Date: 2026-12-30 (UTC). Worker: Donna. Branch:
`donna/nir-lib-01-storage-cli-web`, base main `169f4ed`.
Draft PR only; owner review; do not merge. Blueprint unchanged.

## Existing check

Main tree (490 files) had no kv/page/cli/web/sample code
(only `compiler/tests/fixtures/storage.nirmal` and
`lib/alloc`'s hosted growing map, a different layer). No open
PR (30 checked) covered this slice.

## Added

- `lib/storage/kv.nirmal` + `kv_test.nirmal`: allocation-free
  fixed key-value store, 64 entries, key 1..32 B, value
  0..64 B, overwrite/delete/slot-reuse/clear, full-store and
  oversize failures explicit.
- `lib/storage/page.nirmal` + `page_test.nirmal`: 16x256 B
  page/block store, zeroed alloc, explicit double-free,
  all-or-nothing text write, modulo-65536 byte sum.
- `samples/cli/kv_cli.nirmal` + test + `kv_cli_main.nirmal`:
  put/get/del/count/clear command core over kv (codes
  0/1/2/3), hosted main prints the reply.
- `samples/web/web_core.nirmal` + test + `web_main.nirmal`:
  HTTP/1.1 request-line parse, `/` + `/health` routing,
  200/404/405/400, exact response bytes with Content-Length.
- `docs/STORAGE-CLI-WEB.md`.

## Evidence (this VM, contended by parallel workers)

Builds use `--single-core` (single-instance plain cells, as
the compiler requires). Pure kit = gen2 self-hosted
`nirmal-self --native`; stage0 = Rust stage0 binary.

| case | pure exit | pure size | stage0 exit | stage0 size |
|---|---|---|---|---|
| kv_test | 42 | 12,509 B | 42 | 21,792 B |
| page_test | 42 | 8,212 B | 42 | 17,904 B |
| kv_cli_test | 42 | 16,674 B | 42 | 23,000 B |
| web_core_test | 42 | 8,970 B | 42 | 21,192 B |
| kv_cli_main `"put name nirmal"` | compile rejected | — | 0, prints `ok` | 44,544 B |
| web_main `/health` | compile rejected | — | 0, prints exact 200 response | 38,680 B |

Honest gap: the pure native backend rejects the two hosted
mains with "native backend does not support this IR" (hosted
argv/write intrinsics); the four cores are pure+stage0 proven.
No speed claim: compile times on this contended VM are not a
benchmark.

## Not done / next

Persistence (kv on page store + file IO), the lib/net socket
loop around the web core, request headers/body parsing,
multi-instance stores. No merge, no blueprint edit, no spend.
