# Benchmark competitor-code proof manifest — slice D

Owner order (2027-01-01): the Nirmal repository must be literal
100% Nirmal. The 37 foreign-language benchmark files below
(C 11, Rust 9, Zig 9, Python 8; 83226 bytes total) were removed
from this repository in the slice-D draft PR. They are the
C/Rust/Zig/Python comparison code that historical speed claims in
`docs/PERFORMANCE.md` were measured against, so this manifest pins
their exact bytes for proof preservation.

## Pinned source

- Repository: `parmtech/Nirmal`
- Commit: `6e4d6dab1fa8f948e468c42e502a56cb57a0451c` (main, PR #565 merged)
- Every SHA-256 below is the file content at that commit.

## Restore / verify

```sh
git checkout 6e4d6dab1fa8f948e468c42e502a56cb57a0451c -- benchmarks/
sha256sum benchmarks/src/array.c   # compare with the table
```

## SEPARATE-REPO PROPOSAL — OWNER DECISION PENDING

**Flag:** plan `NIRMAL-100-PLAN.md` section 5 option (a) proposes
moving these benchmarks to a separate repository (e.g.
`parmtech/Nirmal-benchmarks`) seeded from commit `6e4d6da`, so the
comparison proof stays runnable while this repo stays literal
100% Nirmal. That repository has NOT been created: creating it,
choosing its name/visibility, and re-running the comparisons
there are owner decisions. Until then the proof is preserved by
this manifest plus git history at the pinned commit; no speed
claim in this repo should be re-stated as current without
re-running the comparison from the restored files.

The Nirmal benchmark programs (`benchmarks/**/*.nirmal`), the
benchmark READMEs and the dreamer evidence notes stay in this
repo. `benchmarks/bench.py` and the other Python runners are in
the removed set, so the historical runner commands in
`benchmarks/README.md` only work on a restored checkout.

## Removed files (37)

| Path | Bytes | SHA-256 at 6e4d6da |
|---|---:|---|
| `benchmarks/alloc_bench.py` | 1160 | `8004c4174f6f9c037f015072529fea83c51a766630491816be1fc04e9057a09e` |
| `benchmarks/bench.py` | 8420 | `4b282f7044aaa1ff1ff5c46b0f237273c3c44e284ee614f758ced9be2fb0cc83` |
| `benchmarks/core_bench.py` | 1278 | `a2caa10108741a2bdb46937b16348e0b136945e005b1b143be7afac653e25648` |
| `benchmarks/dreamer/assess.py` | 5468 | `353038b5dec539568c263ecd036c69e8cfddab408b6c64916597c81243f648fa` |
| `benchmarks/dreamer/chains.c` | 1108 | `7ec70b01f10c69c4e09bae2ae25d3c6d85e504339fc3471a5503a02965cacdd2` |
| `benchmarks/dreamer/chains.rs` | 1089 | `6d869906645c05266027e6db7566597cb376a8c6b258c8170830b4f9612c0a04` |
| `benchmarks/dreamer/chains.zig` | 1345 | `61cfb5fd9524ea74237373d21ad3e5ffab01f210a508b9c18fed10afd93bcb70` |
| `benchmarks/dreamer/compare.py` | 7019 | `d5400f4934f02ca1d1b1e81b1dcc0b71e9c816b35ef0562f35f7a6ae0e37be4a` |
| `benchmarks/dreamer/fixtures.py` | 3566 | `3d46f2038bec534c29a943b3539adcd2183ee0746397a168599adab433b450f2` |
| `benchmarks/dreamer/jobs.c` | 953 | `c09be25efc9c66a7f848630d47d6da18f180b168578894b1f35ef8546874ccc9` |
| `benchmarks/dreamer/jobs.rs` | 1044 | `e4bf644e21bca4b03cabb6bc629aff74f13a6803def99a1664e93fa468156d5c` |
| `benchmarks/dreamer/jobs.zig` | 1474 | `9ca43bcfdd1890fe95642745adcdd0c06075e96a5e1a621e692036098697f4b3` |
| `benchmarks/dreamer/peak_probe.c` | 2582 | `186232c190a896633e019a21f7786c2f09ad13046c24729f22717beb531af3a2` |
| `benchmarks/dreamer/rules.c` | 6719 | `0d1304316c8348d1cbd30c2898cd6223c80f04c2b89543112eae35c1d09f3454` |
| `benchmarks/dreamer/rules.rs` | 5631 | `31db546e905be279d4c9ec0071b79af248f3427e0e80ce7522edc614c66714fd` |
| `benchmarks/dreamer/rules.zig` | 7217 | `ebb3c11625eb9c2d5b06b1d80799e43510d7c72e0a7bdd1c1817924693dc2f01` |
| `benchmarks/low_resource.py` | 18848 | `fc1109f3d1c05c2822f769cfa00c2d6f7bf4981f03e29c4f75c4b61a12d37c8e` |
| `benchmarks/quantum_sim.py` | 2221 | `5d1ff13d681de56ffe9df9310feda8b9c0306732a0aa9cef8fad29d9e1af69f3` |
| `benchmarks/src/array.c` | 361 | `8fb01bb92bcce829d12e2aaac340354cb0c2963691fb5cf204cc7462bdf2e1fd` |
| `benchmarks/src/array.rs` | 384 | `d1798b72032fa72163b18f4816ada05a32dee2ced2d8e20b4f64fbd63947452a` |
| `benchmarks/src/array.zig` | 335 | `afd7695918636f2136eefbe7a093dd8d501e308b8b5648613b2cbfeb439ab666` |
| `benchmarks/src/branch.c` | 263 | `daa190f7c9271d69e2b2643794a0e3f3ff1f61dce1796aa6aa26da15a577a1ae` |
| `benchmarks/src/branch.rs` | 280 | `81beef79f2fbfa5f8b94d4dd35ef35222e8e6040e6d448523577057c053e1d0d` |
| `benchmarks/src/branch.zig` | 299 | `255af6982ddc84274614731fd4bb4cee4788c8cd17e8183db8226a986f29fc44` |
| `benchmarks/src/call.c` | 231 | `f8d25eb2fe41777ae8229a984b4e29de07c21244b39064ac70b2918c39853c9b` |
| `benchmarks/src/call.rs` | 216 | `05988a194bdbb1856e93925577d42a12e2afb0579b1aa3bd8a9d299435bbd33f` |
| `benchmarks/src/call.zig` | 232 | `9e6f2fac032cd75fab24a77cb1d4ee848bc2c8f0f267433ed40441ecc8fca9a2` |
| `benchmarks/src/divmod.c` | 218 | `06076774f093d82ca388e968b28e94f8d6b3dfacdb07c7e5951a19710d1b5949` |
| `benchmarks/src/divmod.rs` | 225 | `86e7d725a0a36edddfa0716d8fe4d87252c8104fbf816d82a0d4110e05bb64dc` |
| `benchmarks/src/divmod.zig` | 250 | `fd7c5aa4c5122dec5484b4a8516a6d89b1ad51f0d175a23a1d69e3dd861b0666` |
| `benchmarks/src/float.c` | 214 | `25b13385a24318e96887227989e78dafa4ac873f6477743c5591cbd8bfb43180` |
| `benchmarks/src/float.rs` | 192 | `bd85264c56a81d13e8d4cad5941920724e846921e589f3f2bbcb817cb8bec710` |
| `benchmarks/src/float.zig` | 224 | `b3947e2a76f448bd2f6ad69e8d204baff1912865fb4b3711cdc7ea50cb7edd02` |
| `benchmarks/src/workload.c` | 291 | `648a6367bd1dec11e77109a78d5b451c3f327cba2d8d1bd1c771b9e76b1b4891` |
| `benchmarks/src/workload.rs` | 319 | `9fbc8685a998ba2dff19bb956fef26933d4196646378425db4261f3e6bb377ce` |
| `benchmarks/src/workload.zig` | 329 | `08d3985c171f3a3536411983e0c825d88f0c5172dd889c9f1b5f2b4b3cbb4336` |
| `benchmarks/tensor_bench.c` | 1221 | `bdc9f08b5937de203839c0672795fe40b0dc3bb389650daac8d717cac959c066` |
