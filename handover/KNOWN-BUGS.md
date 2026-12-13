# Known bugs / audit findings (unresolved, refresh against snapshot)
- Repeated main CI failures: CONFIRMED latest main eb59e95 failure, no green in last 100 main runs.
- Intermittent sync-mp.nirmal -O3 exit 1 instead of 42; scheduling-sensitive spin limits vs compiler correctness - investigate separately.
- Self-hosted differential mismatch cross-x86/interrupt/aarch64-linux-gnu.
- Potential stale delete-confirmation state in kernel/shell.c.
- Missing mandatory passing-CI merge protection (branches unprotected in inventory).
- Incomplete compiler/self-hosted emitter parity; incomplete full-compiler bootstrap verification.
- PR #317 Punjabi corpus 2752 records, 332 requiring linguistic review (per owner audit); verified only first 30 owner forms; production NOT APPROVED.
- Incomplete Punjabi dictionary/native-speaker verification; dictionary 330 records, 0 production-approved.
- Kernel scalability limits; missing formatter and LSP; inconsistent/outdated status docs.
