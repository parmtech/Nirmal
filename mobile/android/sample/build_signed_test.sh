#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Nirmal Android sample: signed TEST build (debug key only).
#
# Pipeline, all with the real Android SDK/NDK tools:
#   1. host logic test (hello_core_test.c, exit 42 required)
#   2. NDK clang aarch64-linux-android26 -> libnirmal_hello.so
#      (real NDK headers, links libandroid + liblog)
#   3. aapt2 link text AndroidManifest.xml -> unsigned APK
#   4. add lib/arm64-v8a/libnirmal_hello.so stored (uncompressed)
#   5. zipalign -p 4 (page-align the .so for direct mmap)
#   6. apksigner sign with a DEBUG keystore generated in $OUT
#      (throwaway test key, never committed, never a release key)
#   7. apksigner verify + aapt2 dump badging (proof output)
#
# Release signing is a separate owner step: owner-held keystore,
# keys never in this repo, no store publish from this script.
# See README.md in this directory for the full plan and the
# device-run commands (adb install / launch / logcat).
#
# Required env:
#   ANDROID_SDK_ROOT  SDK with build-tools/34.0.0 + platforms/android-34
#   ANDROID_NDK_ROOT  NDK (r26d used for the recorded proof)
# Optional: OUT (default /tmp/nirmal-android-sample), API (default 26)
set -eu
cd "$(dirname "$0")"
OUT=${OUT:-/tmp/nirmal-android-sample}
API=${API:-26}
: "${ANDROID_SDK_ROOT:?set ANDROID_SDK_ROOT (SDK with build-tools 34.0.0)}"
: "${ANDROID_NDK_ROOT:?set ANDROID_NDK_ROOT (NDK r26d or compatible)}"
BT="$ANDROID_SDK_ROOT/build-tools/34.0.0"
ANDROID_JAR="$ANDROID_SDK_ROOT/platforms/android-34/android.jar"
NDK_BIN="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin"
CC=${CC:-clang}
mkdir -p "$OUT/lib/arm64-v8a"

echo "== 1. host logic test (exit 42 required)"
"$CC" -std=c11 -Wall -Wextra -Werror -O2 \
    hello_core_test.c -o "$OUT/hello_core_test"
set +e
"$OUT/hello_core_test"
code=$?
set -e
[ "$code" -eq 42 ] || { echo "host test exit $code, want 42"; exit 1; }
echo "host core test: exit 42 OK"

echo "== 2. NDK cross-compile aarch64-linux-android$API"
"$NDK_BIN/clang" --target="aarch64-linux-android$API" \
    -std=c11 -Wall -Wextra -Werror -O2 -fPIC -shared \
    -Wl,-soname,libnirmal_hello.so \
    hello_native.c -o "$OUT/lib/arm64-v8a/libnirmal_hello.so" \
    -landroid -llog
if command -v readelf >/dev/null 2>&1; then
    readelf -h "$OUT/lib/arm64-v8a/libnirmal_hello.so" \
        | grep -E 'Class|Machine|Type'
    readelf -Ws --dyn-syms "$OUT/lib/arm64-v8a/libnirmal_hello.so" \
        | grep ANativeActivity_onCreate
    readelf -d "$OUT/lib/arm64-v8a/libnirmal_hello.so" | grep NEEDED
fi

echo "== 3. aapt2 link manifest"
"$BT/aapt2" link -I "$ANDROID_JAR" \
    --manifest AndroidManifest.xml \
    -o "$OUT/nirmal-hello-unsigned.apk"

echo "== 4. add native library (stored, page-aligned next)"
(cd "$OUT" && zip -q -0 nirmal-hello-unsigned.apk \
    lib/arm64-v8a/libnirmal_hello.so)

echo "== 5. zipalign"
"$BT/zipalign" -p -f 4 \
    "$OUT/nirmal-hello-unsigned.apk" "$OUT/nirmal-hello-aligned.apk"
"$BT/zipalign" -c -p 4 "$OUT/nirmal-hello-aligned.apk"
echo "zipalign check OK"

echo "== 6. debug-sign (throwaway test key in OUT, never committed)"
if [ ! -f "$OUT/debug.keystore" ]; then
    keytool -genkeypair -keystore "$OUT/debug.keystore" \
        -storepass android -keypass android \
        -alias androiddebugkey -keyalg RSA -keysize 2048 \
        -validity 10000 \
        -dname "CN=Android Debug,O=Nirmal Test,C=AU" >/dev/null 2>&1
    echo "generated debug keystore: $OUT/debug.keystore"
fi
"$BT/apksigner" sign --ks "$OUT/debug.keystore" \
    --ks-pass pass:android --key-pass pass:android \
    --out "$OUT/nirmal-hello-debug.apk" \
    "$OUT/nirmal-hello-aligned.apk"

echo "== 7. verify signed APK"
"$BT/apksigner" verify --verbose --print-certs \
    "$OUT/nirmal-hello-debug.apk"
"$BT/aapt2" dump badging "$OUT/nirmal-hello-debug.apk"
ls -l "$OUT/nirmal-hello-debug.apk"
sha256sum "$OUT/nirmal-hello-debug.apk" \
    "$OUT/lib/arm64-v8a/libnirmal_hello.so" || true
echo "signed TEST apk: $OUT/nirmal-hello-debug.apk"
echo "device run (needs a physical ARM64 device or emulator):"
echo "  adb install -r $OUT/nirmal-hello-debug.apk"
echo "  adb shell am start -n au.parmtech.nirmal.hello/android.app.NativeActivity"
echo "  adb logcat -s NirmalHello"
