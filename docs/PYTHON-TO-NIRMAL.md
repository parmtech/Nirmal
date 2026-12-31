# Python → Nirmal conversion inventory

Owner direction (2026-12-31): the whole repo should become
100% Nirmal. This file is the honest conversion map for the
Python part, measured on main `91d1650`: **39 Python files,
14,727 lines**. Conversion A (this branch) converts what the
current hosted subset can express exactly, and names the
exact missing capability for the rest. Nothing here deletes
Python yet: callers (CI, `differential.py`, kernel scripts)
still use the Python originals until the owner reviews the
Nirmal equivalents and the callers move.

## Converted in conversion A (Nirmal equivalent + test)

| Python | Nirmal | Proof |
| --- | --- | --- |
| `compiler/selfhost/target_guard.py` (32) + `test_target_guard.py` (35) | `compiler/selfhost/target_guard.nirmal` + `target_guard_test.nirmal` | All Python unittest cases + boundary/cross-line negatives, exit 42 at -O0/-O2. Exceptions become result codes 0–6 in the same decision order. |
| `benchmarks/quantum_sim.py` (63) | `benchmarks/quantum_sim.nirmal` | Same n=12/16 Grover workloads, p_target 0.999945…/0.999988… verified in (0.999, 1.0], MPS bytes exact; times/GB print as integers (no float formatting yet), 2^100 statevector labelled overflow instead of wrapping. Exit 42. |
| run loop of `benchmarks/alloc_bench.py` (23) + `core_bench.py` (26) | `benchmarks/bench_runner.nirmal` | Runs a built workload N times, exact exit required, median/min ns; verified true/false/missing/usage. Build step stays Python (below). |
| image bytes of `kernel/volume_init.py` (30) | `kernel/volume_image.nirmal` + `volume_image_test.nirmal` | CRC32 known answers (`123456789`, 4096 zero bytes) and exact marker/head bytes incl. head CRC `0xbc0fce8a`, exit 42 at -O0/-O2. File creation stays Python (below). |

## Blocked, by exact missing hosted capability

Current hosted subset (docs/STD-LIB.md): args, stdout/stdin
text, whole-file text read/write/append, env read, unix +
monotonic time, sleep, CSPRNG byte, pid, and process spawn
with **at most 4 argv entries, inherited stdio, no shell,
no PATH search**. Everything below needs more than that.

### 1. Process: argv array, output capture, stdin pipe, timeout/kill, cwd
Unlocks the most files. Needed by: `alloc_bench.py` /
`core_bench.py` build step (`nirmal build` needs 6 argv),
`benchmarks/bench.py` (179), `benchmarks/dreamer/compare.py`
(144), `compiler/tests/systems_slices.py` (92),
`compiler/tests/fuzz_harness.py` (96, also timeout),
`compiler/dreamer/test_dreamer.py` (132, capture),
`kernel/terminal.py` (56, QEMU needs ~20 argv),
`kernel/bench_boot.py` (48) + `kernel/console_test.py`
(193, also `select` on the serial pipe),
`kernel/multiboot_test.py` (252, capture + many argv),
`compiler/selfhost/differential.py` (5,925) and
`test_self_driver.py` (3,456) — the two big ones; they also
need temp dirs, signals, threads and (self-driver) ctypes.

### 2. Filesystem: binary IO, exclusive create, truncate, fsync, stat, mkdir/unlink, readdir, tempdir
Needed by: `kernel/volume_init.py` file step (binary NUL
padding cannot ride a text view; exclusive `xb` create,
truncate to 1 MiB, fsync), every `tempfile` user above,
and all dictionary tests (copy fixture trees, compare
files). Whole-file text IO exists; binary/stat/temp do not.

### 3. Data formats: dynamic JSON, SQLite, zip/deflate, gzip, bz2, CSV
`lib/json` is bounded validation + flat top-level integer
extraction only — no owned DOM, no nested/float extraction,
no writer for arbitrary shapes. Needed by:
`benchmarks/dreamer/assess.py` (119, nested JSON + float
formatting), all `dictionary/npud*.py` (213+213+182+431+
226+296+242+243) and their tests (96+105+110+171+115+81+
72+99): JSON + SQLite snapshots + SHA-256 over files
(SHA-256 core exists in `lib/freestanding/crypto_chain.nirmal`
but is bounded to a 1024-byte input buffer, not streaming
file hashing). `mobile/android/apk_pack.py` (272) +
test (76) need zip writing/reading; the dump pipeline
needs bz2/gzip streaming decompression.

### 4. Network: HTTP client + TLS + DNS
`dictionary/npud_import.py`, `npud_wikidata*.py` fetch
Wikidata over HTTPS (`urllib`). No hosted socket/TLS yet
(blueprint NIR-LIB-06/07). These must stay Python until
then; they are data-acquisition tools, never runtime.

### 5. Text: Unicode normalization, float formatting, datetime
`unicodedata` normalization (dictionary), `%.3f`-style
float formatting (bench/assess reports), ISO datetime
stamps (dictionary manifests). Conversion A prints
integers instead where the value allows it.

### 6. Deterministic PRNG matching Python `random`
`benchmarks/dreamer/fixtures.py` (89),
`compiler/dreamer/test_dreamer.py`, `fuzz_harness.py` and
`differential.py` seed Python's Mersenne Twister and use
`sample`/`randrange`; byte-identical fixtures need the
exact MT19937 + CPython seeding/shuffle algorithms in
Nirmal. Doable in pure Nirmal, not done yet.

### 7. Binary format writers (pure logic, next slice)
`compiler/cross/pe_macho_prototype.py` (317) + test (177)
are struct packing + SHA-256: convertible once a bounded
byte-buffer writer + streaming/large-input SHA-256 exist
(the volume_image CRC/byte-buffer pattern is the start).
Writing the resulting binary file still needs item 2.

## Suggested unlock order

1. Process argv-array + capture + timeout (unlocks ~10 files
   incl. both bench build steps and kernel QEMU runners).
2. Binary file IO + stat/mkdir/unlink/tempdir (unlocks
   volume_init fully, all tempfile tests).
3. Streaming SHA-256 + byte-buffer writer (pe_macho,
   apk_pack hash parts), then zip/deflate.
4. Owned JSON DOM + float formatting (assess, dictionary
   manifests), SQLite client or a Nirmal-native snapshot
   format decision (owner call), Unicode normalization.
5. MT19937-compatible PRNG (fixtures/fuzz byte-identical).
6. HTTP/TLS (Wikidata acquisition) last — largest surface,
   blueprint-gated (NIR-LIB-06/07), data tools only.

Until each unlock lands and its tests pass in Nirmal, the
Python file remains the working tool. No file is deleted
on the strength of an unproven equivalent.
