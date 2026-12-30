# Tensor/matrix AI library + tiny inference demo (NIR-LIB-01)

Allocation-free quantized fixed-point matrices for tiny neural
inference, in pure Nirmal: `tensor.nirmal` (module `ਟੈਂਸਰ`),
acceptance `tensor_test.nirmal`, demo app
`tiny_inference_demo.nirmal`, benchmark `tensor_bench.nirmal`
with C reference `benchmarks/tensor_bench.c`.

## Why fixed-point, not float

On main `169f4ed` the pure native backend rejects `ਦਸ਼ਮਲਵ੬੪`
global arrays and f64 function parameters/returns
(`native backend does not support this IR`; f64 locals work),
and cross-module public calls need the NIR-CODE-02 backend
work (PR #454, in integration PR #458) that is not on main yet.
Quantized integer inference is also the standard tiny-ML
deployment form: deterministic, exact, no FPU. Values are
`ਪੂਰਨ੩੨` fixed-point, scale 256 (256 = 1.0, 128 = 0.5,
resolution 1/256).

## API (spellings PROPOSED)

4 slots (0..3), each up to 16x16 row-major in one static
buffer; a vector is 1 column. Single instance, plain cells,
not atomic — caller synchronizes or runs single-threaded /
IRQ-masked (`--single-core`), same contract as `byte_ring`.
Every invalid slot/index/shape/overflow returns `ਝੂਠ` / -1 /
caller fallback with all slots unchanged; nothing traps.
Output may alias an input (results staged in a temp buffer).

- Shape/IO: `ਟੈਂਸਰਸਾਫ਼`, `ਟੈਂਸਰਆਕਾਰਦੇਓ`, `ਟੈਂਸਰਕਤਾਰਾਂ`,
  `ਟੈਂਸਰਕਾਲਮ`, `ਟੈਂਸਰਹੈ`, `ਟੈਂਸਰਪਾਓ`, `ਟੈਂਸਰਲਓ` (fallback),
  `ਟੈਂਸਰਭਰੋ`, `ਟੈਂਸਰਪਛਾਣ` (identity), `ਟੈਂਸਰਨਕਲ`
- Math: `ਟੈਂਸਰਜੋੜੋ`, `ਟੈਂਸਰਘਟਾਓ`, `ਟੈਂਸਰਸਕੇਲਰ`,
  `ਟੈਂਸਰਗੁਣਾ` (matmul, i64 accumulate, rescale once,
  round-to-nearest ties away from zero), `ਟੈਂਸਰਪਲਟੋ`
- Activations/classifier: `ਟੈਂਸਰਰੀਲੂ`, `ਟੈਂਸਰਸੀਮਾ` (clamp),
  `ਟੈਂਸਰਵੱਧਸੂਚਕ` (argmax, first max wins ties)
- Convert: `ਪੂਰਨਤੋਂਟੈਂਸਰ` (fallback on overflow),
  `ਟੈਂਸਰਤੋਂਪੂਰਨ` (truncate toward zero)

Scalar/matmul inputs must satisfy |value| <= 10,000,000
(real |x| <= 39062.5) so 16 i64 products cannot overflow;
larger inputs are rejected, never wrapped. Add/sub compute
in i64 and range-check before storing.

## Demo app

`tiny_inference_demo.nirmal`: hand-set (not trained)
3 -> 4 -> 3 MLP. Hidden: relu(x), relu(y), relu(z),
relu(0.5(x+y+z) - 1.5). Scores: 2*own feature - other two
+ 0.25*energy. No hosted IO exists in the pure native
backend yet, so the app reports by exit code: 42 iff all
three known inputs classify exactly, with exact scores
(960, -384, -576), class 1 score 1424, class 2 score 1216
(scale 256). Inputs: (2, 0.25, 0) -> 0, (0, 3, 0.5) -> 1,
(0.25, 0, 2.5) -> 2.

## Build / test (exit 42 = pass)

```sh
# Pure Nirmal kit (integration gen2 kit; main kit lacks
# cross-module public calls until NIR-CODE-02 lands)
nirmal-self build lib/freestanding/tensor.nirmal \
  lib/freestanding/tensor_test.nirmal --single-core -o tensor-test
./tensor-test; echo $?
nirmal-self build lib/freestanding/tensor.nirmal \
  lib/freestanding/tiny_inference_demo.nirmal --single-core -o demo
./demo; echo $?
# Stage0 (Rust) compiler, same files
cargo build --manifest-path compiler/Cargo.toml --offline --locked
compiler/target/debug/nirmal build lib/freestanding/tensor.nirmal \
  lib/freestanding/tensor_test.nirmal --single-core -o tensor-test-s0
./tensor-test-s0; echo $?
```

## Benchmark vs C (measured, no claim)

Workload: 20000 x (16x16 * 16x16) fixed-point matmul +
0.25 rescale feedback, identical algorithm/inputs both
sides, final checksum -32 and exit 42 both sides.
AMD EPYC 9D25, shared VM (wall noisy, user time reported),
median of 3, 2026-12-30:

| Build | User time |
|---|---:|
| Nirmal pure kit (unoptimized native backend, API bounds checks) | 2.814 s |
| C gcc 13.3 -O0 | 0.224 s |
| C gcc 13.3 -O2 | 0.097 s |

Nirmal is ~29x slower than C -O2 on this workload today.
The native-backend optimizer work (PRs #455/#461-#466) is
not on main; re-measure after it lands. Binary sizes:
Nirmal bench 24,957 B, C -O2 16,048 B (dynamic libc).

## Not claimed

No training, no float tensor, no softmax/exp, no dynamic
shapes beyond 16x16, no multi-instance/thread safety, no
speed claim. Float support and larger shapes wait on
backend work; spellings are PROPOSED pending owner review.
