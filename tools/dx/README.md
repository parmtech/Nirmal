# nirmal-dx — pure-Nirmal developer tools

`dx.nirmal` is the developer-experience tool written in
Nirmal (NIR-TOOL-01/02/03). The installed driver
(`nirmal-self`) exposes the same commands: `fmt --diff`,
`fmt --write`, `lint`, `lsp` and `pkg`, alongside the
existing `fmt` stdout / `fmt --check` modes. The standalone
`nirmal-dx` build below remains supported for testing.

## Build

With a pure-kit `nirmal-self` (see the repository README for the
seed rebuild), from the repository root:

```sh
"$N" build compiler/selfhost/fmt.nirmal tools/dx/dx_host.nirmal \
  tools/dx/dx.nirmal --single-core --entry dx_main -o ./nirmal-dx
```

`--single-core` is required: the tool uses static buffers.
Output files must not already exist (driver rule).

## Commands

Exit codes everywhere: `0` ok, `1` findings/differences,
`2` usage, `3` input or cap error.

### `fmt [--check FILE... | --diff FILE | --write FILE | FILE]`

Same formatter as the driver (`compiler/selfhost/fmt.nirmal`).
The driver routes `--diff`/`--write` here and keeps its
original stdout/`--check` behaviour for other `fmt` forms:

- `--diff` prints a unified diff (common prefix/suffix trimmed,
  three context lines; the changed middle block is shown as
  deletions plus insertions — a valid patch, not a minimal LCS
  diff) and never writes. Exit 1 when the file would change.
- `--write` formats in place via the formatter's capture parts
  (new `fmt_check == 2` mode in `fmt.nirmal`). Parts are
  coalesced into source-contiguous runs, written to a scratch
  file (`.nirmal-dx.tmp`), verified by length, then published
  with one atomic replace — the target is never partially
  written. An already-formatted file is not touched. Capture
  is capped at 65,536 parts (fail closed). Large files take
  seconds: each scratch append is a hosted-runtime file
  operation.

### `lint FILE...`

Fail-closed warnings, Punjabi message + ਸੁਝਾਅ, `file:line:byte-column`:

- `W001` unused local (`_` prefix silences it)
- `W002` self-comparison `x < x` / `x > x` (`x == x` is a NaN
  test and is never linted; `x < x + 1` is not flagged)
- `W003` self-assignment `x = x` (`i = i + 1` is not flagged)
- `W004` unused private function (single file; skipped when the
  file declares a `ਮੋਡੀਊਲ`, since other files may call it)
- `W005` statement after `ਵਾਪਸ ... ;` in the same block

Strings, char literals and comments are tokenized away, so
their contents never trigger warnings. Token cap 32,768 per
file (fail closed, exit 3). This is a lexical linter: it does
not type-check, and a name used in another scope suppresses
W001/W004 rather than risking a false positive.

### `lsp`

Stdio JSON-RPC with `Content-Length` framing. One open
document, full sync (`textDocumentSync: 1`):

- `initialize` / `initialized` / `shutdown` / `exit`
  (exit code 0 only after `shutdown`, else 1)
- `didOpen` / `didChange` / `didClose` →
  `publishDiagnostics` from the linter (W001/W002/W003/W005,
  severity 2, source `nirmal-dx`, UTF-16 ranges)
- `textDocument/documentSymbol` — flat outline of top-level
  `ਕੰਮ`/`ਬਣਤਰ`/`ਚੋਣ` declarations
- `textDocument/hover` — declaration signature line
- `textDocument/definition` — top-level declaration in the
  same document
- `textDocument/completion` — keywords + top-level names
  (the client filters by prefix)

Unknown methods answer `-32601`; rename, references,
cross-file/package indexing and incremental sync are **not**
implemented or advertised. Hosted input limits apply: one
input line ≤ 4,096 bytes and ≤ 65,536 bytes total, so very
large documents sent as one compact JSON line will end the
process with the hosted runtime status 65; closing stdin
without `exit` does the same. Document cap 32 KiB, frame
cap 16 KiB.

### `pkg init DIR | check [DIR] | tree [DIR] | verify [DIR]`

Offline local-path package manager (manifest subset of
`docs/PACKAGE.md`): strict `nirmal.toml` parsing (unknown
sections/keys, duplicates and unquoted values are errors),
transitive local dependencies, cycle/conflict/missing/
exact-version errors, deterministic `nirmal.lock`.

- `init DIR` — creates `DIR` with parents when missing
  (via the `ਫੋਲਡਰਬਣਾਓ` builtin through `dx_host.nirmal`);
  writes `nirmal.toml` + `main.nirmal`, never overwriting
  non-empty files.
- `check` — resolve and write `nirmal.lock` (packages sorted
  by name, dependencies sorted, no timestamps/host paths;
  checksum is FNV-1a-32 over manifest + entry — stale/tamper
  detection, **not** a signature; signing is NIR-TOOL-04).
- `tree` — print the resolved graph read-only; diamond
  repeats are marked `(*)`.
- `verify` — fail when `nirmal.lock` is missing, stale or
  tampered (byte comparison with a freshly generated lock).

Remote dependencies (`git`/`url`/`registry`/`branch`/`tag`/
`rev`, `https://…` paths, bare version strings) are rejected
explicitly; nothing is fetched. Limits: 64 packages, 16
dependencies per package, depth 32, ASCII package
names/paths without spaces. Because Nirmal text has no
concatenation, joined paths are built through a scratch file
`.nirmal-dx.tmp` in the working directory (left behind; the
working directory must be writable). `pkg build`/`pkg run`,
workspaces, version ranges and a registry are not in this
slice.

## Tests

The end-to-end test is itself Nirmal (`dx_test.nirmal`, entry
`ਪਰਖ`). Build it with the tool sources, then run it from a
fresh empty work directory with the pure-kit `nirmal-self`
path and the repository root as arguments (both absolute):

```sh
"$N" build compiler/selfhost/fmt.nirmal tools/dx/dx_host.nirmal \
  tools/dx/dx.nirmal tools/dx/dx_test.nirmal \
  --single-core --entry ਪਰਖ -o ./dx_test
mkdir dx-test-work && cd dx-test-work
../dx_test "$N" "$REPO"
```

The test builds `./nirmal-dx` with the kit and exercises every
command through the real binary (39 cases, the same cases the
retired Python test covered). No shell is involved: subprocess
capture (stdin/stdout/stderr files, cwd, timeout), directory
creation and verified fixture writes go through
`tools/dx/dx_host.nirmal` over the hosted builtins
`ਹੁਕਮਫੜੋ੧੨` / `ਫੋਲਡਰਬਣਾਓ` / `ਫਾਈਲਹੈ`, and fixture setup
failures count as test failures. The host facilities have
their own acceptance test (23 cases):

```sh
"$N" build tools/dx/dx_host.nirmal tools/dx/dx_host_test.nirmal \
  --single-core -o ./dx_host_test
"$N" build tools/dx/dx_host.nirmal tools/dx/dx_host_test.nirmal \
  --single-core --entry ਸਹਾਇਕ -o ./dx_helper
mkdir dx-host-work && cd dx-host-work
../dx_host_test "$PWD/../dx_helper"
```

Case counts are pinned in
`compiler/selfhost/pure-kit-gate-manifest.txt`
(`dx_expected=39`, `dx_host_expected=23`) and cross-checked
against the discovered `dxt_check("` / `dxht_check("` cases
and the `tools/dx/*_test.nirmal` list by `pure-kit-ci.sh`.
Exit 0 only when every case passes.
