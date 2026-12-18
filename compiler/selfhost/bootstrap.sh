#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# C17 bootstrap proof, one command, fail-closed:
#   stage0 (Rust) builds stage1 (emitter.nirmal);
#   stage1 emits IR for its own source; clang links stage2;
#   stage2 emits IR for the same source; clang links stage3
#   from stage2's IR and stage3 emits again.
# PASS only if all emits exit 42 and stage1/stage2/stage3 IR
# is byte-identical (fixed point, full-compiler bootstrap).
# Usage: bootstrap.sh [STAGE0_BINARY] [OUTDIR]
# Env: NIRMAL_CLANG (default clang), NIRMAL_LINKER (e.g. lld;
# passed to both the stage0 build and the stage2 link).
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
compiler=$(dirname -- "$here")
stage0=${1:-"$compiler/target/release/nirmal"}
out=${2:-$(mktemp -d)}
clang=${NIRMAL_CLANG:-clang}
mkdir -p "$out"

linker_arg=""
if [ -n "${NIRMAL_LINKER:-}" ]; then
    linker_arg="-fuse-ld=$NIRMAL_LINKER"
fi

now_ms() { date +%s%3N; }
size() { wc -c < "$1" | tr -d ' '; }

# Stage1: stage0 compiles the self-hosted emitter. The linker
# choice goes through the driver's own --linker (C17), so this
# also proves that path end to end.
start=$(now_ms)
if [ -n "${NIRMAL_LINKER:-}" ]; then
    "$stage0" build "$here/emitter.nirmal" --single-core -O2 --link-arg -DNIRMAL_EMITTER_SINK \
        --linker "$NIRMAL_LINKER" -o "$out/stage1"
else
    "$stage0" build "$here/emitter.nirmal" --single-core -O2 --link-arg -DNIRMAL_EMITTER_SINK \
        -o "$out/stage1"
fi
stage1_ms=$(( $(now_ms) - start ))

emit() { # $1 = emitter binary, $2 = IR file; exit 42 is success
    start=$(now_ms)
    set +e
    "$1" "$here/emitter.nirmal" > "$2"
    code=$?
    set -e
    emit_ms=$(( $(now_ms) - start ))
    if [ "$code" -ne 42 ]; then
        echo "FAIL: $1 self-emit exit $code, expected 42" >&2
        exit 1
    fi
}

emit "$out/stage1" "$out/stage1.ll"
stage1_emit_ms=$emit_ms

# Stage2: clang links stage1's IR with the host runtime. Use the same
# measured inlining and unrolling budgets for both packaged emitter
# generations. These affect the emitter executable only.
start=$(now_ms)
# shellcheck disable=SC2086 # linker_arg is one optional flag
"$clang" -O2 -mllvm -unroll-threshold=100 -mllvm -inline-threshold=100 $linker_arg "$out/stage1.ll" \
    -DNIRMAL_EMITTER_SINK "$compiler/src/host_io.c" -I "$compiler/src" -o "$out/stage2"
link_ms=$(( $(now_ms) - start ))

emit "$out/stage2" "$out/stage2.ll"
stage2_emit_ms=$emit_ms

# Stage3: fixed-point check, no stage0 involvement past stage1.
start=$(now_ms)
# shellcheck disable=SC2086 # linker_arg is one optional flag
"$clang" -O2 -mllvm -unroll-threshold=100 -mllvm -inline-threshold=100 $linker_arg "$out/stage2.ll" \
    -DNIRMAL_EMITTER_SINK "$compiler/src/host_io.c" -I "$compiler/src" -o "$out/stage3"
link3_ms=$(( $(now_ms) - start ))

emit "$out/stage3" "$out/stage3.ll"
stage3_emit_ms=$emit_ms

if ! cmp -s "$out/stage1.ll" "$out/stage2.ll" || \
   ! cmp -s "$out/stage2.ll" "$out/stage3.ll"; then
    echo "FAIL: stage1/stage2/stage3 IR differ" >&2
    sha256sum "$out/stage1.ll" "$out/stage2.ll" "$out/stage3.ll" >&2
    exit 1
fi

echo "PASS bootstrap byte-identical"
echo "source_bytes=$(size "$here/emitter.nirmal")"
echo "stage1_bytes=$(size "$out/stage1") stage1_build_ms=$stage1_ms"
echo "stage2_bytes=$(size "$out/stage2") stage2_link_ms=$link_ms"
echo "stage3_bytes=$(size "$out/stage3") stage3_link_ms=$link3_ms"
echo "ir_bytes=$(size "$out/stage1.ll")"
echo "ir_sha256=$(sha256sum "$out/stage1.ll" | cut -d' ' -f1)"
echo "self_emit_ms stage1=$stage1_emit_ms stage2=$stage2_emit_ms stage3=$stage3_emit_ms"
echo "linker=${NIRMAL_LINKER:-default} clang=$clang out=$out"
