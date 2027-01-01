# NIR-CODE-04 — 100% slice C4 cont. 3: golden-fixture conversion, dictionary 16 + Android 5 deleted

Base PR #574 head `6c4a115` (foreign 21, CI green:
dictionary/pure-kit/pilot/catalog/dump success, emulator
success on `1129251`, full pinned dump proven). Draft
only, no merge/publish/spend. Owner boli verification
untouched; dictionary editorial executable 0, production
not approved.

| Item | Evidence | Result |
|---|---|---|
| Golden fixtures | Python oracle outputs at `6c4a115` frozen into `dictionary/golden/` (69 data files + README): summaries/lookups/import/metrics/entity whole; exports (169639/227555/276107 B), audits (125251/235186/72025 B) and complete SQLite dump (682005 B, metadata 6/senses 341/forms 1267/form_review 96/schema 11) as bytes+SHA-256 pins; import fixture packages as data files | PASS local second-check: every golden/pin reproduced by Nirmal binaries built from this tree |
| Dictionary CI conversion | `dictionary.yml` calls no Python dictionary tool/test; seed/expansion/complete/SQLite lookups diff goldens, exports/audits pin-check, import summary/lookup/dump golden, 9 rights/duplicate/malformed + duplicate-source + missing-revision atomic rejections, query limit/injection golden, batch/catalog 10001/dump/chunked >16 MiB/3000-entity/metrics golden (metrics staging DB built by Nirmal importer) | PASS local step simulation (seed download stubbed, kit rebuilt from tree); CI on this head is the gate |
| Dictionary delete | 8 tools + 8 tests deleted after golden conversion; Python-only internal bookkeeping tests retire with their tools, Nirmal routes gated above + live pilot/catalog/dump workflows | Deleted 16; dictionary foreign 0 |
| Android delete gates | hello twin `hello_core_test` exit 42 (pure-kit extra_test), `arm64_activity` shell .so DT_NEEDED/40 PLT exact + emulator `1129251`, new pure-kit `build_driver` plan/check-env rc3/run-tool gate, signed route `android-emulator.yml`, no tracked executable caller (grep audit) | Deleted 5: `build_payload_apk.sh`, `build_signed_test.sh`, `hello_core.h`, `hello_core_test.c`, `hello_native.c`; Android foreign 0 |

Foreign remaining in mobile+dictionary: 0 of 27.
Remaining, exact: real-phone proof (owner gate);
editorial production approval (owner); other 100%
slices outside mobile+dictionary. Overall 100%
INCOMPLETE.
