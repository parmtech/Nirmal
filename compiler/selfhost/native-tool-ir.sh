#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Common IR generation for both native-tool build paths.

emit_linker_ir() {
    status=0
    "$1" "$2/native/guest-elf.nirmal" "$2/native/link-x86-64.nirmal" \
        --driver-strict --single-core --driver-library \
        --extern-symbol link_buffer=link_linux_buffer --extern-symbol link_arg_at=link_linux_arg \
        --extern-symbol link_open=link_linux_open --extern-symbol link_read=link_linux_read \
        --extern-symbol link_write=link_linux_write --extern-symbol link_close=link_linux_close \
        > "$3" || status=$?
    test "$status" = 42
}

emit_backend_ir() {
    status=0
    "$1" "$2/native/decimal-float.nirmal" "$2/native/x86-64.nirmal" \
        "$2/native/kernel-shims-x86-64.nirmal" "$2/native/hosted-runtime.nirmal" "$2/native/backend-linux.nirmal" \
        --driver-strict --single-core --driver-library \
        --extern-symbol native_arg=link_linux_arg --extern-symbol native_open=link_linux_open \
        --extern-symbol native_read=link_linux_read --extern-symbol native_write=link_linux_write \
        --extern-symbol native_close=link_linux_close --extern-symbol native_map=native_map \
        --extern-symbol native_text=native_text --extern-symbol native_address=native_address \
        --extern-symbol native_pointer=native_pointer > "$3" || status=$?
    test "$status" = 42
}

emit_linux_host_ir() {
    emitter=$1
    compiler_dir=$2
    startup=$3
    destination=$4
    shift 4
    status=0
    "$emitter" "$compiler_dir/native/utf8-memory.nirmal" \
        "$compiler_dir/native/emitter-linux.nirmal" "$startup" \
        --driver-strict --single-core --driver-library "$@" \
        --extern-symbol linux_arg=link_linux_arg \
        --extern-symbol native_open=link_linux_open --extern-symbol native_read=link_linux_read \
        --extern-symbol native_write=link_linux_write --extern-symbol native_close=link_linux_close \
        --extern-symbol native_unmap=emitter_unmap --extern-symbol native_block_sigpipe=emitter_block_sigpipe \
        --extern-symbol native_map=native_map --extern-symbol native_address=native_address \
        --extern-symbol native_pointer=native_pointer --extern-symbol copy_bytes=memcpy \
        > "$destination" || status=$?
    test "$status" = 42
}
