# Progress event

- Blueprint: v1 (not modified)
- Milestone ID: NIR-CODE-02
- Event: TESTED
- UTC date/time: 2026-12-30T21:51:54Z
- Worker and role: Donna, deletion draft worker
- Unique attempt/event ID: donna-delete-old-system-pure-kit-20261230
- Scope / acceptance slice: Owner order 2026-12-31: delete old compiler/system, whole repo toward 100% Nirmal incl. Android; draft branch/PR only, owner merges, no main merge.
- Base SHA: 91d1650 (main, parmtech/Nirmal)
- Branch / PR: donna/delete-old-system-pure-kit / draft PR (link in PR body)
- Test environment: Linux x86-64 VM, existing pure kit gen1, no Rust/C/Clang in rebuild

## Proof BEFORE deletion (pure kit)
- `sh compiler/selfhost/rebuild-native-driver.sh gen1 gen2` (90.6s), then `... gen2 gen3` (160.6s).
- gen2 == gen3 BYTE-IDENTICAL all 4: nirmal-emitter 70b804fd1e849b13612d54429cb8e1bde843fd86ce0817a8993f1e9e087ec100; nirmal-link 691ec5319164d3414c899e1ec0de31c1002843af2e39492ce2dea07a51627656; nirmal-native 770be1161f2a6f41d6bb684d63dae9e4bbd278d8779239121934e1ca606426da; nirmal-self f21d394b5f623dd0e27c14db809a943fab68c04856134373dbdd34f285f6531e.
- gen1 nirmal-self identical to gen2/gen3; gen1 emitter/link/native differ from gen2 (older seed build), fixed point is gen2=gen3. Honest, not gen1=gen2.
- Libraries pure kit (`nirmal-self build <test> <lib> --single-core`, run): 43/51 exit 42 PASS, 8 BUILDFAIL (below). New `compiler/tests/pure_kit_test.nirmal` exit 42; fixture sum42 check/build/run exit 42.

Library log:
```
PASS42 kernel/handle_table_test.nirmal
PASS42 kernel/ipc_endpoint_test.nirmal
BUILDFAIL lib/alloc/alloc_test.nirmal ਗ਼ਲਤੀ: invalid token, comment, or generic expansion
PASS42 lib/compress/rle_lz_test.nirmal
BUILDFAIL lib/concurrency/concurrency_test.nirmal nirmal-self: native backend does not support this IR
BUILDFAIL lib/core/core_test.nirmal ਗ਼ਲਤੀ: invalid function body near expanded source byte 9978
PASS42 lib/freestanding/arena_test.nirmal
PASS42 lib/freestanding/audio_mixer_test.nirmal
PASS42 lib/freestanding/bits_test.nirmal
PASS42 lib/freestanding/block_allocator_test.nirmal
PASS42 lib/freestanding/byte_ring_test.nirmal
PASS42 lib/freestanding/byte_slice_test.nirmal
PASS42 lib/freestanding/checksum16_test.nirmal
PASS42 lib/freestanding/crypto_chain_test.nirmal
PASS42 lib/freestanding/dynamic_array_test.nirmal
PASS42 lib/freestanding/fixed_buffer_test.nirmal
PASS42 lib/freestanding/framebuffer_test.nirmal
BUILDFAIL lib/freestanding/game_loop_test.nirmal ਗ਼ਲਤੀ: invalid declaration or module
PASS42 lib/freestanding/gdt_test.nirmal
PASS42 lib/freestanding/gpio_test.nirmal
PASS42 lib/freestanding/hash_map_set_test.nirmal
PASS42 lib/freestanding/i2c_test.nirmal
PASS42 lib/freestanding/idt_gate_test.nirmal
PASS42 lib/freestanding/math_ext_test.nirmal
PASS42 lib/freestanding/memory_align_test.nirmal
PASS42 lib/freestanding/pagetable_test.nirmal
PASS42 lib/freestanding/percpu_test.nirmal
PASS42 lib/freestanding/random_test.nirmal
PASS42 lib/freestanding/result_code_test.nirmal
PASS42 lib/freestanding/spi_test.nirmal
PASS42 lib/freestanding/syscall_abi_test.nirmal
PASS42 lib/freestanding/task_queue_test.nirmal
PASS42 lib/freestanding/tensor_test.nirmal
PASS42 lib/freestanding/text_ascii_test.nirmal
PASS42 lib/freestanding/text_search_test.nirmal
PASS42 lib/freestanding/time_date_test.nirmal
PASS42 lib/freestanding/uart16550_test.nirmal
PASS42 lib/freestanding/utf8_validator_test.nirmal
PASS42 lib/json/json_builder_test.nirmal
PASS42 lib/json/json_test.nirmal
PASS42 lib/net/dns_parse_test.nirmal
PASS42 lib/net/http_parse_test.nirmal
BUILDFAIL lib/net/net_test.nirmal nirmal-self: native backend does not support this IR
PASS42 lib/path/path_norm_test.nirmal
BUILDFAIL lib/quantum/quantum_test.nirmal ਗ਼ਲਤੀ: invalid function body near expanded source byte 14202
BUILDFAIL lib/std/std_test.nirmal nirmal-self: native backend does not support this IR
PASS42 lib/storage/kv_test.nirmal
PASS42 lib/storage/page_test.nirmal
PASS42 mobile/mobile_test.nirmal
BUILDFAIL samples/cli/kv_cli_test.nirmal ਗ਼ਲਤੀ: invalid declaration or module
PASS42 samples/web/web_core_test.nirmal
TOTAL pass=43 fail=8
```

## Deleted (87 paths)
- `.github/workflows/compiler.yml`
- `.github/workflows/dreamer.yml`
- `.github/workflows/fuzz.yml`
- `.github/workflows/host-io.yml`
- `compiler/Cargo.lock`
- `compiler/Cargo.toml`
- `compiler/cross/pe_macho_prototype.py`
- `compiler/cross/test_pe_macho_prototype.py`
- `compiler/dreamer/build.sh`
- `compiler/dreamer/linux-host.c`
- `compiler/dreamer/linux-primitives.ll.in`
- `compiler/dreamer/test_dreamer.py`
- `compiler/dreamer/x86_64-linux.ld`
- `compiler/selfhost/bootstrap.sh`
- `compiler/selfhost/build-self-driver.sh`
- `compiler/selfhost/differential.py`
- `compiler/selfhost/driver_posix.c`
- `compiler/selfhost/emit-cache.sh`
- `compiler/selfhost/target_guard.py`
- `compiler/selfhost/test_self_driver.py`
- `compiler/selfhost/test_target_guard.py`
- `compiler/src/check.rs`
- `compiler/src/diagnostic.rs`
- `compiler/src/fmt.rs`
- `compiler/src/host_io.c`
- `compiler/src/intent.rs`
- `compiler/src/lib.rs`
- `compiler/src/llvm.rs`
- `compiler/src/lsp.rs`
- `compiler/src/main.rs`
- `compiler/src/modules.rs`
- `compiler/src/parser.rs`
- `compiler/src/pkg.rs`
- `compiler/src/utf8.h`
- `compiler/tests/concurrency_lib.rs`
- `compiler/tests/conformance.rs`
- `compiler/tests/dialect_cases.rs`
- `compiler/tests/dialect_forms_audit.rs`
- `compiler/tests/fuzz_harness.py`
- `compiler/tests/host_io_concurrency.sh`
- `compiler/tests/host_io_concurrency_test.c`
- `compiler/tests/json_lib.rs`
- `compiler/tests/native.rs`
- `compiler/tests/pkg_build.rs`
- `compiler/tests/quantum_lib.rs`
- `compiler/tests/systems_slices.py`
- `compiler/tests/text_values.rs`
- `kernel/bench.c`
- `kernel/bench_all.c`
- `kernel/bench_all.sh`
- `kernel/bench_anneal.c`
- `kernel/bench_anneal_fast.c`
- `kernel/bench_bee.c`
- `kernel/bench_boot.py`
- `kernel/bench_brain.c`
- `kernel/bench_catalogue.c`
- `kernel/bench_combinations.c`
- `kernel/bench_concepts.c`
- `kernel/bench_eevdf.c`
- `kernel/bench_entanglement.c`
- `kernel/bench_frames.c`
- `kernel/bench_frames_1ns.c`
- `kernel/bench_frames_1ns.rs`
- `kernel/bench_frames_1ns.zig`
- `kernel/bench_frames_batch.c`
- `kernel/bench_frames_beat.c`
- `kernel/bench_frames_memory.c`
- `kernel/bench_frames_outbox.c`
- `kernel/bench_frames_rust.rs`
- `kernel/bench_frames_scattered.c`
- `kernel/bench_frames_zig.zig`
- `kernel/bench_genetic.c`
- `kernel/bench_hardware.c`
- `kernel/bench_immune.c`
- `kernel/bench_inspiration.c`
- `kernel/bench_ipc_endpoint.c`
- `kernel/bench_kitchen.c`
- `kernel/bench_linux_baseline.c`
- `kernel/bench_nature.c`
- `kernel/bench_perfect_combo.c`
- `kernel/bench_principles.c`
- `kernel/bench_rust.rs`
- `kernel/bench_sched_variants.c`
- `kernel/bench_shortcut.c`
- `kernel/bench_tick.c`
- `kernel/bench_zig.zig`
- `lib/freestanding/gdt_bench.c`

## Added / changed
- `compiler/tests/pure_kit_test.nirmal` (Nirmal replacement acceptance test, exit 42 verified with gen2 kit)
- `README.md` (pure-kit build instructions; seed-kit warning)
- this progress entry. Blueprint NOT changed.

## Remaining non-Nirmal code EXACT (132 paths, not deleted: pure kit does not cover them yet)
- `benchmarks/alloc_bench.py`
- `benchmarks/bench.py`
- `benchmarks/core_bench.py`
- `benchmarks/dreamer/assess.py`
- `benchmarks/dreamer/chains.c`
- `benchmarks/dreamer/chains.rs`
- `benchmarks/dreamer/chains.zig`
- `benchmarks/dreamer/compare.py`
- `benchmarks/dreamer/fixtures.py`
- `benchmarks/dreamer/jobs.c`
- `benchmarks/dreamer/jobs.rs`
- `benchmarks/dreamer/jobs.zig`
- `benchmarks/dreamer/peak_probe.c`
- `benchmarks/dreamer/rules.c`
- `benchmarks/dreamer/rules.rs`
- `benchmarks/dreamer/rules.zig`
- `benchmarks/quantum_sim.py`
- `benchmarks/src/array.c`
- `benchmarks/src/array.rs`
- `benchmarks/src/array.zig`
- `benchmarks/src/branch.c`
- `benchmarks/src/branch.rs`
- `benchmarks/src/branch.zig`
- `benchmarks/src/call.c`
- `benchmarks/src/call.rs`
- `benchmarks/src/call.zig`
- `benchmarks/src/divmod.c`
- `benchmarks/src/divmod.rs`
- `benchmarks/src/divmod.zig`
- `benchmarks/src/float.c`
- `benchmarks/src/float.rs`
- `benchmarks/src/float.zig`
- `benchmarks/src/workload.c`
- `benchmarks/src/workload.rs`
- `benchmarks/src/workload.zig`
- `benchmarks/tensor_bench.c`
- `compiler/selfhost/native-tool-ir.sh`
- `compiler/selfhost/rebuild-native-driver.sh`
- `compiler/selfhost/rebuild-native-emitter.sh`
- `compiler/selfhost/rebuild-native-tools.sh`
- `dictionary/npud.py`
- `dictionary/npud_complete.py`
- `dictionary/npud_expansion.py`
- `dictionary/npud_import.py`
- `dictionary/npud_wikidata.py`
- `dictionary/npud_wikidata_batch.py`
- `dictionary/npud_wikidata_catalog.py`
- `dictionary/npud_wikidata_dump.py`
- `dictionary/test_npud.py`
- `dictionary/test_npud_complete.py`
- `dictionary/test_npud_expansion.py`
- `dictionary/test_npud_import.py`
- `dictionary/test_npud_wikidata.py`
- `dictionary/test_npud_wikidata_batch.py`
- `dictionary/test_npud_wikidata_catalog.py`
- `dictionary/test_npud_wikidata_dump.py`
- `kernel/acpi.h`
- `kernel/acpi_test.c`
- `kernel/ap.c`
- `kernel/ap.s`
- `kernel/app_io.c`
- `kernel/calc.s`
- `kernel/console.c`
- `kernel/console.sh`
- `kernel/console_test.py`
- `kernel/context.h`
- `kernel/files.c`
- `kernel/files.h`
- `kernel/files_test.c`
- `kernel/frames_test.c`
- `kernel/fuzz_validators.c`
- `kernel/guest.c`
- `kernel/guest.h`
- `kernel/handle.h`
- `kernel/handle_test.c`
- `kernel/lapic.h`
- `kernel/layout.ld`
- `kernel/loader.c`
- `kernel/loader.h`
- `kernel/loader_test.c`
- `kernel/map.c`
- `kernel/map.h`
- `kernel/map_test.c`
- `kernel/memory.c`
- `kernel/memory.sh`
- `kernel/migrate.c`
- `kernel/migrate.sh`
- `kernel/mmio.h`
- `kernel/mmio_test.c`
- `kernel/multiboot_test.py`
- `kernel/process.c`
- `kernel/qemu_wire.s`
- `kernel/qemu_wire.sh`
- `kernel/queues.h`
- `kernel/queues_test.c`
- `kernel/ring.h`
- `kernel/ring_test.c`
- `kernel/rings.c`
- `kernel/rings.h`
- `kernel/rings.s`
- `kernel/scheduler.sh`
- `kernel/scheduler_test.c`
- `kernel/shell.c`
- `kernel/shell.h`
- `kernel/shell.ld`
- `kernel/shell.s`
- `kernel/shell_confirmation_test.c`
- `kernel/shell_test.c`
- `kernel/smoke.sh`
- `kernel/smp.c`
- `kernel/spinlock.h`
- `kernel/spinlock_test.c`
- `kernel/start.s`
- `kernel/switch.s`
- `kernel/tasks.c`
- `kernel/terminal.py`
- `kernel/timer.s`
- `kernel/user.ld`
- `kernel/user.s`
- `kernel/user.sh`
- `kernel/volume.c`
- `kernel/volume.h`
- `kernel/volume_init.py`
- `kernel/volume_poll.h`
- `kernel/volume_poll_test.c`
- `kernel/volume_test.c`
- `kernel/window.s`
- `mobile/android/apk_pack.py`
- `mobile/android/build_sample.sh`
- `mobile/android/native_activity.c`
- `mobile/android/native_activity_test.c`
- `mobile/android/test_apk_pack.py`

Remaining non-code: 196 .md, 15 .tsv, 8 .json, 7 .yml (workflows corpus-audit/dictionary/shell-confirmation/wikidata-*), 3 .dream, 2 .svg, 2 .png, .gitignore x2, LICENSE. Total files 688 -> 602, .nirmal 233 -> 234.
So repo is NOT yet 100% Nirmal by GitHub Languages. Deleting the remaining 132 without replacements would break: kernel boot/OS (C/asm/ld/sh, no Nirmal boot/entry/ACPI/SMP/volume equivalents), Android (no AArch64 backend, native_activity.c + apk_pack.py), dictionary/Wikidata tools (Python, no Nirmal HTTP/JSON tool yet), C/Rust/Zig benchmark comparators (deleting them removes the C-faster proof baselines), shell staging for rebuild (4 .sh; a Nirmal driver self-rebuild command does not exist yet).

## Breakage / blockers (honest, owner must accept before merge)
1. SEED: no kit binary in repo. After merge there is NO in-repo bootstrap from source alone; an existing pure kit (gen2 hashes above) must be kept/released. This is the biggest blocker.
2. Features only in deleted Rust stage0 are GONE until ported to Nirmal: LSP, formatter, pkg manager, full checker/diagnostics, hosted threads/net/std, generics/alloc/core/quantum paths that pure kit rejects. Pure-kit build failures (8/51): lib/alloc/alloc_test, lib/concurrency/concurrency_test, lib/core/core_test, lib/freestanding/game_loop_test, lib/net/net_test, lib/quantum/quantum_test, lib/std/std_test, samples/cli/kv_cli_test.
3. CI: compiler/dreamer/fuzz/host-io workflows deleted with the old system; no pure-kit CI yet (needs seed kit in CI). Other workflows remain and still use Python/shell.
4. Dreamer/cross: C/Python/ld/ll.in deleted; dreamer .nirmal sources remain but have no build route now; PE/Mach-O prototype deleted, Windows/Mac/Android backends still not real.
5. Kernel bench comparators deleted (kernel/bench*); kernel C/asm OS itself remains (above), its build still needs C/asm toolchain + stage0-era routes in kernel/*.sh - not verified after deletion.
6. Docs/STATUS/CONTRIBUTING still describe Rust/Clang routes in places (only README top fixed); STATUS conformance claims were stage0-based and must be re-verified pure-kit before being claimed again.
7. Linux x86-64 supported subset only; LLVM IR text is still the intermediate parsed by the Nirmal backend.

## Gate results
G1 build/test: PASS for pure-kit subset (gen2=gen3, 43/51 lib exit42, pure_kit_test 42); FAIL/BLOCKED for 8 lib tests + seed/CI/Android/kernel items above. Others: NOT APPLICABLE / owner review.
No merge by worker. Owner merges only, after keeping a seed kit.
