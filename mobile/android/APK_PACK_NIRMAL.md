# apk_pack.py -> Nirmal conversion ledger

Slice converted in this change (NIR-CODE-04): the stateless
validation/alignment core of `apk_pack.py`, as
`mobile/android/apk_pack.nirmal` (module ਏਪੀਕੇਪੈਕ), with
differential acceptance in `mobile/android_pack_test.nirmal`
(exit 42; expected values produced by running the Python
functions on main `9a44763`). `apk_pack.py` is NOT deleted:
equivalence is not full, so it stays as the fallback per the
master rule.

## Converted (Python -> Nirmal)

| Python | Nirmal |
| --- | --- |
| `_PACKAGE_RE` / `_LIB_RE` checks | `package_valid` / `lib_valid` |
| `_validate_manifest_inputs` | `manifest_inputs_valid` (+ `text_len_valid`) |
| `_aligned_extra` length | `aligned_extra_len` |
| `validate_so` header checks | `so_ident_errors` + `so_machine_errors` + `so_ph_errors` (split: native backend max 8 params) |
| `validate_so` PT_LOAD checks | `load_errors` / `is_load` / `so_finish_errors` |

Error strings become a documented bitmask (1/2/4/8/16/32/
64/128/256), one bit per Python error. Known divergence:
`text_len_valid` counts bytes (ਲੰਬਾਈ), Python counts
characters, so a non-ASCII label/version_name is rejected
sooner in Nirmal; ASCII is identical. Callers must apply
Python's early return themselves: ident bit 1 means stop.

## Still Python/C/shell in mobile/android (exact, main 9a44763)

- `apk_pack.py` (18,850 B): parametric binary AXML encoder
  (`StringPool`, `build_manifest`), ZIP writer with DEFLATE
  manifest + extra libs (`build_apk`), `verify_apk`
  reporting (sha256, zip reading, alignment/ELF/manifest
  checks), CLI. Blockers: no Nirmal file/zip/deflate/sha256
  hosted IO path wired for this tool yet; the fixed-sample
  Nirmal packer in `native/` covers one hardcoded app only.
- `test_apk_pack.py` (6,505 B): stays until the above moves.
- `native_activity.c` (7,921 B) + `native_activity_test.c`
  (3,504 B), `payload/payload_shell.c` (11,379 B),
  `sample/hello_native.c` (6,629 B), `sample/hello_core.h`
  (3,205 B) + `sample/hello_core_test.c` (2,491 B): C
  NativeActivity/sample/payload paths; `native/*.nirmal`
  is the fixed tap sample, not a replacement for these.
- `build_sample.sh` (1,678 B), `payload/build_payload_apk.sh`
  (5,608 B), `sample/build_signed_test.sh` (4,224 B): shell
  build/signing glue (SDK zipalign/apksigner + owner
  keystore remain external by design).

Next slice candidates, in order: (1) parametric AXML string
pool + manifest encoder in Nirmal with byte-identical
differential vs `build_manifest`; (2) stored-ZIP writer for
arbitrary `.so` + extra libs reusing `aligned_extra_len`;
(3) verify path once zip reading exists in Nirmal.

## Update (main 4f477f34): parametric AXML + stored-ZIP APK

Slices (1) and (2) above are now done as
`mobile/android/apk_build.nirmal` (module ਏਪੀਕੇਬਿਲਡ), with
differential acceptance in `mobile/android_build_test.nirmal`
(exit 42; expected lengths/FNV-1a-64 hashes, layout offsets
and CRCs produced by running `build_manifest`/`build_apk`
on main `4f477f34`):

- `build_manifest(package, label, lib, version_code,
  version_name, min_sdk, target_sdk)` is **byte-identical**
  to Python `build_manifest`, including string-pool order
  and deduplication, resource map, UTF-8 pool with
  character-count length prefixes (Punjabi label case), and
  validation order (error codes -1..-8 mirror the Python
  checks; a pool string >=128 chars/bytes is -8).
- `build_apk(..., extra_lib)` assembles a general unsigned
  APK from caller-supplied library bytes (`lib_put` slots):
  same entry order, stored 16384-aligned libs, deterministic
  1980 timestamps, central directory copying the local extra
  field, ELF validation via `apk_pack.nirmal`. One stated
  divergence: `AndroidManifest.xml` is **stored**, not
  DEFLATEd (no Nirmal DEFLATE yet), so the APK bytes differ
  from Python's while `verify_apk` accepts them and the
  manifest entry bytes are identical. Capacities fail
  closed: manifest 8192 B, each lib 65536 B, APK 262144 B.
- Mutation evidence: one label character, one `.so` byte,
  an attribute resource ID, a pool string and the ZIP date
  each change/fail the acceptance test as documented there.

`apk_pack.py` is still NOT deleted: DEFLATE packaging,
`verify_apk` reporting and the CLI remain Python, the C
NativeActivity shell (`payload/payload_shell.c`) and the
Python AArch64 frontend (`compiler/cross/`) remain the
source-to-`.so` path, and signing remains SDK apksigner +
owner keystore. Next slices: (1) Nirmal DEFLATE for
byte-identical APKs, (2) verify path in Nirmal, (3) hosted
file-IO driver so a general app source builds end to end
without Python/C/shell, (4) emulator/device run (BLOCKED
on hosts without /dev/kvm, adb or qemu-aarch64).

## Update (stacked on PR #547): Nirmal verify + host lifecycle

Slice (2) above is now done as
`mobile/android/apk_verify.nirmal` (module ਏਪੀਕੇਜਾਂਚ),
acceptance `mobile/android_verify_test.nirmal` (exit 42).
Python `verify_apk` was strengthened first, tests-first
(`test_apk_pack.py` mutation tests failed pre-fix):
local/central header agreement (mutated local CRC or ZIP
date fails), AXML string-pool structure (mutated pool
length/offset fails) and attribute resource IDs (mutated
attr ID fails); data-byte CRC mutation already failed via
zipfile. The Nirmal verifier mirrors those checks plus
recomputed entry CRCs, stored 16384-aligned libs, ELF
validation, `ANativeActivity_onCreate`, required pool
strings and packaged lib_name, returning a documented
error bitmask (0 = ok; unsigned reported via
`verify_signed()`, never a failure). Stated divergences:
DEFLATEd entries (Python/aapt2 manifests) return
unsupported bit 1024 -- no Nirmal INFLATE yet -- and there
is no sha256 report line; capacities fail closed (APK
262144 B, 16 entries, 128-byte names, 256 pool strings).
`apk_pack.py` therefore stays as the DEFLATE/CLI fallback;
nothing is deleted.

Host lifecycle acceptance
`mobile/android_lifecycle_test.nirmal` (exit 42, prints
`HOST_LIFECYCLE_NOT_EMULATOR`): launch, exactly 64 taps,
Home (pause/stop, background tap rejected, return
start/resume + redraw), Back finish, destroy, restart
with persisted tap count/checksum surviving two restarts,
over the shipped shell/mobile/hello/storage modules.
This is host logic proof only: emulator/device install,
launch and tap remain BLOCKED (no /dev/kvm, adb or
qemu-aarch64) and are not claimed. Next slices: Nirmal
INFLATE/DEFLATE, hosted file-IO driver, emulator/device
proof on a capable host.

## Update (stacked on PR #554): DEFLATE + driver + emulator CI

DEFLATE is now in Nirmal as `mobile/android/deflate.nirmal`
(module ਡੀਫਲੇਟ): a fixed-Huffman LZ77 compressor and a
stored/fixed/dynamic-block inflater, capacities input and
inflated output 16384 bytes, compressed output 24576,
fail-closed on reserved BTYPE, bad stored LEN/NLEN,
distance before output start, over-subscribed/incomplete
Huffman codes (single/empty distance code accepted, as
zlib emits), truncation and trailing bytes. Acceptance
`mobile/android_deflate_test.nirmal` (exit 42, gate extra
13 -> 14, aggregate 58 + 14 = 72) inflates Python zlib
raw vectors (levels 0/6/9, stored + dynamic) byte-exactly
by FNV over text, all-bytes, zeros, Punjabi and pattern
inputs; empty/one-byte compressor output is byte-identical
to zlib, larger inputs round-trip under stated bounds,
and CI inflates the emitted compressor hex with zlib
(1800 -> 61 bytes). The compressor is not zlib's dynamic
output, so Nirmal and Python APKs differ in compressed
bytes while inflating to the identical manifest.

`apk_build.nirmal` now DEFLATEs the manifest by default
(method 8; sample APK 66389 bytes, manifest 1524 -> 685,
sha256 1722c290...), with `set_deflate_manifest(false)`
keeping the stored layout (67228) as regression coverage.
`apk_verify.nirmal` inflates DEFLATEd entries, recomputes
CRC over inflated bytes, walks the inflated AXML, and
reports APK Signature Scheme v2 block presence as signed
(cryptographic verification remains apksigner's job);
unsupported methods still return bit 1024 and a DEFLATEd
library bit 16. General source mutations (label,
version_code/name, package, extra-lib stem, Punjabi
label, lib byte) each build a different APK that verifies
clean in `android_verify_test.nirmal`.

`mobile/android/apk_driver.nirmal` is the hosted
source-to-APK command: package/label/lib/version/SDK
arguments plus library hex files (hosted whole-file IO is
UTF-8 text, not binary) in, unsigned APK hex out. CI
builds the real payload APK through it and mutation-checks
the label. Compiling the `.so` (Python AArch64 frontend +
NDK C shell) and signing (SDK apksigner + owner keystore)
remain separate; `apk_pack.py` therefore stays as the
CLI/fallback and nothing is deleted.

Emulator evidence is a manual-only workflow,
`.github/workflows/android-emulator.yml`
(workflow_dispatch, never on PR/push): KVM, pinned seed,
driver-built APK, throwaway debug signing, x86_64
google_apis API 34 emulator install/launch/taps/Home/
relaunch/Back with screenshot/logcat artifacts. It has
not been run from this host (no /dev/kvm, no emulator
image; adb alone proves nothing) and the arm64-v8a
library depends on the image's ARM translation, reported
as-is if absent. Real-phone install/launch/tap remains
the owner gate; host lifecycle and CI emulator evidence
are not phone evidence.

## Update (100% slice C, base 6e4d6da): verify driver + sha256

`mobile/android/apk_verify_driver.nirmal` is the hosted
verify command over `apk_verify.nirmal`, now including the
sha256 report line (own streaming SHA-256 in
`dictionary/sha256_stream.nirmal`, FIPS vectors + 1M-byte
stream acceptance exit 42). Its report is byte-identical to
`apk_pack.py verify` on the Nirmal-built sample APK;
mutated lib byte and truncation fail in both verifiers
(exit 1). `apk_verify.nirmal` distinguishes v1 (META-INF)
from v2 signing-block presence. Full remaining-impurity
ledger: `dictionary/NIRMAL_CONVERSION.md`. `apk_pack.py`
still stays: binary-file CLI awaits hosted binary IO;
signing remains SDK apksigner + owner keystore, exact
boundary, never done or hidden here.

## Update (PR #574 cont.): Nirmal payload shell, C shell deleted

`arm64_activity.nirmal` emits `libnirmal_shell.so` with
payload parity (11 callbacks, lifecycle/window/input/frame/
motion/key forwarding to `libnirmal_mobile.so`, Back finish,
tap colour/bars, `NirmalPayload` logcat; 40 PLT imports,
DT_NEEDED libandroid.so + liblog.so + libnirmal_mobile.so,
SONAME `libnirmal_shell.so`). `android-emulator.yml`,
`pure-kit.yml` and `payload/build_payload_apk.sh` build the
shell from Nirmal; `payload/payload_shell.c` is deleted.
`apk_pack.py` + test stay as verify oracle/CLI. Emulator
evidence is the manual workflow run on this head; real-phone
proof remains the owner gate, not claimed.

## Update (PR #574 cont. 2): apk_pack.py deleted

All tracked callers retired: pure-kit/emulator verify and
build through `apk_pack_cli.nirmal` (binary-file CLI),
manifest bytes pinned by golden sha256, compiler/cross
tests use structural zip checks. `apk_pack.py`,
`test_apk_pack.py`, `native_activity.c`,
`native_activity_test.c` and `build_sample.sh` deleted.
Remaining Android foreign 5: `payload/build_payload_apk.sh`,
`sample/build_signed_test.sh`, `sample/hello_core.h`,
`sample/hello_core_test.c`, `sample/hello_native.c`
(NDK-header layout proof + SDK signing glue; real-phone
proof still the owner gate).

## Update (PR #574 cont. 3): Android foreign 5 deleted

`payload/build_payload_apk.sh`, `sample/build_signed_test.sh`,
`sample/hello_core.h`, `sample/hello_core_test.c` and
`sample/hello_native.c` deleted. Delete gates: hello logic
twin `mobile/hello_core.nirmal` + test exit 42 (pure-kit
extra_test manifest), Nirmal shell .so from
`arm64_activity.nirmal` (DT_NEEDED/PLT exact in pure-kit,
emulator success on `1129251`), `build_driver.nirmal`
plan/check-env/run-tool gated in pure-kit (check-env
fail-closed rc 3 without SDK/NDK env), signed debug APK
route in `android-emulator.yml`. No tracked executable
caller remained. Android foreign in `mobile/`: 0.
Real-phone proof remains the owner gate, not claimed;
release signing remains SDK apksigner + owner keystore.
