#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail
cd "$(dirname "$0")/../.."
root="$PWD"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cc=${CC:-cc}
python3 - "$tmp/input" <<'PY'
import sys
with open(sys.argv[1], "w", encoding="ascii") as f:
    for i in range(512):
        f.write(f"record-{i:04d}\n")
PY
for opt in O0 O2 sanitize; do
    flags=("-$opt")
    if [[ $opt == sanitize ]]; then
        flags=(-O1 -g -fsanitize=address,undefined -fno-sanitize-recover=all -no-pie)
    fi
    "$cc" -std=c11 "${flags[@]}" -Wall -Wextra -Werror -pthread \
        compiler/src/host_io.c compiler/tests/host_io_concurrency_test.c -o "$tmp/probe"
    timeout 20s "$tmp/probe" write > "$tmp/out"
    python3 - "$tmp/out" <<'PY'
import collections, sys
with open(sys.argv[1], "rb") as f:
    data=f.read()
assert len(data)==8*2048*64, len(data)
counts=collections.Counter()
for offset in range(0,len(data),64):
    record=data[offset:offset+64]
    assert record[-1:]==b"\n" and record[:63]==record[:1]*63, offset
    counts[record[:1]]+=1
assert counts=={bytes([c]):2048 for c in range(65,73)}, counts
PY
    timeout 20s "$tmp/probe" read < "$tmp/input"
    mkdir "$tmp/append-$opt"
    (cd "$tmp/append-$opt" && timeout 5s "$tmp/probe" append)
    timeout 5s "$tmp/probe" net-receive
    timeout 5s "$tmp/probe" net-accept
    echo "PASS $cc $opt: 16384 complete writes, 512 immutable input views, FIFO/regular/symlink/directory append checks, per-thread TCP receive and bounded accept checks"
done
