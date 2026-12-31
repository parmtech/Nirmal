# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-03
- Event: TESTED
- UTC date/time: 20261231T062921Z
- Worker and role: Donna (Task B platform/compiler targets)
- Unique attempt/event ID: taskb-target-platform-20261231T062921Z
- Prior/superseded/reopened event paths: NIR-CODE-03/20261230T144144Z-donna-xplat-664ff112.md (feasibility; not superseded, this is the next slice)
- Scope / acceptance slice: shared target descriptor + explicit selection/rejection; Linux platform backend (console/file) with explicit unsupported results. Not driver --target wiring, not codegen retargeting.
- Dependencies and evidence paths: compiler/native/target.nirmal, compiler/native/target_test.nirmal, lib/platform/platform_linux.nirmal, lib/platform/platform_linux_test.nirmal
- Base SHA: 40c0adcd44360455f6c453a722b7f4b775ae3fa7
- Tested exact SHA: base above plus this branch's files (head SHA in PR)
- Branch / PR: muse/nir-code-03-target-platform (draft PR, owner review)
- Integrated main SHA (required for COMPLETE): n/a (TESTED, not COMPLETE)
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux x86-64 host, pure-kit seed binaries from seed release 48bd34b (nirmal-self), native run only for Linux baseline
- Approval references (only when required): owner Task B assignment 2026-12-31

## Changes and evidence

Descriptor covers 10 targets: x86_64/aarch64/riscv64 Linux
(gnu+musl/Armbian), Windows x64 PE, macOS ARM64/x86-64 Mach-O,
iOS device + simulator ARM64/x86-64. Evidence levels are
encoded in target_support(): 0 native (Linux x86-64 only),
1 cross-built, 2 descriptor-only, 3 signing/device-gated
(iOS device). Unknown names, arch/container mismatches,
unimplemented codegen and device-gated selections reject with
stable reason codes; no host fallback.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Target abstraction + unsupported rejection | build target_test+target --single-core, run, exit 42 | exit 42 | local seed-kit run 20261231T062921Z |
| Linux console/file platform layer | build platform_linux_test+platform_linux, run (writes /tmp temp file), exit 42, prints platform-ok | exit 42 | native Linux run |
| Explicit unsupported, never faked | stderr/is-terminal/remove/window return -2, invalid -3, asserted in test | pass (in exit-42 test) | platform_linux_test.nirmal |
| Regression: existing AArch64 core | build aarch64_test+aarch64 from base, run exit 42 | exit 42 | base files unchanged |

## Gate results

Gates: no merge, no release, no spending. BLOCKED/open:
driver --target wiring, stderr/is-terminal/remove runtime
hooks, window backend on every OS, any non-Linux native run.
STATUS/CONFORMANCE unchanged: no conformance case changes.

## Review and next action

Owner review of draft PR. Next slices (stacked): PE/Mach-O
writers (NIR-CODE-06/07), then RISC-V + ARM64 console
(NIR-CODE-05/04). Native Windows/Mac/device runs remain
owner-machine gates.
