#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Fail-closed pure-rebuild proof (NIR-BOOT-03, conversion B).
#
# Usage: verify-pure-rebuild.sh SEED_KIT_DIR OUTPUT_DIR
#
# Rebuilds the native kit from source using only the seed kit
# (gen1), then iterates: each generation rebuilds the kit from
# the same source, until two consecutive generations are
# byte-identical (a fixed point), with every C/Rust toolchain
# entry point poisoned on PATH: clang, cc, gcc, cargo, rustc and ld
# are replaced by shims that record the attempt and exit 99. PASS
# requires all of:
#   1. neither rebuild invokes a poisoned tool;
#   2. the rebuild scripts contain no reference to those tools;
#   3. two consecutive generations are byte-identical, file for
#      file, reached within 4 generations. gen1 = gen2 when the
#      seed already matches the source; a backend codegen change
#      legitimately shifts the first generations (the new backend
#      first compiles itself with the old codegen, then with the
#      new), so the fixed point may be gen3 = gen4. Requiring
#      gen1 = gen2 would force a seed republish for every codegen
#      change without proving anything more: the fixed point is
#      the proof that the kit rebuilds itself byte for byte.
#      Non-convergence within 4 generations fails closed.
#   4. every output executable is an x86-64 ELF with no PT_INTERP
#      (no libc interpreter is loaded at run time);
#   5. output nirmal-self builds a hello program that exits 42,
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

# 1+3. Iterate generations under the poisoned PATH, empty
#    environment apart from PATH itself, until two consecutive
#    kits are byte-identical (fixed point), at most 4 generations.
prev="$seed"
gen=0
fixed=""
while test "$gen" -lt 4; do
    gen=$((gen + 1))
    env -i PATH="$work/poison:/usr/bin:/bin" \
        /bin/sh "$here/rebuild-native-driver.sh" "$prev" "$work/gen$gen"
    if test -e "$work/invoked"; then
        echo "FAIL: poisoned tool invoked: $(cat "$work/invoked")" >&2
        exit 1
    fi
    if test "$gen" -ge 2 && diff -rq "$work/gen$((gen - 1))" "$work/gen$gen" \
            > "$work/diff.txt"; then
        fixed="gen$((gen - 1)) = gen$gen"
        break
    fi
    if test "$gen" -ge 2; then
        echo "bootstrap: gen$((gen - 1)) != gen$gen (codegen shift), iterating"
        cat "$work/diff.txt"
    fi
    prev="$work/gen$gen"
done
if test -z "$fixed"; then
    echo "FAIL: no byte-identical fixed point within 4 generations" >&2
    cat "$work/diff.txt" >&2 || true
    exit 1
fi
echo "bootstrap fixed point: $fixed byte-identical"
final="$work/gen$gen"

# 4. No ELF interpreter in any output executable.
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    LC_ALL=C readelf -h -l "$final/$tool" > "$work/headers"
    grep -Eq 'Machine: +Advanced Micro Devices X86-64' "$work/headers"
    grep -Eq 'Class: +ELF64' "$work/headers"
    if grep -q INTERP "$work/headers"; then
        echo "FAIL: $tool has a PT_INTERP segment" >&2
        exit 1
    fi
done

# 5. Hello program, empty environment, exit 42.
printf '%s\n' 'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }' > "$work/hello.nirmal"
env -i "$final/nirmal-self" build "$work/hello.nirmal" -o "$work/hello"
set +e
env -i "$work/hello"
rc=$?
set -e
test "$rc" = 42

mkdir "$output"
cp -a "$final/." "$output/"
echo "PASS pure rebuild: $fixed byte-identical fixed point, no clang/cc/gcc/cargo/rustc/ld invoked, no PT_INTERP, hello exits 42"
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    sha256sum "$output/$tool"
done
