# Final integration: foreign code 0 (draft, owner review)

Date: 2027-01-01. Base main 6e4d6dab1fa8f948e468c42e502a56cb57a0451c.
Combined heads (all draft, exact-head CI success before integration):
#566 f16ccd5 kernel foreign 0; #567 2a9a34e -> #570 3d6ccda -> #571
ff2da5c -> #574 b7b70db Android+dictionary foreign 0; #568 35af44b
Rust/Zig/benchmark foreign 0; #569 cce8eaa compiler foreign 0;
#572 4c1af18 -> #573 2557d1d -> #575 230a231 -> #576 90ae849 ->
#577 dcbcdf9 -> #578 c3a5d94 -> #579 0b30908 -> #580 073912f ->
#581 7eb68c1 speed keep-best (backend/emitter).

## Exact whole-repo count (denominator stated)
Code files = extensions .nirmal .py .c .h .s .S .sh .rs .zig .ld.
Main: 903 files, code 517 files / 4,956,167 bytes, Nirmal 359 /
4,087,437 bytes = 82.4717%, foreign 158 files / 868,730 bytes.
Combined: 961 files, code 461 files / 6,332,332 bytes, Nirmal
461 / 6,332,332 bytes = 100.0000%, foreign 0 files / 0 bytes.
Remaining non-code files: .md 382, .json 60, .jsonl 16, .tsv 15,
.yml 9, no-extension 4 (.gitattributes/.gitignore/LICENSE/
benchmarks/dreamer/.gitignore), .dream 3, .txt 3, .png 2, .svg 2,
.toml 2, .xml 2. These are docs/data/config, not code above.

## Gate recount
Library 69, extra 51, corpus 67, tools 4, aggregate 120
(library+extra). Manifest union sorted; validator and driver ci
counts ported 63/21 -> 69/51.

## Semantic ports in integration (not textual only)
- Driver ci/library-test counts 69/51; module-map roots add
  dictionary + compiler/native (from #574 library-test).
- Atomic/volatile differential exception: 7 fixtures
  (atomic-cas/minmax/nand/rmw/weak-cas, hardware, mmio-mock)
  seed-reject + gen2-exit-42 ported from #566 pure-kit-ci.sh
  into driver ci differential.
- x86-64 driver/file system names+syscalls union:
  kill/nanosleep/clock/poll, getdents/ftruncate/fsync.
- compiler.nirmal help + slot-8 extern union; kernel
  nh_copy/nh_exec renamed nh_ks_copy/nh_ks_exec (collision
  with ci nh_copy/nh_exec signatures).
- pure-kit.yml: driver library-test + aggregate-fail
  annotation, kernel-smoke driver step, gen1 recipe extern
  union. Dictionary/wikidata/corpus/android workflows:
  deleted rebuild-native-driver.sh replaced by inline gen1
  recipe (same as pure-kit.yml).
- Delete-wins: cross Python, hosted-runtime.S, payload
  C/shell, pure-kit-ci.sh, pure_kit_library_test.py,
  rebuild-native-driver.sh. Benchmark competitor sources +
  bench.py deleted (#568 wins over #581 bench harness);
  perf-ab.yml not carried (references deleted bench/src and
  rebuild script) - benchmark harness needs separate-repo /
  Nirmal-port owner decision. Speed backend/emitter kept.

## Owner gates remaining
Merge decision (draft only, no merge/publish by Muse); new
seed publish approval; benchmark separate-repo decision;
real Android phone/emulator first run; OS real-machine boot;
Armbian/iOS/BOLI native evidence; signing/keystore; audited
TLS. Overall product INCOMPLETE until hardware evidence.
