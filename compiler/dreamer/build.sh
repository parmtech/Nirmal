#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
set -eu
if [ "$#" -ne 2 ]; then
    printf 'Usage: %s NIRMAL_EMITTER OUTPUT\n' "$0" >&2
    exit 2
fi
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
clang=${NIRMAL_CLANG:-clang}
emitter=$1
out=$2
work=$(mktemp -d "$(dirname -- "$out")/.dreamer-build.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
emit() {
    status=0
    "$emitter" "$1" --driver-strict --single-core --entry 'ਮੁੱਖ' > "$2" || status=$?
    if [ "$status" -ne 42 ]; then
        cat "$2" >&2
        exit 1
    fi
}

(
    emit "$here/lower-linux.nirmal" "$work/lower.ll"
    "$clang" -O0 -fuse-ld=lld "$work/lower.ll" "$here/../src/host_io.c" \
        -I "$here/../src" -o "$work/lower"
) &
lower_job=$!
"$clang" --target=x86_64-unknown-linux-gnu -Oz -flto -ffreestanding -fno-stack-protector -fPIE \
    -DFACTS_OPEN=pub22476608 -DFACTS_VALUE=pub25540253 -DFACTS_PAIR=pub14558262 \
    -DPACK_SYMBOL=pub17367506 -DCHUNK_ADD=pub15728989 -DCHUNK_FLUSH=pub8057153 \
    -DSTREAM_NEXT=pub19705571 -DSTREAM_WINDOW=65536 -DOUTPUT_BYTES=16384 -DORDINARY_OUTPUT_BYTES=6144 \
    -DTEXT_RELEASE=pub21122939 -DSNAPSHOT_WINDOW=16384 -DSMALL_VALIDATION=4096 \
    -DSTREAM_STORE=pub29740856 -DSTREAM_COMMIT=pub19274294 \
    -I "$here/../src" -c "$here/linux-host.c" -o "$work/host.o" &
host_job=$!
status=0
emit "$here/engine.nirmal" "$work/raw.ll" &
engine_job=$!
wait "$lower_job" || status=1
wait "$host_job" || status=1
wait "$engine_job" || status=1
test "$status" -eq 0
if ! "$work/lower" "$work/raw.ll" "$here/linux-primitives.ll.in" > "$work/engine.ll"; then
    printf 'Dreamer emitter ABI or Linux primitive template mismatch\n' >&2
    exit 1
fi
"$clang" --target=x86_64-unknown-linux-gnu -O2 -flto -ffreestanding -fno-stack-protector -fPIE \
    -nostdlib -pie -fuse-ld=lld -Wl,-mllvm,-align-all-functions=1 -Wl,--icf=safe,--threads=1,--no-dynamic-linker,-e,_start,--build-id=none \
    -Xlinker -T -Xlinker "$here/x86_64-linux.ld" \
    "$work/engine.ll" "$here/start.s" "$work/host.o" -o "$work/dreamer"
strip --strip-section-headers "$work/dreamer"
mv -fT -- "$work/dreamer" "$out"
