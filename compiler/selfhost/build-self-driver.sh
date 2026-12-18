#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Compile the installed Nirmal driver using the stage3 fixed point.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
compiler=$(dirname "$here")
bootstrap=$1
out=$2
clang=${NIRMAL_CLANG:-clang}
mkdir -p "$out"
out=$(CDPATH= cd -- "$out" && pwd)
test ! -e "$out/nirmal-self"
test ! -e "$out/nirmal-emitter"
cp "$bootstrap/stage3" "$out/nirmal-emitter"
set +e
"$out/nirmal-emitter" "$here/compiler.nirmal" --driver-strict > "$out/driver.ll"
rc=$?
set -e
test "$rc" = 42
python3 - "$here/driver_posix.c" "$out/driver.ll" <<'PY'
import re,sys
from pathlib import Path
c=Path(sys.argv[1]).read_text()
ir=Path(sys.argv[2]).read_text()
aliases=re.findall(r"^#define nh_\w+ (pub\d+)$",c,re.M)
assert len(aliases)==10 and len(set(aliases))==10
for name in aliases:
    assert re.search(r"declare i32 @"+name+r"\(",ir),name
PY
"$clang" -O2 -c "$compiler/src/host_io.c" -I "$compiler/src" -o "$out/nirmal-host-io.o"
"$clang" -std=c11 -Wall -Wextra -Werror -O2 -c "$here/driver_posix.c" -o "$out/driver-posix.o"
"$clang" -O2 "$out/driver.ll" "$out/driver-posix.o" "$out/nirmal-host-io.o" -o "$out/nirmal-self"
echo "SELF_DRIVER_BUILD_OK"
