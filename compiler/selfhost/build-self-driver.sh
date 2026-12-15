#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Compile the installed Nirmal driver using the stage3 fixed point.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
compiler=$(dirname "$here")
bootstrap=$1
out=$2
clang=${NIRMAL_CLANG:-clang}
mkdir -p "$out"
out=$(CDPATH= cd -- "$out" && pwd)
test ! -e "$out/nirmal-self"
test ! -e "$out/nirmal-emitter"
cp "$bootstrap/stage3" "$out/nirmal-emitter"
set +e
"$out/nirmal-emitter" "$here/compiler.nirmal" --driver-strict > "$out/driver.ll"
rc=$?
set -e
test "$rc" = 42
"$clang" -O2 -c "$compiler/src/host_io.c" -I "$compiler/src" -o "$out/nirmal-host-io.o" &
host_io_job=$!
status=0
"$clang" -std=c11 -Wall -Wextra -Werror -O2 -c "$here/driver_posix.c" -o "$out/driver-posix.o" || status=$?
wait "$host_io_job"
test "$status" -eq 0
candidate=$(mktemp "$out/.nirmal-self.XXXXXX")
trap 'rm -f -- "$candidate"' EXIT
"$clang" -Os "$out/driver.ll" "$out/driver-posix.o" "$out/nirmal-host-io.o" -o "$candidate"
if ! "$candidate" --check-host-abi "$here/driver_posix.c" "$out/driver.ll"; then
    printf 'Nirmal driver host ABI mismatch\n' >&2
    exit 1
fi
status=0
"$out/nirmal-emitter" "$compiler/native/x86-64.nirmal" --driver-strict --single-core \
    --extern-symbol native_byte=putchar --extern-symbol native_flush=fflush > "$out/native.ll" || status=$?
test "$status" -eq 42
"$clang" -O2 "$out/native.ll" "$out/nirmal-host-io.o" -o "$out/nirmal-native"
status=0
"$out/nirmal-emitter" "$compiler/native/link-x86-64.nirmal" --driver-strict --single-core --driver-library \
    --extern-symbol link_buffer=link_linux_buffer --extern-symbol link_arg_at=link_linux_arg \
    --extern-symbol link_open=link_linux_open --extern-symbol link_read=link_linux_read \
    --extern-symbol link_write=link_linux_write --extern-symbol link_close=link_linux_close \
    > "$out/native-link.ll" || status=$?
test "$status" = 42
"$out/nirmal-native" --write-link-runtime > "$out/native-link-runtime.o"
"$clang" -O2 -ffreestanding -fno-stack-protector -nostdlib -static \
    -Wl,--build-id=none,-e,_start "$out/native-link.ll" "$out/native-link-runtime.o" -o "$out/nirmal-link"
ln -- "$candidate" "$out/nirmal-self"
echo "SELF_DRIVER_BUILD_OK"
