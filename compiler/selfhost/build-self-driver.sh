#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Compile the installed Nirmal driver using the stage3 fixed point.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
compiler=$(dirname "$here")
. "$here/native-tool-ir.sh"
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
owned_seed=
owned_backend=
owned_backend_ir=
trap 'rm -f -- "$candidate"; if [ -n "$owned_seed" ]; then rm -f -- "$owned_seed"; fi; if [ -n "$owned_backend" ]; then rm -f -- "$owned_backend" "$owned_backend_ir"; fi' EXIT
"$clang" -Os "$out/driver.ll" "$out/driver-posix.o" "$out/nirmal-host-io.o" -o "$candidate"
if ! "$candidate" --check-host-abi "$here/driver_posix.c" "$out/driver.ll"; then
    printf 'Nirmal driver host ABI mismatch\n' >&2
    exit 1
fi
backend_seed=${NIRMAL_NATIVE_BACKEND:-}
if [ -z "$backend_seed" ]; then
    owned_backend=$(mktemp "$out/.native-backend-seed.XXXXXX")
    owned_backend_ir=$(mktemp "$out/.native-backend-seed.XXXXXX.ll")
    status=0
    "$out/nirmal-emitter" "$compiler/native/decimal-float.nirmal" "$compiler/native/x86-64.nirmal" \
        "$compiler/native/kernel-shims-x86-64.nirmal" "$compiler/native/hosted-runtime.nirmal" "$compiler/native/backend-hosted.nirmal" \
        --driver-strict --single-core --extern-symbol native_byte=putchar --extern-symbol native_flush=fflush \
        > "$owned_backend_ir" || status=$?
    if [ "$status" != 42 ]; then cat "$owned_backend_ir" >&2; fi
    test "$status" = 42
    "$clang" -O2 "$owned_backend_ir" "$out/nirmal-host-io.o" -o "$owned_backend"
    backend_seed=$owned_backend
fi
emit_linker_ir "$out/nirmal-emitter" "$compiler" "$out/native-link.ll"
"$backend_seed" --write-link-runtime > "$out/native-link-runtime.o"
"$clang" -O2 -ffreestanding -fno-stack-protector -fno-asynchronous-unwind-tables \
    -fno-unwind-tables -fno-addrsig -c "$out/native-link.ll" -o "$out/native-link.o"
linker_seed=${NIRMAL_NATIVE_LINKER:-}
if [ -z "$linker_seed" ]; then
    owned_seed=$(mktemp "$out/.native-link-seed.XXXXXX")
    "$clang" -nostdlib -static -Wl,--build-id=none,-e,_start \
        "$out/native-link-runtime.o" "$out/native-link.o" -o "$owned_seed"
    linker_seed=$owned_seed
fi
"$linker_seed" "$out/native-link-runtime.o" "$out/native-link.o" > "$out/nirmal-link"
chmod u+x "$out/nirmal-link"
emit_backend_ir "$out/nirmal-emitter" "$compiler" "$out/native.ll"
"$backend_seed" --write-native-runtime > "$out/native-runtime.o"
"$clang" -O2 -ffreestanding -fno-stack-protector -fno-asynchronous-unwind-tables \
    -fno-unwind-tables -fno-addrsig -c "$out/native.ll" -o "$out/native.o"
"$out/nirmal-link" "$out/native-runtime.o" "$out/native.o" > "$out/nirmal-native"
chmod u+x "$out/nirmal-native"
# Keep the already-built platform object in the kit for a subsequent
# self-rebuild. No C or Rust compilation is performed in that rebuild.
cp "$out/driver-posix.o" "$out/nirmal-driver-posix.o"
ln -- "$candidate" "$out/nirmal-self"
echo "SELF_DRIVER_BUILD_OK"
