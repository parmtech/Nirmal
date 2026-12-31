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
