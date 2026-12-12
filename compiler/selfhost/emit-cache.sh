#!/bin/sh
# Incremental IR cache (N1 compile-speed experiment).
# Usage: emit-cache.sh EMITTER SOURCE OUT.ll
# Cache key = sha256(emitter binary + source bytes). Hit par
# emitter chalda hi nahi; sirf changed module dobara emit hunda
# hai. Cache dir: $NIRMAL_CACHE jaan ${TMPDIR:-/tmp}/nirmal-ir-cache.
set -eu
emitter=$1; source=$2; out=$3
cache=${NIRMAL_CACHE:-${TMPDIR:-/tmp}/nirmal-ir-cache}
mkdir -p "$cache"
key=$(cat "$emitter" "$source" | sha256sum | cut -d' ' -f1)
hit="$cache/$key.ll"
if [ -f "$hit" ]; then
    cp "$hit" "$out"
    echo "cache-hit $key" >&2
else
    tmp="$cache/.$key.tmp.$$"
    # Emitter exit 42 = success (IR stdout te); hor code = error.
    set +e
    "$emitter" "$source" > "$tmp"
    rc=$?
    set -e
    if [ "$rc" -ne 42 ]; then
        rm -f "$tmp"
        echo "emit failed rc=$rc" >&2
        exit "$rc"
    fi
    mv "$tmp" "$hit"
    cp "$hit" "$out"
    echo "cache-miss $key" >&2
fi
