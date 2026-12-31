# Android NativeActivity built with Nirmal

The Linux x86-64 pure kit builds the **fixed ARM64 tap sample** with
Nirmal code only. No C compiler, shell script, JVM, NDK, Python modules,
third-party runtime or SDK is needed to generate the unsigned APK.
The installed application calls the public Android system APIs in
`libandroid.so` for the input queue, looper and native window. Android
also supplies NativeActivity, the platform loader and the OS itself.

Use a current rebuilt kit and fresh output paths from the repository root.

```
kit/nirmal-self android-tool mobile/android/native -o ./nirmal-android
./nirmal-android apk > lifecycle-unsigned.apk
```

The packer writes binary stdout. Use a new destination and discard the
output on any failure. The driver will never overwrite an existing packer
or run untrusted project code as a build step. Signing for installation
is separate. No signing material belongs in this tree.

* `activity.nirmal` emits the ELF64 shared library, exports, relocations
  and per-activity lifecycle transitions. Only the UI thread owns the
  window and tap state. This sample assumes a single live activity.
* `platform.nirmal` emits ARM64 callbacks, handles input predispatch and
  completion, validates RGBA8888 format and stride, and posts each frame.
  A colour table repeats every 192 taps. The 17-step bar is computed once
  per frame rather than dividing per pixel.
* `manifest.nirmal` builds binary XML for au.parmtech.nirmal.lifecycle.
* `archive.nirmal` writes stored ZIP members with CRC32, a 16 KiB-aligned
  shared library and four-byte-aligned manifest. The sparse staging array
  leaves the alignment gap to the zero-filled OS mapping.
* `package.nirmal` handles arguments and partial writes.

The launcher has no network permissions. This target is a small fixed
code generator, not a general Android backend or a compiler for arbitrary
mobile sources. Existing sample, payload and foundation paths remain for
their wider ABI, sensor, queue, logging and packaging regression coverage.
The original C/Python paths are not used by this command. Physical device
and 16 KiB page runtime coverage are outstanding.
