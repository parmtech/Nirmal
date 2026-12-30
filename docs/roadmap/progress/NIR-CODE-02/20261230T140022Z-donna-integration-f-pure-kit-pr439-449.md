# Progress event

- Blueprint: v1 (unchanged)
- Milestone ID: NIR-CODE-02 + NIR-LIB-01 acceptance
- Event: TESTED
- UTC date/time: 2026-12-30T14:00:22Z
- Worker and role: Donna integration worker F
- Unique attempt/event ID: donna-integration-f-pure-kit-20261230
- Scope: combine draft PR #454 (public/cross-module native backend,
  donna/nir-code-02-public-cross-module 1a51adc) + draft PR #452
  (u64 native backend, donna/nir-code-02-u64-native-constants
  6dbf82c) on main 169f4ed, rebuild the pure kit, and prove library
  PRs #439-#449 as-is on it. Library files are NOT included in this
  branch; they were extracted byte-for-byte from their PR branches
  (sha256 prefixes in the table) and compiled unchanged.
  PR #448 was tested with the PR #453 fix applied
  (donna/nir-lib-01-dynamic-array-i64-fix b603453; the only lib
  delta vs #448 is one test line typing the counter i64).
- Merge: clean auto-merge, zero conflicts in
  compiler/native/x86-64.nirmal or test_self_driver.py.
  Diff vs main: 4 files, +542/-36 (x86-64.nirmal +268 lines =
  #454's 145 + #452's 123, exactly additive).
- Branch / PR: donna/nir-integration-f-pure-kit, draft PR, do not merge
- Approval references: owner approved 2026-12-31; draft only

## Pure kit rebuild (no clang/cc/cargo/rustc)

Seed = proven main seed kit. Restricted PATH (basename cat chmod cp
dirname ls mktemp mv rm only), env -i.
`rebuild-native-driver.sh seed gen1` 0.77s rc0;
`rebuild-native-driver.sh gen1 gen2` 1.99s rc0.
gen1 vs gen2: `diff -rq` identical, ALL files byte-identical.
Kit: nirmal-self 71,191 B e6ca6942.., nirmal-emitter 914,149 B
ec654289.., nirmal-native 376,276 B 702dccda.. (+8,274 B vs main
368,002 B), nirmal-link 102,867 B efe8b96a...

## PR439-449 as-is on gen2 (nirmal-self build <test> <lib> --native)

| PR | lib | lib sha256 | test sha256 | flags | compile ms | size B | run ms | exit |
|----|-----|-----------|-------------|-------|-----------|--------|--------|------|
| 439 | byte_ring | 2f9de6fd4181 | 6adae4e308a8 | --single-core | 8.1 | 4112 | 0.68 | 42 |
| 440 | byte_slice | e9a4972b9a19 | 91060c1fe258 | --single-core | 8.3 | 5863 | 0.51 | 42 |
| 441 | fixed_buffer | 4bcddb160883 | bf8525c99ccb | --single-core | 17.9 | 19863 | 0.61 | 42 |
| 442 | memory_align | 057e0eba1c76 | a9f5d6c99900 | - | 12.0 | 9242 | 0.44 | 42 |
| 443 | checksum16 | 9f7efd253f46 | ae956de2426f | - | 10.6 | 4634 | 0.79 | 42 |
| 444 | utf8_validator | 750ac426c384 | 087dfc362322 | --single-core | 15.2 | 12312 | 0.58 | 42 |
| 445 | bits | fcb893f97c4d | 4db1ed89b77f | - | 32.8 | 30938 | 1.74 | 42 |
| 446 | text_search | 65f3ba4f21fa | db786230f8c2 | - | 14.0 | 8319 | 0.54 | 42 |
| 447 | result_code | 97cd1ab43234 | 48b2849db8aa | --single-core | 12.4 | 7704 | 0.52 | 42 |
| 448+453 | dynamic_array | 6c5f5cb7cf2f | c0c06e137f00 | --single-core | 18.9 | 14151 | 0.82 | 42 |
| 449 | task_queue | 7f583a3f99b2 | 1be94aa762e9 | --single-core | 16.6 | 15383 | 0.65 | 42 |

Result: 11/11 compile rc0, 11/11 exit 42. Compile 8.1-32.8 ms,
binary 4,112-30,938 B, run 0.44-1.74 ms.

## Known environment limit

compiler/selfhost/test_self_driver.py (hosted/clang harness) fails
at its first hosted check with "emitter exited unexpectedly (74)"
both with this integration native backend swapped into the seed kit
AND with the unmodified main seed kit (baseline), on this VM where
/tmp tmpfs is 100% full. Not an integration regression; rerun when
/tmp has space. The pure native path above is unaffected.
