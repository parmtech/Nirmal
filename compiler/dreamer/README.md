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

## Build and verify on Linux x86-64

With Clang 18, LLD, GNU strip, Python 3 and a Nirmal stage-0 binary on hand, build the self-hosted emitter and then Dreamer. The stage-0 path below follows the repository README.

```sh
output=$(mktemp -d)
NIRMAL_CLANG=clang-18 NIRMAL_LINKER=lld \
  sh compiler/selfhost/bootstrap.sh compiler/target/release/nirmal "$output"
NIRMAL_CLANG=clang-18 compiler/dreamer/build.sh "$output/stage3" "$output/dreamer"
"$output/dreamer" compiler/dreamer/examples/difference.dream
python3 compiler/dreamer/test_dreamer.py "$output/dreamer"
```

The engine is written in Nirmal. Its small Linux host and startup assembly provide the platform ABI. The build script expects the documented self-hosted emitter ABI and a matching Clang and LLD. It emits Dreamer as a standalone x86-64 Linux binary. The language fixture includes the matching compiled [Nirmal example](examples/difference.nirmal).
