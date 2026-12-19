# Dreamer on Nirmal

Dreamer solves finite, checked integer relationships. Give it a goal and a set of facts and rules. It propagates known values, explores finite alternatives, and returns a value when the surviving alternatives agree on the goal.

## Dreamer and the compiler

```mermaid
flowchart LR
    subgraph D["Dreamer • ਨਿਯਮਾਂ ਤੋਂ ਜਵਾਬ"]
        D1[".dream ਫ਼ਾਈਲ<br/>ਪੱਕੀਆਂ ਕਦਰਾਂ + ਰਿਸ਼ਤੇ + ਮੰਗਿਆ ਜਵਾਬ"]
        D2["ਫ਼ਾਈਲ ਅਤੇ ਨਿਯਮਾਂ ਦੀ ਜਾਂਚ"]
        D3["ਪਤਾ ਕਦਰਾਂ ਤੋਂ ਗੁੰਮ ਕਦਰਾਂ ਕੱਢੋ<br/>ਸ਼ਰਤਾਂ ਨਾਲ ਚੋਣਾਂ ਪਰਖੋ"]
        D4["ਮੰਨੀਆਂ ਚੋਣਾਂ ਇੱਕੋ ਜਵਾਬ ਦੇਣ → 42"]
        D1 --> D2 --> D3 --> D4
    end
    subgraph C["ਕੰਪਾਇਲਰ • ਕੋਡ ਤੋਂ ਚੱਲਣਯੋਗ ਫ਼ਾਈਲ"]
        C1[".nirmal ਫ਼ਾਈਲ<br/>ਪ੍ਰੋਗਰਾਮ ਦੀਆਂ ਹਦਾਇਤਾਂ"]
        C2["ਬਣਤਰ ਅਤੇ ਕਿਸਮਾਂ ਦੀ ਜਾਂਚ"]
        C3["LLVM IR → ਮਸ਼ੀਨ ਕੋਡ → executable"]
        C4["CPU executable ਚਲਾਏ → exit 42"]
        C1 --> C2 --> C3 --> C4
    end
```

On the left the CPU runs the already built Dreamer engine. Applying a `.dream` file produces a checked answer during that invocation. On the right the compiler creates a reusable native executable from a `.nirmal` source file. The two examples calculate the same result.

## Try subtraction

```text
remember v0 52;
remember v1 10;
ਘਟਾਓ v2 v0 v1;
dream v2;
```

`ਘਟਾਓ v2 v0 v1` says that `v2 = v0 - v1`. The English alias is `minus`. All three slots must be distinct. Dreamer stores the relation using the same internal form as `together v0 v2 v1`, so the solver can find any one of the three values when it knows the other two. Inferred values must fit the signed 32-bit range.

For a single model, exit status 2 means invalid input, 3 means contradictory constraints, 4 means the goal has no single determined answer, and 74 means output failed. Batch output expresses model failures as `!2`, `!3`, or `!4` without dropping the remaining models. Whole-file input failures can still fail the command. The experimental packed streaming mode can encounter a read error after earlier output. Ordinary input keeps eager UTF-8 validation.

## Verify a model before publishing its answer

Pass `--verify` for a single-model file.

```sh
"$output/dreamer" --verify compiler/dreamer/examples/difference.dream
```

Dreamer validates and solves the same input twice. The normal route can use
its path and worklist optimizations. The reference route scans the equations
in order and repeats after each pass that binds another slot. It checks fully
known equations directly and uses the same signed 32-bit range check when
binding new values. There are at most 64 new slots in a reference solve.

A successful verification prints the value only if both routes report the
same status and the same value. Status 70 with empty standard output means
the two routes disagreed. Matching invalid-input, contradiction, and
undetermined statuses retain their existing meanings. Verification shares
the parser, checked binding, and alternative exploration with the normal
route. It cross-checks propagation and does not certify correctness outside
the supported rule model. The extra solve is enabled by `--verify` for
single-model files. Batch and shared modes use their existing execution
paths.

## Build and verify on Linux x86-64

With Clang 18, LLD and a Nirmal stage-0 binary on hand, build the self-hosted emitter and then Dreamer. Python 3 is used for the test suite. The stage-0 path below follows the repository README.

```sh
output=$(mktemp -d)
NIRMAL_CLANG=clang-18 NIRMAL_LINKER=lld \
  sh compiler/selfhost/bootstrap.sh compiler/target/release/nirmal "$output"
NIRMAL_CLANG=clang-18 compiler/dreamer/build.sh "$output/stage3" "$output/dreamer"
"$output/dreamer" compiler/dreamer/examples/difference.dream
python3 compiler/dreamer/test_dreamer.py "$output/dreamer"
```

If you already have a trusted native Nirmal emitter, build all three
bootstrap generations from that seed with
`sh compiler/selfhost/bootstrap.sh --from-emitter /path/to/nirmal-emitter "$output"`.
The fixed-point check compares the emitted IR before publishing the stages.
Clang and the hosted C runtime are still needed to link the emitter.

The engine, build step that prepares its LLVM IR, x86-64 startup object writer and final ELF packer are written in Nirmal. The Linux host provides the platform ABI. The build helper uses the emitter’s `--extern-symbol` option to call the system C library for binary standard I/O. Rebuild older emitters from the current source before using this option. The build script expects the documented self-hosted emitter ABI and a matching Clang and LLD. It emits Dreamer as a standalone x86-64 Linux binary. The language fixture includes the matching compiled [Nirmal example](examples/difference.nirmal).
