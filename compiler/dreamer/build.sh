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
    ir_output=$1
    shift
    status=0
    "$emitter" "$@" --driver-strict --single-core --entry 'ਮੁੱਖ' > "$ir_output" || status=$?
    if [ "$status" -ne 42 ]; then
        cat "$ir_output" >&2
        exit 1
    fi
}

(
    emit "$work/lower.ll" "$here/lower-linux.nirmal" "$here/pack-elf.nirmal" "$here/write-start.nirmal" \
        --extern-symbol elf_input_byte=getchar --extern-symbol elf_output_byte=putchar \
        --extern-symbol elf_seek=lseek --extern-symbol elf_flush=fflush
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
emit "$work/raw.ll" "$here/engine.nirmal" &
engine_job=$!
wait "$lower_job" || status=1
wait "$host_job" || status=1
wait "$engine_job" || status=1
test "$status" -eq 0
if ! "$work/lower" "$work/raw.ll" "$here/linux-primitives.ll.in" > "$work/engine.ll"; then
    printf 'Dreamer emitter ABI or Linux primitive template mismatch\n' >&2
    exit 1
fi
"$work/lower" --write-start-object > "$work/start.o"
"$clang" --target=x86_64-unknown-linux-gnu -O2 -flto -ffreestanding -fno-stack-protector -fPIE \
    -nostdlib -pie -fuse-ld=lld -Wl,-mllvm,-align-all-functions=1 -Wl,--icf=safe,--threads=1,--no-dynamic-linker,-e,_start,--build-id=none \
    -Xlinker -T -Xlinker "$here/x86_64-linux.ld" \
    "$work/engine.ll" "$work/start.o" "$work/host.o" -o "$work/linked"
if ! "$work/lower" --pack-elf < "$work/linked" > "$work/dreamer"; then
    printf 'Unexpected Dreamer executable layout\n' >&2
    exit 1
fi
chmod --reference="$work/linked" "$work/dreamer"
mv -fT -- "$work/dreamer" "$out"
