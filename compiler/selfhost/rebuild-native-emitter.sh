#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Build the Linux x86-64 emitter with an existing Nirmal backend and linker.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
compiler=$(dirname "$here")
seed=$(CDPATH= cd -- "$1" && pwd)
parent=$(CDPATH= cd -- "$(dirname -- "$2")" && pwd)
output="$parent/$(basename -- "$2")"
emitter="${3:-$seed/nirmal-emitter}"
test ! -e "$output"
test ! -L "$output"

stage=$(mktemp -d "$parent/.native-emitter.XXXXXX")
trap 'if test -n "$stage"; then rm -rf -- "$stage"; fi' EXIT
emit_ir() {
    status=0
    "$emitter" "$@" || status=$?
    test "$status" = 42
}
emit_ir "$here/emitter.nirmal" > "$stage/emitter.ll"
emit_ir "$compiler/native/emitter-linux.nirmal" --driver-strict --single-core --driver-library \
    --extern-symbol linux_arg=link_linux_arg --extern-symbol emitter_entry=native_hosted_entry \
    --extern-symbol native_open=link_linux_open --extern-symbol native_read=link_linux_read \
    --extern-symbol native_write=link_linux_write --extern-symbol native_close=link_linux_close \
    --extern-symbol native_unmap=emitter_unmap --extern-symbol native_block_sigpipe=emitter_block_sigpipe \
    --extern-symbol native_map=native_map --extern-symbol native_address=native_address \
    --extern-symbol native_pointer=native_pointer --extern-symbol copy_bytes=memcpy \
    > "$stage/emitter-linux.ll"
"$seed/nirmal-native" "$stage/emitter.ll" --emit-object --hosted-entry > "$stage/emitter.o"
"$seed/nirmal-native" "$stage/emitter-linux.ll" --emit-object --emitter-runtime > "$stage/emitter-linux.o"
"$seed/nirmal-native" --write-native-runtime > "$stage/emitter-start.o"
"$seed/nirmal-native" --write-emitter-system > "$stage/emitter-system.o"
"$seed/nirmal-link" "$stage/emitter-start.o" "$stage/emitter-system.o" \
    "$stage/emitter-linux.o" "$stage/emitter.o" > "$stage/nirmal-emitter"
chmod u+x "$stage/nirmal-emitter"
mv -T --no-clobber -- "$stage" "$output"
test ! -e "$stage"
stage=
