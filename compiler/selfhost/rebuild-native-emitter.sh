#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Build the Linux x86-64 emitter with an existing Nirmal backend and linker.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
compiler=$(dirname "$here")
. "$here/native-tool-ir.sh"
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
emit_linux_host_ir "$emitter" "$compiler" "$compiler/native/emitter-main-linux.nirmal" \
    "$stage/emitter-linux.ll" --extern-symbol emitter_entry=native_hosted_entry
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
