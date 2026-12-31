#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Nirmal Android payload: signed TEST APK (debug key only).
#
# Pipeline:
#   1. compiler/cross/payload_driver.nirmal (built with the pure
#      kit) compiles the actual mobile/mobile.nirmal source
#      (frontend_aarch64.nirmal -> aarch64.nirmal/aarch64_so.nirmal)
#      into libnirmal_mobile.so — no C mirror of the app logic
#      anywhere in this build
#   2. NDK clang aarch64-linux-android26 builds libnirmal_shell.so
#      (NativeActivity glue/rendering only), linked against the
#      payload .so (DT_NEEDED libnirmal_mobile.so) + libandroid/liblog
#   3. aapt2 link text AndroidManifest.xml -> unsigned APK
#   4. add both lib/arm64-v8a/*.so stored (uncompressed)
#   5. zipalign 16384 (16 KiB pages; -p alone only 4 KiB-aligns
#      .so entries in build-tools 34), apksigner debug-sign (throwaway key in $OUT,
#      never committed, never a release key), verify + badging
#   6. separate gate report: qemu-aarch64 / emulator / device
#      availability is printed, never silently assumed; a missing
#      gate does not fail the build and is not claimed as passed
#
# Release signing is a separate owner step: owner-held keystore,
# keys never in this repo, no store publish from this script.
#
# Required env:
#   ANDROID_SDK_ROOT  SDK with build-tools/34.0.0 + platforms/android-34
#   ANDROID_NDK_ROOT  NDK (r26d used for the recorded proof)
#   NIRMAL_SELF       pure-kit nirmal-self driver binary
# Optional: OUT (default /tmp/nirmal-android-payload), API (default 26)
set -eu
cd "$(dirname "$0")"
REPO=$(cd ../../.. && pwd)
OUT=${OUT:-/tmp/nirmal-android-payload}
API=${API:-26}
: "${ANDROID_SDK_ROOT:?set ANDROID_SDK_ROOT (SDK with build-tools 34.0.0)}"
: "${ANDROID_NDK_ROOT:?set ANDROID_NDK_ROOT (NDK r26d or compatible)}"
BT="$ANDROID_SDK_ROOT/build-tools/34.0.0"
ANDROID_JAR="$ANDROID_SDK_ROOT/platforms/android-34/android.jar"
NDK_BIN="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin"
mkdir -p "$OUT/lib/arm64-v8a"

echo "== 1. compile real mobile sources -> libnirmal_mobile.so (AArch64)"
: "${NIRMAL_SELF:?set NIRMAL_SELF (pure-kit nirmal-self driver)}"
(cd "$REPO" && "$NIRMAL_SELF" build compiler/cross/payload_driver.nirmal \
    compiler/native/aarch64_so.nirmal \
    compiler/cross/frontend_aarch64.nirmal \
    compiler/native/aarch64.nirmal \
    --single-core -o "$OUT/payload-driver")
(cd "$REPO" && "$OUT/payload-driver" so) | xxd -r -p > "$OUT/libnirmal_mobile.so"
(cd "$REPO" && "$OUT/payload-driver" mobile_test) | xxd -r -p > "$OUT/mobile_test_aarch64"
chmod +x "$OUT/mobile_test_aarch64"
cp "$OUT/libnirmal_mobile.so" "$OUT/lib/arm64-v8a/libnirmal_mobile.so"
if command -v readelf >/dev/null 2>&1; then
    readelf -h "$OUT/lib/arm64-v8a/libnirmal_mobile.so" \
        | grep -E 'Class|Machine|Type'
    readelf -lW "$OUT/lib/arm64-v8a/libnirmal_mobile.so" | grep LOAD
    readelf -d "$OUT/lib/arm64-v8a/libnirmal_mobile.so" \
        | grep -E 'SONAME|NEEDED' || true
    readelf -Ws --dyn-syms "$OUT/lib/arm64-v8a/libnirmal_mobile.so" \
        | grep -c 'nirmal_mobile_' || true
fi

echo "== 2. NDK shell glue aarch64-linux-android$API (links payload)"
"$NDK_BIN/clang" --target="aarch64-linux-android$API" \
    -std=c11 -Wall -Wextra -Werror -O2 -fPIC -shared \
    -Wl,-soname,libnirmal_shell.so -Wl,-z,max-page-size=16384 \
    payload_shell.c -o "$OUT/lib/arm64-v8a/libnirmal_shell.so" \
    -L"$OUT/lib/arm64-v8a" -lnirmal_mobile -landroid -llog
if command -v readelf >/dev/null 2>&1; then
    readelf -Ws --dyn-syms "$OUT/lib/arm64-v8a/libnirmal_shell.so" \
        | grep ANativeActivity_onCreate
    readelf -d "$OUT/lib/arm64-v8a/libnirmal_shell.so" | grep NEEDED
fi

echo "== 3. aapt2 link manifest"
"$BT/aapt2" link -I "$ANDROID_JAR" \
    --manifest AndroidManifest.xml \
    -o "$OUT/nirmal-mobile-unsigned.apk"

echo "== 4. add native libraries (stored, page-aligned next)"
(cd "$OUT" && zip -q -0 nirmal-mobile-unsigned.apk \
    lib/arm64-v8a/libnirmal_shell.so \
    lib/arm64-v8a/libnirmal_mobile.so)
unzip -l "$OUT/nirmal-mobile-unsigned.apk"

echo "== 5. zipalign + debug-sign (throwaway test key in OUT)"
"$BT/zipalign" -f 16384 \
    "$OUT/nirmal-mobile-unsigned.apk" "$OUT/nirmal-mobile-aligned.apk"
"$BT/zipalign" -c -v 16384 "$OUT/nirmal-mobile-aligned.apk"
echo "zipalign check OK"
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
    --out "$OUT/nirmal-mobile-debug.apk" \
    "$OUT/nirmal-mobile-aligned.apk"

echo "== 6. verify signed APK"
"$BT/apksigner" verify --verbose --print-certs \
    "$OUT/nirmal-mobile-debug.apk"
"$BT/aapt2" dump badging "$OUT/nirmal-mobile-debug.apk"
ls -l "$OUT/nirmal-mobile-debug.apk"
sha256sum "$OUT/nirmal-mobile-debug.apk" \
    "$OUT/lib/arm64-v8a/libnirmal_mobile.so" \
    "$OUT/lib/arm64-v8a/libnirmal_shell.so" || true

echo "== 7. separate run gates (reported, not claimed)"
if command -v qemu-aarch64 >/dev/null 2>&1; then
    echo "qemu-aarch64: present; run: qemu-aarch64 $OUT/mobile_test_aarch64; echo exit=\$? (want 42)"
else
    echo "qemu-aarch64 gate: BLOCKED (not installed on this host)"
fi
if [ -e /dev/kvm ]; then
    echo "emulator gate: /dev/kvm present (accelerated emulator possible)"
else
    echo "emulator gate: BLOCKED (no /dev/kvm; ARM64 image on x86_64 host not viable)"
fi
ADB="$ANDROID_SDK_ROOT/platform-tools/adb"
if [ -x "$ADB" ]; then
    echo "device gate: adb devices:"
    "$ADB" devices || true
else
    echo "device gate: BLOCKED (no adb in SDK)"
fi
echo "signed TEST apk: $OUT/nirmal-mobile-debug.apk"
echo "device run (needs a physical ARM64 device or emulator):"
echo "  adb install -r $OUT/nirmal-mobile-debug.apk"
echo "  adb shell am start -n au.parmtech.nirmal.mobile/android.app.NativeActivity"
echo "  adb logcat -s NirmalPayload"
