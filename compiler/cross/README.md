# compiler/cross — AArch64 reference harness

The PE/Mach-O Python reference prototype that used to live here
was deleted in the 100%-Nirmal purge. Its replacements are pure
Nirmal: `compiler/native/target.nirmal` (shared descriptor),
`compiler/native/pe.nirmal` (Windows x64 PE32+ console writer)
and `compiler/native/macho.nirmal` (macOS/iOS Mach-O writer).
See [docs/CROSS-PLATFORM-TARGETS.md](../../docs/CROSS-PLATFORM-TARGETS.md)
for the claim boundary: cross-built/structural evidence only,
no Windows/Mac/simulator/device run claimed.

What remains in this directory is the AArch64 reference/test
harness (`aarch64_codegen.py`, `nirmal_frontend.py`,
`build_mobile_payload.py` and their tests) described in
[AARCH64.md](AARCH64.md). The backend core is
`compiler/native/aarch64.nirmal`; the mobile payload build still requires the Python frontend and code
generator. The separate fixed sample in mobile/android/native uses the pure kit.

Run the container acceptance (pure kit):

```sh
nirmal build compiler/native/containers_test.nirmal \
    compiler/native/pe.nirmal compiler/native/macho.nirmal \
    compiler/native/target.nirmal --single-core -o /tmp/cont
/tmp/cont   # exit 42
```
