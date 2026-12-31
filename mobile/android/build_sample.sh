#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Sample mobile app proof, host side:
#   1. shim logic test on host CPU (exit 42 required)
#   2. cross-compile the shim to an AArch64 ELF shared object
#   3. pack + verify a deterministic UNSIGNED APK
# Signing/install/device run need the Android SDK + owner keystore
# and are blockers, not steps faked here. See ../README.md.
set -eu
cd "$(dirname "$0")"
CC=${CC:-clang}
OUT=${1:-/tmp/nirmal-mobile-sample}
mkdir -p "$OUT"

"$CC" -std=c11 -Wall -Wextra -Werror -O2 \
    native_activity.c native_activity_test.c -o "$OUT/host_test"
set +e
"$OUT/host_test"
code=$?
set -e
[ "$code" -eq 42 ] || { echo "host test exit $code, want 42"; exit 1; }
echo "host shim test: exit 42 OK"

"$CC" --target=aarch64-linux-gnu -fuse-ld=lld -std=c11 -Wall -Wextra -Werror -O2 \
    -fPIC -nostdlib -shared -Wl,-soname,libnirmal_mobile.so \
    -Wl,--no-undefined -Wl,-z,max-page-size=16384 \
    native_activity.c -o "$OUT/libnirmal_mobile.so"
if command -v readelf >/dev/null 2>&1; then
    readelf -h "$OUT/libnirmal_mobile.so" | grep -E 'Class|Machine|Type'
    readelf -Ws --dyn-syms "$OUT/libnirmal_mobile.so" \
        | grep -E 'ANativeActivity_onCreate|nirmal_mobile_push'
    if readelf -d "$OUT/libnirmal_mobile.so" | grep -q NEEDED; then
        echo "unexpected DT_NEEDED in freestanding shim"; exit 1
    fi
    echo "no DT_NEEDED (freestanding) OK"
fi

python3 apk_pack.py build --so "$OUT/libnirmal_mobile.so" \
    --out "$OUT/nirmal-hello-unsigned.apk"
python3 -m unittest test_apk_pack -v
echo "sample unsigned APK: $OUT/nirmal-hello-unsigned.apk"
echo "BLOCKER: sign with SDK apksigner + owner keystore, then device-test."
