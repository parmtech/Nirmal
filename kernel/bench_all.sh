#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Optional four-language benchmark. Run from the repository root after
# building the compiler and kernel/build/scheduler-O2.o (kernel/smoke.sh
# --build-only). Skips cleanly when rustc or zig is unavailable.
set -eu
command -v rustc >/dev/null 2>&1 || { echo "bench_all: rustc missing, skipped"; exit 0; }
command -v zig >/dev/null 2>&1 || { echo "bench_all: zig missing, skipped"; exit 0; }
out=kernel/build
rustc --edition 2021 -O -C overflow-checks=on --crate-type staticlib \
    kernel/bench_rust.rs -o "$out/bench_rust.a"
zig build-obj -O ReleaseSafe kernel/bench_zig.zig -femit-bin="$out/bench_zig.o"
cc -O2 -no-pie kernel/bench_all.c "$out/scheduler-O2.o" \
    "$out/bench_rust.a" "$out/bench_zig.o" -lpthread -ldl -o "$out/bench_all"
"$out/bench_all"
