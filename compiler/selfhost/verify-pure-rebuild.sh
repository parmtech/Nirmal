#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Fail-closed pure-rebuild proof (NIR-BOOT-03, conversion B).
#
# Usage: verify-pure-rebuild.sh SEED_KIT_DIR OUTPUT_DIR
#
# Rebuilds the native kit twice from source using only the seed kit
# (gen1), then using gen1 itself (gen2), with every C/Rust toolchain
# entry point poisoned on PATH: clang, cc, gcc, cargo, rustc and ld
# are replaced by shims that record the attempt and exit 99. PASS
# requires all of:
#   1. neither rebuild invokes a poisoned tool;
#   2. the rebuild scripts contain no reference to those tools;
#   3. gen1 and gen2 kits are byte-identical, file for file;
#   4. every gen2 executable is an x86-64 ELF with no PT_INTERP
#      (no libc interpreter is loaded at run time);
#   5. gen2 nirmal-self builds a hello program that exits 42,
#      run with an empty environment.
# This proves the kit rebuilds itself without a C/Rust toolchain.
# It does NOT erase seed ancestry: how the seed kit itself was first
# produced is documented in docs/SEED-ANCESTRY.md.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
seed=$(CDPATH= cd -- "$1" && pwd)
parent=$(CDPATH= cd -- "$(dirname -- "$2")" && pwd)
output="$parent/$(basename -- "$2")"
test ! -e "$output"
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    test -x "$seed/$tool"
done

# 2. Static audit: rebuild path must not even name a C/Rust tool.
if grep -nE '\b(clang|cc|gcc|cargo|rustc|ld)\b' \
    "$here/rebuild-native-driver.sh" \
    "$here/rebuild-native-emitter.sh" \
    "$here/rebuild-native-tools.sh" \
    "$here/native-tool-ir.sh"; then
    echo "FAIL: rebuild scripts reference a C/Rust toolchain tool" >&2
    exit 1
fi

work=$(mktemp -d "$parent/.pure-rebuild.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/poison"
for tool in clang clang-19 cc gcc cargo rustc ld; do
    printf '#!/bin/sh\necho %s >> "%s/invoked"\nexit 99\n' \
        "$tool" "$work" > "$work/poison/$tool"
    chmod +x "$work/poison/$tool"
done

# 1. Two generations under the poisoned PATH, empty environment
#    apart from PATH itself.
env -i PATH="$work/poison:/usr/bin:/bin" \
    /bin/sh "$here/rebuild-native-driver.sh" "$seed" "$work/gen1"
env -i PATH="$work/poison:/usr/bin:/bin" \
    /bin/sh "$here/rebuild-native-driver.sh" "$work/gen1" "$work/gen2"
if test -e "$work/invoked"; then
    echo "FAIL: poisoned tool invoked: $(cat "$work/invoked")" >&2
    exit 1
fi

# 3. Byte identity, every file.
diff -rq "$work/gen1" "$work/gen2" > "$work/diff.txt" || {
    cat "$work/diff.txt" >&2
    echo "FAIL: gen1 and gen2 kits differ" >&2
    exit 1
}

# 4. No ELF interpreter in any gen2 executable.
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    LC_ALL=C readelf -h -l "$work/gen2/$tool" > "$work/headers"
    grep -Eq 'Machine: +Advanced Micro Devices X86-64' "$work/headers"
    grep -Eq 'Class: +ELF64' "$work/headers"
    if grep -q INTERP "$work/headers"; then
        echo "FAIL: $tool has a PT_INTERP segment" >&2
        exit 1
    fi
done

# 5. Hello program, empty environment, exit 42.
printf '%s\n' 'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }' > "$work/hello.nirmal"
env -i "$work/gen2/nirmal-self" build "$work/hello.nirmal" -o "$work/hello"
set +e
env -i "$work/hello"
rc=$?
set -e
test "$rc" = 42

mkdir "$output"
cp -a "$work/gen2/." "$output/"
echo "PASS pure rebuild: gen1 = gen2 byte-identical, no clang/cc/gcc/cargo/rustc/ld invoked, no PT_INTERP, hello exits 42"
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    sha256sum "$output/$tool"
done
