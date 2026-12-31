# NIR-CODE-06 — Windows x64 console execution

- Blueprint: v1
- Event: TESTED
- Scope: Run the existing PE32+ fixture with the Windows loader and Win32 console calls.
- Base: `1c3d6cb81474e5dc96b3249fbf9db564963a0edc`
- Branch and PR: `codex/windows-console-proof`, [#542](https://github.com/parmtech/Nirmal/pull/542)
- Test environment: Ubuntu 24.04 cross-build with the pinned Linux x86-64 seed and Windows Server 2025 x64 GitHub-hosted runtime.

The emitted PE has SHA-256 `dd94d094926d6f31674429c75b30cf3c3fb31fdfd650c4ca4c9de33c94c2d9f7`. Windows ran it with exit 42 and stdout `Sat Sri Akal from Nirmal Windows PE`. The first job propagated a failing CI shell status after observing both expected results. The workflow now exits successfully after checking both values. [Initial Windows job](https://github.com/parmtech/Nirmal/actions/runs/52953836437/job/163950981245)

Milestone acceptance remains open for wider ABI differential coverage and independent qualification.
