# Verified seed binary and release plan (pure kit)

Status at main `48bd34b155fcd55ecf35e5dcb024cb0195d27977`:
**no seed release exists** (`GET /repos/parmtech/Nirmal/releases` =
empty), no kit binary is in the repository, and
`compiler/selfhost/seed-manifest.txt` is `status=UNPUBLISHED`.
Pure-kit CI therefore fails closed. That is the intended state:
**the old Rust/C/Python compiler system must not be deleted
(PR #488, currently draft, dirty/conflicting against current main)
until this seed is published and pure-kit CI is green on the
rebased deletion head.** No premature deletion.

Seed ancestry is honest and documented in `docs/SEED-ANCESTRY.md`:
the first seed was produced with Rust stage0 + Clang + C shims.
Publishing a seed does not erase that ancestry; it freezes one
auditable starting point from which every later build is pure
Nirmal, and diverse double-compiling reduces trust in that point.

## What the seed asset is

Exactly four Linux x86-64 ELF executables, no `PT_INTERP`, no other
files: `nirmal-self`, `nirmal-emitter`, `nirmal-native`,
`nirmal-link`, in one deterministic tarball
`nirmal-seed-<source-short-sha>-linux-x86_64.tar.gz`, plus release
assets `SHA256SUMS` (tarball + each executable) and
`provenance.txt` (fields below).

Historical reference only — gen2 = gen3 byte-identical at base
`91d1650` (PR #488 progress entry), **not** valid for current main
and never to be pinned as the current seed:

| File | SHA-256 at 91d1650 gen2/gen3 |
|---|---|
| nirmal-emitter | `70b804fd1e849b13612d54429cb8e1bde843fd86ce0817a8993f1e9e087ec100` |
| nirmal-link | `691ec5319164d3414c899e1ec0de31c1002843af2e39492ce2dea07a51627656` |
| nirmal-native | `770be1161f2a6f41d6bb684d63dae9e4bbd278d8779239121934e1ca606426da` |
| nirmal-self | `f21d394b5f623dd0e27c14db809a943fab68c04856134373dbdd34f285f6531e` |

## Owner publish procedure (only the owner publishes)

1. On a clean Linux x86-64 host, check out the exact source SHA to
   be pinned (first: `48bd34b…` above, or a newer main the owner
   names) and record `git rev-parse HEAD`.
2. From the existing trusted kit, run the fail-closed proof:
   `sh compiler/selfhost/verify-pure-rebuild.sh <trusted-kit> <gen2>`
   — gen1 = gen2 byte-identical, poisoned
   clang/cc/gcc/cargo/rustc/ld never invoked, no `PT_INTERP`,
   hello exits 42. Keep the full log and printed SHA-256 lines.
3. Diverse double-compiling: repeat step 2 on a second host/image
   from an independently produced kit; the two gen2 kits must be
   byte-identical file for file (`diff -rq`, matching SHA-256).
   Any mismatch stops the release; investigate, do not publish.
4. Run the full gate locally against the candidate seed:
   `sh compiler/selfhost/pure-kit-ci.sh <gen2> <results>` —
   bootstrap byte-identical, library **51/51** exit 42,
   seed-vs-gen2 differential mismatch = 0, gen2 output
   deterministic, no Rust/C/Python/Clang invoked. If library is
   not 51/51, the seed may still be published for CI to report
   honestly, but deletion stays blocked until 51/51 is green.
5. Package deterministically (source commit time as mtime):
   `tar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@<commit-unix-time> -cf - nirmal-self nirmal-emitter nirmal-native nirmal-link | gzip -n > nirmal-seed-<short>-linux-x86_64.tar.gz`
6. Digest everything: `sha256sum` the tarball and each executable
   into `SHA256SUMS`. Optionally detach-sign `SHA256SUMS` with the
   owner's own key (private key never leaves the owner's machine;
   record only the public-key fingerprint in `provenance.txt`).
7. `provenance.txt` records: source SHA, release tag, builder host
   OS/arch, trusted-kit origin and its four SHA-256s, gen1/gen2
   SHA-256s, second-host gen2 SHA-256s, verify + pure-kit-ci logs'
   PASS lines, library pass count with denominator, differential
   corpus/both-run/both-reject/mismatch counts, tarball SHA-256,
   and the seed-ancestry statement. No claim beyond these numbers.
8. Owner creates the GitHub Release (tag
   `seed-<yyyymmdd>-<source-short-sha>`, not a product release) and
   uploads tarball + `SHA256SUMS` + `provenance.txt`. Agents do not
   publish releases.
9. A follow-up draft PR updates only
   `compiler/selfhost/seed-manifest.txt`: `status=PUBLISHED`,
   `source_sha`, `release_tag`, `asset_name`, `asset_url`
   (`https://github.com/parmtech/Nirmal/releases/download/<tag>/<asset>`),
   `asset_sha256`, and the four per-executable SHA-256s, copied
   from the release `SHA256SUMS`. CI then downloads over HTTPS,
   verifies the tarball digest before extracting, verifies each
   executable digest, requires exactly four files, and runs the
   full gate. Any digest mismatch fails closed.
10. Only after pure-kit CI is green on main **and** on the rebased
    PR #488 deletion head may the owner merge the deletion.
    Deleting `compiler.yml`/`dreamer.yml`/`fuzz.yml`/`host-io.yml`
    before that green run removes the only working CI and the only
    bootstrap route — prohibited by the no-premature-deletion rule.

## Rotation and rollback

Rotate the seed by repeating steps 1–9 at a newer source SHA and
updating the manifest in its own PR; keep old releases immutable
(never replace an asset in place — a changed digest under the same
URL is a stop-and-investigate event). Rollback is reverting the
manifest PR to the previous pinned digests. If a seed is ever
suspected compromised, set `status=UNPUBLISHED` in a PR first
(CI goes red, deletion blocked), then re-derive via diverse
double-compiling before publishing a replacement.

## CI gate summary (`.github/workflows/pure-kit.yml`)

Pinned checkout, `contents: read`, no persisted credentials.
Manifest gate → HTTPS download → tarball + per-file SHA-256 →
exactly-four-files check → `compiler/selfhost/pure-kit-ci.sh`:
poisoned clang/cc/gcc/cargo/rustc/python/python3/ld, static audit
of rebuild scripts, gen1 = gen2 byte-identical bootstrap, library
exactly 51 tests all exit 42, seed-vs-gen2 differential over
`compiler/tests/fixtures/*.nirmal` + `pure_kit_test.nirmal`
(both-reject = match, exit/stdout compared, gen2 determinism
byte-compared). No skip flag, no fallback toolchain, no
`continue-on-error` on any gate step.
