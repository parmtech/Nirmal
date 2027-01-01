#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Pure-kit CI gate: seed -> generations -> byte-identical fixed
# point bootstrap (gen1 = gen2, or later after a codegen change),
# 63/63 library tests, seed-vs-rebuilt differential. Fail closed.
# Gate definition: pure-kit-gate-manifest.txt, validated in
# Nirmal by pure_kit_gate.nirmal; this script cross-checks the
# manifest against the tree and owns process orchestration.
#
# Usage: pure-kit-ci.sh SEED_KIT_DIR OUTPUT_DIR   (run from repo root)
#
# No Rust, C, Python or Clang fallback exists in this path: those
# entry points (and ld) are poisoned on PATH, the rebuild scripts are
# grep-audited for them, and every build/test runs with an otherwise
# empty environment. Any mismatch, missing file, wrong test count or
# poisoned-tool invocation exits non-zero. There is no skip flag.
set -eu
umask 022
LC_ALL=C
export LC_ALL

seed=$(CDPATH= cd -- "$1" && pwd)
out_parent=$(CDPATH= cd -- "$(dirname -- "$2")" && pwd)
out="$out_parent/$(basename -- "$2")"
test ! -e "$out"
test -f compiler/selfhost/compiler.nirmal || {
    echo "FAIL: run from repository root" >&2; exit 1; }
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    test -x "$seed/$tool" || { echo "FAIL: seed missing $tool" >&2; exit 1; }
done

mkdir -p "$out"
work=$(mktemp -d "$out_parent/.pure-kit-ci.XXXXXX")
trap 'rm -rf -- "$work"' EXIT

# Gate definition is authoritative in the manifest and validated
# in Nirmal (pure_kit_gate.nirmal, run in CI with the rebuilt
# kit). This shell cross-check fails closed if the tree drifts
# from the manifest: a new/removed/renamed test or corpus file
# must update the manifest and validator in the same review.
manifest=compiler/selfhost/pure-kit-gate-manifest.txt
test -f "$manifest" || {
    echo "FAIL: gate manifest missing" >&2; exit 1; }
sed -n 's/^library_test=//p' "$manifest" | sort \
    > "$work/manifest-lib.txt"
find lib -name '*_test.nirmal' | sort > "$work/found-lib.txt"
if ! cmp -s "$work/manifest-lib.txt" "$work/found-lib.txt"; then
    echo "FAIL: library tests differ from gate manifest" >&2
    diff "$work/manifest-lib.txt" "$work/found-lib.txt" >&2 || true
    exit 1
fi
sed -n 's/^corpus=//p' "$manifest" | sort \
    > "$work/manifest-corpus.txt"
{ find compiler/tests/fixtures -name '*.nirmal'
  printf '%s\n' compiler/tests/pure_kit_test.nirmal
} | sort > "$work/found-corpus.txt"
if ! cmp -s "$work/manifest-corpus.txt" "$work/found-corpus.txt"; then
    echo "FAIL: differential corpus differs from gate manifest" >&2
    diff "$work/manifest-corpus.txt" "$work/found-corpus.txt" >&2 || true
    exit 1
fi
echo "PASS gate manifest matches tree: library 63, corpus 67"

# Poison every non-Nirmal toolchain entry point.
mkdir "$work/poison"
for tool in clang clang-18 clang-19 cc gcc cargo rustc python python3 ld; do
    printf '#!/bin/sh\necho %s >> "%s/invoked"\nexit 99\n' \
        "$tool" "$work" > "$work/poison/$tool"
    chmod +x "$work/poison/$tool"
done
clean_path="$work/poison:/usr/bin:/bin"

# Static audit: the rebuild path must not even name those tools.
if grep -nE '\b(clang|cc|gcc|cargo|rustc|python3?|ld)\b' \
    compiler/selfhost/rebuild-native-driver.sh \
    compiler/selfhost/rebuild-native-emitter.sh \
    compiler/selfhost/rebuild-native-tools.sh \
    compiler/selfhost/native-tool-ir.sh; then
    echo "FAIL: rebuild scripts reference a non-Nirmal toolchain" >&2
    exit 1
fi

echo "== seed hashes =="
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    sha256sum "$seed/$tool"
done | tee "$out/seed.sha256"

# 1. Bootstrap: iterate generations from the seed to a byte-
#    identical fixed point (gen1 = gen2 normally; gen3 = gen4
#    after a backend codegen change, no seed republish needed),
#    no PT_INTERP, hello exits 42. verify-pure-rebuild.sh is itself
#    fail-closed and poisons clang/cc/gcc/cargo/rustc/ld internally.
#    The output directory keeps the historical name gen2; it holds
#    the fixed-point kit every later step runs.
echo "== bootstrap fixed point byte-identical =="
env -i PATH="$clean_path" /bin/sh \
    compiler/selfhost/verify-pure-rebuild.sh "$seed" "$out/gen2" \
    2>&1 | tee "$out/bootstrap.log"
grep -q '^PASS pure rebuild' "$out/bootstrap.log" || {
    echo "FAIL: bootstrap PASS line missing" >&2; exit 1; }
gen2="$out/gen2"
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    sha256sum "$gen2/$tool"
done | tee "$out/gen2.sha256"

# Module map for library-test dependency closure (shell only).
# Module declaration:  ਮੋਡੀਊਲ <name>;   Import:  ਵਰਤ <name>;
: > "$work/modules.tsv"
find lib samples mobile kernel -name '*.nirmal' | sort > "$work/sources.txt"
while IFS= read -r src; do
    case "$src" in *_test.nirmal|*_bench.nirmal) continue ;; esac
    mod=$(sed -n 's/^[[:space:]]*ਮੋਡੀਊਲ[[:space:]][[:space:]]*\([^[:space:];]*\);.*/\1/p' "$src" | head -n 1)
    if test -n "$mod"; then
        printf '%s\t%s\n' "$mod" "$src" >> "$work/modules.tsv"
    fi
done < "$work/sources.txt"

# Transitive dependency closure of $1, one path per line, sorted.
deps_of() {
    : > "$work/seen.txt"; : > "$work/queue.txt"
    printf '%s\n' "$1" > "$work/queue.txt"
    while test -s "$work/queue.txt"; do
        cur=$(head -n 1 "$work/queue.txt")
        tail -n +2 "$work/queue.txt" > "$work/queue.tmp"
        mv "$work/queue.tmp" "$work/queue.txt"
        if grep -qxF "$cur" "$work/seen.txt"; then continue; fi
        printf '%s\n' "$cur" >> "$work/seen.txt"
        sed -n 's/^[[:space:]]*ਵਰਤ[[:space:]][[:space:]]*\([^[:space:];]*\);.*/\1/p' "$cur" \
            > "$work/imports.txt" || true
        while IFS= read -r mod; do
            test -n "$mod" || continue
            awk -F '\t' -v m="$mod" '$1 == m { print $2 }' \
                "$work/modules.tsv" >> "$work/queue.txt"
        done < "$work/imports.txt"
    done
    grep -vxF "$1" "$work/seen.txt" | sort -u || true
}

# 2. Library acceptance: exactly 63 lib tests, every one exit 42.
echo "== library tests (require 63/63) =="
find lib -name '*_test.nirmal' | sort > "$work/lib-tests.txt"
total=$(wc -l < "$work/lib-tests.txt" | tr -d ' ')
if test "$total" != 63; then
    echo "FAIL: expected exactly 63 lib tests, found $total" >&2
    echo "Update the gate deliberately in review; never silently." >&2
    exit 1
fi
printf 'hello\n' > "$work/stdfile.txt"
pass=0; fail=0
while IFS= read -r test_src; do
    deps_of "$test_src" > "$work/deps.txt"
    # Paths in this repository contain no spaces; refuse if one does.
    if grep -q ' ' "$work/deps.txt"; then
        echo "FAIL: dependency path contains a space" >&2; exit 1
    fi
    bin="$work/bin-$(printf '%s' "$test_src" | tr '/' '_')"
    # shellcheck disable=SC2046
    if env -i PATH="$clean_path" timeout 180 "$gen2/nirmal-self" build \
            "$test_src" $(cat "$work/deps.txt") --single-core -o "$bin" \
            > "$work/build.log" 2>&1; then
        set +e
        env -i PATH="$clean_path" NIRMAL_STD_TEST='ਨਿਰਮਲ' \
            timeout 30 "$bin" "$work/stdfile.txt" > "$work/run.log" 2>&1
        rc=$?
        set -e
        if test "$rc" = 42; then
            pass=$((pass + 1)); echo "PASS42 $test_src"
        else
            fail=$((fail + 1)); echo "FAIL run=$rc $test_src"; echo "::error::FAIL run=$rc $test_src"
        fi
    else
        fail=$((fail + 1)); echo "BUILDFAIL $test_src"
        head -n 5 "$work/build.log" || true; echo "::error::BUILDFAIL $test_src $(head -n 3 "$work/build.log" | tr "\n" " ")"
    fi
done < "$work/lib-tests.txt"
echo "library: $pass/$total pass, $fail fail" | tee "$out/library.log"
test "$pass" = 63 && test "$fail" = 0 || {
    echo "FAIL: library gate is 63/63, got $pass/$total" >&2; exit 1; }

# 3. Differential: seed kit vs rebuilt kit over the fixture corpus.
#    Both-reject is a match; one-sided build, or differing run exit
#    code / stdout, is a mismatch. Rebuilt-kit output must also be
#    deterministic: building twice with gen2 gives identical bytes.
echo "== differential seed vs gen2 =="
find compiler/tests/fixtures -name '*.nirmal' | sort > "$work/corpus.txt"
printf '%s\n' compiler/tests/pure_kit_test.nirmal >> "$work/corpus.txt"
corpus_total=$(wc -l < "$work/corpus.txt" | tr -d ' ')
test "$corpus_total" -gt 0 || { echo "FAIL: empty corpus" >&2; exit 1; }
both_reject=0; both_run=0; mismatch=0
while IFS= read -r src; do
    stem=$(printf '%s' "$src" | tr '/' '_')
    seed_ok=0; gen_ok=0
    if env -i PATH="$clean_path" timeout 120 "$seed/nirmal-self" build \
            "$src" --single-core -o "$work/seed-$stem" \
            > "$work/seed-build.log" 2>&1; then seed_ok=1; fi
    if env -i PATH="$clean_path" timeout 120 "$gen2/nirmal-self" build \
            "$src" --single-core -o "$work/gen-$stem" \
            > "$work/gen-build.log" 2>&1; then gen_ok=1; fi
    if test "$seed_ok" != "$gen_ok"; then
        # New-capability fixtures: the pinned seed backend has
        # no atomicrmw/variable-CAS or volatile/fence lowering,
        # the rebuilt kit does. Seed-reject +
        # rebuilt-run-exit-42 is the exact expected transition
        # for these seven files only; any other one-sided
        # build is still a mismatch.
        case "$src" in
        compiler/tests/fixtures/atomic-cas.nirmal|\
        compiler/tests/fixtures/atomic-minmax.nirmal|\
        compiler/tests/fixtures/atomic-nand.nirmal|\
        compiler/tests/fixtures/atomic-rmw.nirmal|\
        compiler/tests/fixtures/atomic-weak-cas.nirmal|\
        compiler/tests/fixtures/hardware.nirmal|\
        compiler/tests/fixtures/mmio-mock.nirmal)
            if test "$seed_ok" = 0 && test "$gen_ok" = 1; then
                set +e
                env -i PATH="$clean_path" timeout 10 "$work/gen-$stem" \
                    < /dev/null > "$work/gen.out" 2>&1; gen_rc=$?
                set -e
                if test "$gen_rc" = 42; then
                    both_run=$((both_run + 1))
                    echo "NEW-CAPABILITY seed-reject gen2-exit42 $src"
                    continue
                fi
            fi
            ;;
        esac
        mismatch=$((mismatch + 1))
        echo "MISMATCH build seed=$seed_ok gen2=$gen_ok $src"
        continue
    fi
    if test "$seed_ok" = 0; then
        both_reject=$((both_reject + 1)); continue
    fi
    # Determinism of the rebuilt kit itself.
    env -i PATH="$clean_path" timeout 120 "$gen2/nirmal-self" build \
        "$src" --single-core -o "$work/gen2-$stem" > /dev/null 2>&1
    if ! cmp -s "$work/gen-$stem" "$work/gen2-$stem"; then
        mismatch=$((mismatch + 1))
        echo "MISMATCH nondeterministic gen2 output $src"
        continue
    fi
    set +e
    env -i PATH="$clean_path" timeout 10 "$work/seed-$stem" \
        < /dev/null > "$work/seed.out" 2>&1; seed_rc=$?
    env -i PATH="$clean_path" timeout 10 "$work/gen-$stem" \
        < /dev/null > "$work/gen.out" 2>&1; gen_rc=$?
    set -e
    if test "$seed_rc" != "$gen_rc" || ! cmp -s "$work/seed.out" "$work/gen.out"; then
        mismatch=$((mismatch + 1))
        echo "MISMATCH run seed=$seed_rc gen2=$gen_rc $src"
        continue
    fi
    both_run=$((both_run + 1))
done < "$work/corpus.txt"
echo "differential: corpus=$corpus_total both-run=$both_run both-reject=$both_reject mismatch=$mismatch" \
    | tee "$out/differential.log"
test "$mismatch" = 0 || { echo "FAIL: differential mismatch" >&2; exit 1; }
test "$both_run" -gt 0 || { echo "FAIL: no fixture ran on both kits" >&2; exit 1; }

# Verify the installed driver can bootstrap the same kit without shell staging.
driver() {
    env -i PATH="$clean_path" timeout 180 "$gen2/nirmal-self" "$@"
}
driver bootstrap "$gen2" "$PWD/compiler" "$work/native"
for tool in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    cmp "$gen2/$tool" "$work/native/$tool"
done
echo "PASS native bootstrap matches staged kit"

# A formatting change must not mutate the input or change program output.
printf 'ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\r\nਵਾਪਸ 42;\r\n}\r\n' > "$work/input.nirmal"
printf 'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ 42;\n}\n' > "$work/expected"
cp "$work/input.nirmal" "$work/original"
expect_status() {
    want=$1
    shift
    got=0
    driver "$@" > "$work/status-output" || got=$?
    test "$got" = "$want" || { echo "FAIL $* expected $want got $got"; exit 1; }
}
expect_status 1 fmt --check "$work/input.nirmal"
test ! -s "$work/status-output"
driver fmt "$work/input.nirmal" > "$work/formatted.nirmal"
cmp "$work/original" "$work/input.nirmal"
cmp "$work/formatted.nirmal" "$work/expected"
expect_status 0 fmt --check "$work/formatted.nirmal"
test ! -s "$work/status-output"
driver fmt "$work/formatted.nirmal" > "$work/again"
cmp "$work/again" "$work/expected"
for src in input formatted; do
    driver build "$work/$src.nirmal" -o "$work/$src.bin"
    rc=0
    timeout 10 "$work/$src.bin" || rc=$?
    test "$rc" = 42
done
: > "$work/empty"
printf '\377' > "$work/bad"
for f in empty bad missing; do
    expect_status 3 fmt --check "$work/$f"
    expect_status 3 fmt "$work/$f"
done
expect_status 0 fmt --check "$work/formatted.nirmal" "$work/again"
test ! -s "$work/status-output"
expect_status 1 fmt --check "$work/formatted.nirmal" "$work/input.nirmal" "$work/again"
printf '%s\n' "$work/input.nirmal" > "$work/changed-files"
cmp "$work/changed-files" "$work/status-output"
expect_status 3 fmt --check "$work/input.nirmal" "$work/missing"
expect_status 2 fmt --check
expect_status 2 fmt --check --check
expect_status 2 fmt --unknown
expect_status 2 fmt "$work/input.nirmal" "$work/formatted.nirmal"
echo "PASS native formatter preview, check, idempotence, exits and invalid inputs"

if test -e "$work/invoked"; then
    echo "FAIL: poisoned tool invoked: $(cat "$work/invoked")" >&2
    exit 1
fi
echo "PASS pure-kit CI: bootstrap byte-identical, library 63/63, differential mismatch=0, no Rust/C/Python/Clang invoked"
