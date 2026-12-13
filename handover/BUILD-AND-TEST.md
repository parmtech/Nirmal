# Build and test
See repo README/STATUS/docs and .github/workflows/compiler.yml. Rust cargo tests, conformance, differential, QEMU boot tests in CI. Toolchain versions: check workflow + rust-toolchain files in repo at main eb59e95. Do not trust historical pass counts; rerun.
Historical (2026-12-13 reports, unverified at handover): conformance 127/135 covered 8 partial, differential >1000 mismatch 0 in some reports, native 22/22, shell ~219 build-only, 48 QEMU boots PASS earlier.
