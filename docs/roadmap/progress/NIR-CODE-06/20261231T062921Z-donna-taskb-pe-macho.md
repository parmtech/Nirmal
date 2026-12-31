# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-06 (also NIR-CODE-07 slice)
- Event: TESTED
- UTC date/time: 20261231T062921Z
- Worker and role: Donna (Task B platform/compiler targets)
- Unique attempt/event ID: taskb-pe-macho-20261231T062921Z
- Prior/superseded/reopened event paths: stacked on NIR-CODE-03 target descriptor slice (muse/nir-code-03-target-platform); feasibility entry NIR-CODE-03/20261230T144144Z-donna-xplat-664ff112.md
- Scope / acceptance slice: pure-Nirmal PE32+ (Windows x64) and Mach-O 64 (macOS ARM64/x86-64, iOS device/simulator ids) console writers: object/link/startup/ABI for the common write-message+exit program, varied inputs, explicit rejects. Not full backend codegen, not a native run.
- Dependencies and evidence paths: compiler/native/pe.nirmal, compiler/native/macho.nirmal, compiler/native/containers_test.nirmal, target descriptor update, docs/CROSS-PLATFORM-TARGETS.md, compiler/cross/README.md (stale deleted-prototype reference fixed)
- Base SHA: 40c0adcd44360455f6c453a722b7f4b775ae3fa7 plus stacked NIR-CODE-03 branch
- Tested exact SHA: stacked branch head (SHA in PR)
- Branch / PR: muse/nir-code-06-07-pe-macho (draft PR stacked on muse/nir-code-03-target-platform, merge that first)
- Integrated main SHA (required for COMPLETE): n/a
- Test environment: Linux x86-64 host, seed pure kit 48bd34b, file + llvm-objdump-23 structural checks; NO Windows/Mac/simulator/device run
- Approval references: owner Task B assignment 2026-12-31

## Changes and evidence

Common program (message <=512B, exit 0..255, else -1) built
for Windows x64 and Darwin ids 5-9. PE: KERNEL32 imports,
Win64 shadow space, console subsystem, NX only (no .reloc,
no ASLR claim). Mach-O: PAGEZERO/TEXT/LINKEDIT, LC_MAIN,
exact LC_BUILD_VERSION platform (macOS 1, iOS 2, simulator
7), dyld/libSystem commands, ad-hoc SHA-256 signature
computed in Nirmal. Startup uses raw BSD syscalls on Darwin
(libSystem dyld binds still open). iOS device output is
structural only, not installable without owner signing/
provisioning; target_support(6) stays 3.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Writers + rejects + determinism | containers_test exit 42 | exit 42 | seed-kit run |
| PE structure/ABI | file + llvm-objdump -d hello.exe | PE32+ console x86-64; sub rsp,0x38, GetStdHandle/WriteFile/ExitProcess IAT calls, exit imm 7 | sha256 140e3662c60aa6626e5a4dba877d29ac516eabe113eed182059fa8e4f58c4e4c (1536B) |
| Mach-O macOS ARM64 | file + llvm-objdump headers/disasm | Mach-O arm64, 9 cmds, LC_MAIN, mov x16 write/exit svc | sha256 f06599312628186d04a0c3e5974a4f92acd6f98a5d094ad1a0afde2afc60ee2d (16493B) |
| Mach-O iOS device/sim, macOS x86-64 | same checks, platform ids 2/7/7/1 | pass structural | sha256 e8a1fa4f.., 80163cdf.., dc62ed09.., 3a735736.. |
| Signature correctness | independent Python SHA-256 of first page vs CodeDirectory slot | match on all 4 checked images | host check 20261231T062921Z |
| Descriptor claim update | target_test exit 42 (support 1 for PE/Mach-O ids, iOS device select = -5) | exit 42 | seed-kit run |

## Gate results

BLOCKED/open: native Windows run, native Mac run, iOS
simulator/device run + owner signing, Win64/Darwin codegen
retarget, COFF/Mach-O object+link for arbitrary programs,
dyld binds, .reloc/SEH/TLS, DLL export, window backend,
notarization. No merge/release/spending.

## Review and next action

Owner review; merge order NIR-CODE-03 slice first. Owner
machine runs are the next evidence gate for support level 0.
