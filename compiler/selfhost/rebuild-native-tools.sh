#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Rebuild the Linux x86-64 backend and linker from an existing Nirmal kit.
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

stage=$(mktemp -d "$parent/.native-tools.XXXXXX")
trap 'if test -n "$stage"; then rm -rf -- "$stage"; fi' EXIT
cp -- "$emitter" "$stage/nirmal-emitter"
emit_linker_ir "$stage/nirmal-emitter" "$compiler" "$stage/native-link.ll"
emit_backend_ir "$stage/nirmal-emitter" "$compiler" "$stage/native.ll"
"$seed/nirmal-native" --write-link-runtime > "$stage/native-link-runtime.o"
"$seed/nirmal-native" --write-native-runtime > "$stage/native-runtime.o"
"$seed/nirmal-native" "$stage/native-link.ll" --emit-object --driver-library > "$stage/native-link.o"
"$seed/nirmal-native" "$stage/native.ll" --emit-object --driver-library > "$stage/native.o"
"$seed/nirmal-link" "$stage/native-link-runtime.o" "$stage/native-link.o" > "$stage/nirmal-link"
"$seed/nirmal-link" "$stage/native-runtime.o" "$stage/native.o" > "$stage/nirmal-native"
chmod u+x "$stage/nirmal-link" "$stage/nirmal-native"
mv -T --no-clobber -- "$stage" "$output"
test ! -e "$stage"
stage=
