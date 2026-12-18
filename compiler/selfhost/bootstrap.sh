#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Rebuild the emitter and verify a three-generation IR fixed point.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
compiler=$(dirname -- "$here")
clang=${NIRMAL_CLANG:-clang}

usage() {
    printf '%s\n' 'Usage: bootstrap.sh [STAGE0_BINARY] [OUTDIR]' \
        '       bootstrap.sh --from-emitter NIRMAL_EMITTER [OUTDIR]' >&2
    exit 2
}

mode=stage0
if [ "${1:-}" = --from-emitter ]; then
    [ "$#" -ge 2 ] && [ "$#" -le 3 ] || usage
    mode=emitter
    shift
elif [ "$#" -gt 2 ]; then
    usage
fi
seed=${1:-"$compiler/target/release/nirmal"}
if [ "$mode" = emitter ] && [ -z "$1" ]; then usage; fi
out=${2:-$(mktemp -d)}
mkdir -p "$out"
work=$(mktemp -d "$out/.bootstrap.XXXXXX")
trap 'rm -rf -- "$work"' EXIT

now_ms() { date +%s%3N; }
size() { wc -c < "$1" | tr -d ' '; }

emit() {
    start=$(now_ms)
    code=0
    "$1" "$here/emitter.nirmal" > "$2" || code=$?
    emit_ms=$(( $(now_ms) - start ))
    if [ "$code" -ne 42 ]; then
        printf 'FAIL: %s self-emit exit %s, expected 42\n' "$1" "$code" >&2
        exit 1
    fi
}

link() {
    ir=$1
    target=$2
    set -- -O2 -mllvm -unroll-threshold=100 -mllvm -inline-threshold=100
    if [ -n "${NIRMAL_LINKER:-}" ]; then set -- "$@" "-fuse-ld=$NIRMAL_LINKER"; fi
    "$clang" "$@" "$ir" "$work/host-io.o" -o "$target"
}

# The host runtime is shared by every emitter linked in this build.
"$clang" -O2 -mllvm -unroll-threshold=100 -mllvm -inline-threshold=100 -DNIRMAL_EMITTER_SINK -I "$compiler/src" \
    -c "$compiler/src/host_io.c" -o "$work/host-io.o"

stage1_start=$(now_ms)
if [ "$mode" = emitter ]; then
    emit "$seed" "$work/seed.ll"
    link "$work/seed.ll" "$work/stage1"
elif [ -n "${NIRMAL_LINKER:-}" ]; then
    "$seed" build "$here/emitter.nirmal" --single-core -O2 --link-arg -DNIRMAL_EMITTER_SINK \
        --linker "$NIRMAL_LINKER" -o "$work/stage1"
else
    "$seed" build "$here/emitter.nirmal" --single-core -O2 --link-arg -DNIRMAL_EMITTER_SINK -o "$work/stage1"
fi
stage1_ms=$(( $(now_ms) - stage1_start ))

emit "$work/stage1" "$work/stage1.ll"
stage1_emit_ms=$emit_ms
start=$(now_ms)
link "$work/stage1.ll" "$work/stage2"
link_ms=$(( $(now_ms) - start ))

emit "$work/stage2" "$work/stage2.ll"
stage2_emit_ms=$emit_ms
start=$(now_ms)
link "$work/stage2.ll" "$work/stage3"
link3_ms=$(( $(now_ms) - start ))

emit "$work/stage3" "$work/stage3.ll"
stage3_emit_ms=$emit_ms

if ! cmp -s "$work/stage1.ll" "$work/stage2.ll" || \
   ! cmp -s "$work/stage2.ll" "$work/stage3.ll"; then
    echo "FAIL: stage1/stage2/stage3 IR differ" >&2
    sha256sum "$work/stage1.ll" "$work/stage2.ll" "$work/stage3.ll" >&2
    exit 1
fi
for stage in stage1 stage2 stage3; do
    mv -f -- "$work/$stage.ll" "$out/$stage.ll"
    mv -f -- "$work/$stage" "$out/$stage"
done

echo "PASS bootstrap byte-identical"
echo "seed_mode=$mode"
echo "source_bytes=$(size "$here/emitter.nirmal")"
echo "stage1_bytes=$(size "$out/stage1") stage1_build_ms=$stage1_ms"
echo "stage2_bytes=$(size "$out/stage2") stage2_link_ms=$link_ms"
echo "stage3_bytes=$(size "$out/stage3") stage3_link_ms=$link3_ms"
echo "ir_bytes=$(size "$out/stage1.ll")"
echo "ir_sha256=$(sha256sum "$out/stage1.ll" | cut -d' ' -f1)"
echo "self_emit_ms stage1=$stage1_emit_ms stage2=$stage2_emit_ms stage3=$stage3_emit_ms"
echo "linker=${NIRMAL_LINKER:-default} clang=$clang out=$out"
