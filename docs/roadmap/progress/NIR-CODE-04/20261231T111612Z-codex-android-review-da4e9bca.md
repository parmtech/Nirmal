# NIR-CODE-04 — Android ARM64 regression integration

- Blueprint: v1
- Event: CORRECTION
- Earlier event: `20261231T100218Z-donna-android-regression.md`
- Base: `b1e59cc558c7c01012a93a33e3084f99b39d831c`
- Tested revision: `df7f99bc12046cc158518cfe2786a2230ddd3e46`
- Integrated main: `1c3d6cb81474e5dc96b3249fbf9db564963a0edc` via [#536](https://github.com/parmtech/Nirmal/pull/536)

The final candidate restores the legacy Python builder and checks its four outputs through the Nirmal CLI and hex transport. CI checks repeated builds and rejects missing, truncated and different artifacts. Both ARM64 suites exit 42 under QEMU. The cross-compiler suite passed 36 tests and APK packaging passed 10. [Exact-head CI](https://github.com/parmtech/Nirmal/actions/runs/52953182355) · [Integrated CI](https://github.com/parmtech/Nirmal/actions/runs/52953609730)

On an isolated Android 15 API 35 ARM64 emulator, the signed debug APK's manifest and two library payloads matched the unsigned candidate. The candidate's unsigned SHA-256 was `731b3ea4b536bb4564a0a3e3b1af87a879801183cc5cbe75320f83a5f8dfe200`. All 64 touches registered with zero rejected, pending or dropped events. Home, return, Back, force-stop and cold restart passed. The crash buffer was empty. Lifecycle log SHA-256 `20a34b22f1d781cf679403b1b9c08f50c55985ba2d1cb3525a314404f5e7bb9a`.

Physical device, Armbian board and full source-to-app conversion remain open.
