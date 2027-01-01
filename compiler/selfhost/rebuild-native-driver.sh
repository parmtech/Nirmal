#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Rebuild the Linux x86-64 installed compiler from an existing Nirmal kit.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
compiler=$(dirname "$here")
. "$here/native-tool-ir.sh"
seed=$(CDPATH= cd -- "$1" && pwd)
parent=$(CDPATH= cd -- "$(dirname -- "$2")" && pwd)
output="$parent/$(basename -- "$2")"
test ! -e "$output"
test ! -L "$output"

stage=$(mktemp -d "$parent/.native-driver.XXXXXX")
trap 'if test -n "$stage"; then rm -rf -- "$stage"; fi' EXIT
"$here/rebuild-native-emitter.sh" "$seed" "$stage/emitter"
"$here/rebuild-native-tools.sh" "$seed" "$stage/tools" "$stage/emitter/nirmal-emitter"
cp -- "$stage/tools/nirmal-emitter" "$stage/tools/nirmal-native" "$stage/tools/nirmal-link" "$stage/"
emitter="$stage/nirmal-emitter"
backend="$stage/nirmal-native"
emit_ir() {
    status=0
    "$emitter" "$@" || status=$?
    test "$status" = 42
}

emit_ir "$here/compiler.nirmal" "$here/fmt.nirmal" "$compiler/../tools/dx/dx_readonly.nirmal" --driver-strict --single-core > "$stage/driver.ll"
emit_linux_host_ir "$emitter" "$compiler" "$compiler/native/driver-main-linux.nirmal" \
    "$stage/driver-host.ll" --extern-symbol driver_entry=native_hosted_entry
emit_ir "$compiler/native/driver-arguments-linux.nirmal" --driver-strict --single-core --driver-library \
    --extern-symbol arguments_map=native_map --extern-symbol arguments_unmap=emitter_unmap \
    --extern-symbol arguments_address=native_address --extern-symbol arguments_pointer=native_pointer \
    --extern-symbol driver_store_pointer=driver_store_pointer --extern-symbol driver_self_exe=driver_self_exe \
    > "$stage/driver-arguments.ll"
emit_ir "$compiler/native/driver-process-linux.nirmal" --driver-strict --single-core --driver-library \
    --extern-symbol driver_fcntl=driver_fcntl --extern-symbol driver_pipe2=driver_pipe2 \
    --extern-symbol driver_fork=driver_fork --extern-symbol driver_dup2=driver_dup2 \
    --extern-symbol driver_execve=driver_execve --extern-symbol driver_exit=driver_exit \
    --extern-symbol driver_wait4=driver_wait4 \
    --extern-symbol process_map=native_map --extern-symbol process_unmap=emitter_unmap \
    --extern-symbol process_close=link_linux_close --extern-symbol process_read=link_linux_read \
    --extern-symbol process_write=link_linux_write > "$stage/driver-process.ll"
emit_ir "$compiler/native/driver-files-linux.nirmal" --driver-strict --single-core --driver-library \
    --extern-symbol driver_fcntl=driver_fcntl --extern-symbol file_openat=file_openat \
    --extern-symbol file_mkdirat=file_mkdirat --extern-symbol file_unlinkat=file_unlinkat \
    --extern-symbol file_linkat=file_linkat --extern-symbol file_fstat=file_fstat \
    --extern-symbol file_statat=file_statat --extern-symbol file_pread=file_pread \
    --extern-symbol file_random=file_random --extern-symbol file_euid=file_euid \
    --extern-symbol file_map=native_map --extern-symbol file_address=native_address \
    --extern-symbol file_pointer=native_pointer --extern-symbol file_argv_at=link_linux_arg \
    --extern-symbol file_env_at=driver_argv_offset --extern-symbol file_close=link_linux_close \
    --extern-symbol file_read=link_linux_read --extern-symbol file_write=link_linux_write \
    --extern-symbol driver_fork=driver_fork --extern-symbol driver_execve=driver_execve \
    --extern-symbol driver_dup2=driver_dup2 --extern-symbol driver_pipe2=driver_pipe2 \
    --extern-symbol driver_wait4=driver_wait4 --extern-symbol driver_exit=driver_exit \
    --extern-symbol driver_kill=driver_kill --extern-symbol driver_nanosleep=driver_nanosleep \
    --extern-symbol driver_clock=driver_clock --extern-symbol driver_poll=driver_poll \
    --extern-symbol file_ftruncate=file_ftruncate --extern-symbol file_fsync=file_fsync \
    > "$stage/driver-files.ll"

"$backend" "$stage/driver.ll" --emit-object --hosted-entry > "$stage/driver.o"
"$backend" "$stage/driver-host.ll" --emit-object --emitter-runtime > "$stage/driver-host.o"
for part in arguments process files; do
    "$backend" "$stage/driver-$part.ll" --emit-object --driver-library > "$stage/driver-$part.o"
done
"$backend" --write-native-runtime > "$stage/driver-start.o"
"$backend" --write-emitter-system > "$stage/driver-host-system.o"
"$backend" --write-driver-process-system > "$stage/driver-process-system.o"
"$backend" --write-driver-file-system > "$stage/driver-file-system.o"
"$stage/nirmal-link" "$stage/driver-start.o" "$stage/driver-host-system.o" \
    "$stage/driver-process-system.o" "$stage/driver-file-system.o" "$stage/driver-host.o" \
    "$stage/driver.o" "$stage/driver-arguments.o" "$stage/driver-process.o" "$stage/driver-files.o" \
    > "$stage/nirmal-self"
chmod u+x "$stage/nirmal-self"
rm -rf -- "$stage/emitter" "$stage/tools"
mv -T --no-clobber -- "$stage" "$output"
test ! -e "$stage"
stage=
