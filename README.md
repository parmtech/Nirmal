# Nirmal • ਨਿਰਮਲ

ਪੰਜਾਬੀ ਵਿੱਚ ਆਪਣਾ ਪਹਿਲਾ ਪ੍ਰੋਗਰਾਮ ਲਿਖੋ। ਹੇਠਾਂ `ਜੋੜ` ਦੋ ਅੰਕ ਜੋੜਦਾ ਹੈ ਤੇ `ਪਰਖ` ਜਵਾਬ ਵਾਪਸ ਕਰਦਾ ਹੈ।

```text
ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ ਅ + ਬ;
}
ਕੰਮ ਪਰਖ() -> ਪੂਰਨ੩੨ {
    ਰੱਖ ਨਤੀਜਾ = ਜੋੜ(20, 22);
    ਵਾਪਸ ਨਤੀਜਾ;
}
```

Nirmal is an experimental Gurmukhi-first compiler for x86-64 Linux. Rust checks a single source file and emits LLVM IR. Clang generates native code. Running the result requires no AI service, compiler, interpreter or network access. Hosted executables use the Linux system toolchain. The [kernel experiment](kernel/README.md) runs the Nirmal physical frame allocator, timer callback and [round-robin scheduler](kernel/SCHEDULER.md). Two independent [Nirmal run queues](kernel/queues.nirmal) also distribute preempted tasks between two logical CPUs. A separate [user-mode test](kernel/USERSPACE.md) runs two copies of a Nirmal executable and prints Gurmukhi text through a kernel call. C and assembly handle CPU state, the boot interface and syscall transitions.

## Run the example

Use x86-64 Linux with Rust and Cargo (CI uses 1.88.0), Clang 18, the system C development tools and GNU binutils. From the repository root run the following in Bash.

```sh
export NIRMAL_CLANG=clang-18
cargo build --manifest-path compiler/Cargo.toml --release --offline --locked
N=compiler/target/release/nirmal
source_file=compiler/tests/fixtures/sum42.nirmal
"$N" check "$source_file"
"$N" build "$source_file" --entry ਪਰਖ -O2 -o ./sum42
status=0
./sum42 || status=$?
echo "$status"
```

**ਜਵਾਬ 42 ਆਵੇਗਾ।** ਪ੍ਰੋਗਰਾਮ ਜਵਾਬ ਨੂੰ exit status ਵਜੋਂ ਮੋੜਦਾ ਹੈ। ਉੱਪਰਲੀ ਆਖ਼ਰੀ ਲਾਈਨ ਉਸ ਨੂੰ ਸਕਰੀਨ ਉੱਤੇ ਵਿਖਾਉਂਦੀ ਹੈ।

## Ask for a name in Punjabi

[ਸਲਾਮ](kernel/greet.nirmal) ਪੰਜਾਬੀ ਵਿੱਚ ਨਾਂ ਪੁੱਛਦਾ ਹੈ। ਨਾਂ ਲਿਖ ਕੇ Enter ਦਬਾਓ। ਜੇ ਸਿਰਫ਼ Enter ਦਬਾਓਗੇ ਤਾਂ ਇਹ ਤੁਹਾਨੂੰ ‘ਦੋਸਤ’ ਆਖੇਗਾ।

~~~sh
"$N" build kernel/greet.nirmal -O2 -o ./greet
./greet
~~~

~~~text
ਤੁਹਾਡਾ ਨਾਂ? ਟੋਂਗ
ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, ਟੋਂਗ!
~~~

The same source runs as a Linux executable and inside the serial guest.
The compiler supports [immutable text](docs/PROTOTYPE.md#utf-8-text),
function arguments and results, byte counts and byte access, equality,
line input and output. The guest supplies its own I/O hooks.

## Try a Punjabi conversation

[ਗੱਲਬਾਤ ਦੀ ਪਰਖ](docs/PUNJABI-DIALOGUE.md) ਵਿੱਚ ਪਹਿਲਾਂ `ਮੇਰਾ ਏ` ਲਿਖੋ। ਜਦੋਂ ਨਿਰਮਲ ਪੁੱਛੇ ਕਿ ਕਿਹੜੀ ਚੀਜ਼, ਤਾਂ `ਕੱਪ` ਲਿਖੋ। ਹੁਣ `ਨਹੀਂ, ਚਾਹ` ਲਿਖੋ ਤੇ ਪੁੱਛੋ `ਕੱਪ ਕਿਹਦਾ ਏ?`

~~~sh
cargo run --offline --locked --release --manifest-path compiler/Cargo.toml --example nirmal-punjabi
~~~

The offline research example tracks short typed conversations in memory. It can interpret references to two sample file names without opening anything. It runs separately from the native compiler and guest console.

## Read a file through the guest OS

[ਫ਼ਾਈਲਾਂ ਪੜ੍ਹ ਕੇ ਵੇਖੋ](docs/PUNJABI-READER.md) · In a complete Linux x86-64 artifact with QEMU and SeaBIOS, run `chmod +x results/nirmal-reader` and `./results/nirmal-reader`. Try `ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ`, then `ਫਾਈਲ "ਨੋਟ" ਪੜ੍ਹੋ`. An indirect request like `ਇਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?` asks for confirmation. The separate reader guest operates on a private copy of a K5 test volume.

Try `ਮੈਂ ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?` for the 16 most recent visits, newest first. After a list, try `ਦੂਜੀ ਵਾਲੀ`, then `ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ`. Check the file name before answering `ਹਾਂ`. The [native reader](kernel/reader.nirmal) tracks the visit order in private memory. Run `/reset` to forget the session history. Try `ਲਿਖਤ ਵਿੱਚ "ਪੰਜਾਬੀ" ਲੱਭੋ` to find files by exact content; the result list does not change visit history. Try `ਅਰਥ ਤੋਂ "hello" ਲੱਭੋ` for explicit dictionary-assisted related search, with selected multilingual lexical groups. Combine two concepts with `ਅਰਥ ਤੋਂ "ਚਾਹ" ਤੇ "ਕੱਪ" ਲੱਭੋ`. Known ambiguous terms ask for an explicit sense before scanning; a short reply like `ਗਲ ਵਾਲਾ` resumes the original search. Repeat a completed search with `ਉਹੀ ਫੇਰ ਲੱਭੋ` or change one term using `ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ`.

## Write a file in Punjabi

[ਫ਼ਾਈਲ ਬਣਾਓ ਤੇ ਲਿਖੋ](docs/PUNJABI-EDITOR.md) · From the same artifact run `./results/nirmal-reader --edit --save-as my-nirmal.img`. Try `"ਡਾਇਰੀ" ਨਾਂ ਦੀ ਫ਼ਾਈਲ ਬਣਾ ਦੇ`, then `ਹਾਂ`. Try `ਇਹਦੇ ਵਿੱਚ "ਕੱਲ੍ਹ ਮਿਲਾਂਗੇ" ਲਿਖ ਦੇ`. Check the preview before confirming a full replacement. Exit with `/quit` and reopen with `./results/nirmal-reader --disk my-nirmal.img`. The original test image stays intact. Without `--save-as`, edits are temporary.

## What works

| Command | Result |
| --- | --- |
| `check INPUT` | Parse and type-check locally. No Clang required. |
| `emit-ir INPUT [--entry NAME] [--export NAME=ALIAS] [-o FILE]` | Write unoptimized LLVM IR to stdout or a file. |
| `emit-obj INPUT [--entry NAME] [--export NAME=ALIAS] [-O0\|-O2] -o FILE` | Generate a relocatable ELF object with no hosted wrapper. |
| `build INPUT [--entry NAME] [-O0\|-O2] -o FILE` | Link a Linux program. The default entry is `ਮੁੱਖ`. |

A named entry must take zero arguments and return `ਪੂਰਨ੩੨`. The shell observes its low eight bits. Clang defaults to `clang` on PATH. Set `NIRMAL_CLANG` to a different executable if needed.

## Kernel development

[The frame allocator](kernel/frames.nirmal) uses zeroed, fixed-length storage. Its declarations require the explicit `--single-core` option. This option is available for all four commands. Callers must serialize access. Repeat `--export NAME=ALIAS` for separate callbacks with distinct names.

```sh
"$N" check kernel/frames.nirmal --single-core
"$N" emit-obj kernel/frames.nirmal --single-core --entry ਮੁੱਖ \
  --export ਪੇਸ਼=offer --export ਛੱਡ=release --export ਗਿਣਤੀ=count -O2 -o frames.o
nm -g frames.o
```

ਪਹਿਲੇ ੨ MiB ਬੂਟ ਅਤੇ ਕਰਨਲ ਲਈ ਰਾਖਵੇਂ ਹਨ। ਕੰਮ ਲਈ ਮੈਮਰੀ ੪ KiB ਦੇ ਪੰਨਿਆਂ ਵਿੱਚ ਮਿਲਦੀ ਹੈ। ਜਦੋਂ ਪੰਨਾ ਵਾਪਸ ਮਿਲਦਾ ਹੈ, ਕਰਨਲ ਉਸ ਨੂੰ ਅਗਲੀ ਵਾਰ ਦੇਣ ਤੋਂ ਪਹਿਲਾਂ ਸਾਫ਼ ਕਰਦਾ ਹੈ।

## Try the Punjabi console

From a complete CI artifact on Linux with Python 3 and QEMU installed,
run `python3 -B kernel/terminal.py`. For a source build, first use the
[build instructions](kernel/README.md#run-the-probes). Try a RAM session
with the following commands.

~~~text
ਫਾਈਲ ਬਣਾਓ "ਮੇਰਾ ਕੰਮ"
ਲਿਖੋ "ਮੇਰਾ ਕੰਮ" "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ"
ਨਾਂ ਬਦਲੋ "ਮੇਰਾ ਕੰਮ" "ਨੋਟ"
ਕਾਪੀ ਕਰੋ "ਨੋਟ" "ਨਕਲ"
ਪੜ੍ਹੋ "ਨਕਲ"
ਚਲਾਓ "ਸਲਾਮ"
ਟੋਂਗ
ਪ੍ਰੋਗਰਾਮ ਚਲਾਓ "ਹਿਸਾਬ"
ਬੰਦ ਕਰੋ
~~~

Enter `ਟੋਂਗ` at the name prompt. See the [K5.1 console guide](kernel/CONSOLE.md)
for persistent images, folder transfers, aliases and limits.

## Reproduce the tests

```sh
cargo test --manifest-path compiler/Cargo.toml --offline --locked
cargo test --manifest-path compiler/Cargo.toml --offline --locked --release
# The boot tests additionally require Python 3, qemu-system-x86 and SeaBIOS.
bash kernel/smoke.sh
```

[GitHub Actions](https://github.com/parmtech/Nirmal/actions/workflows/compiler.yml) runs both Rust profiles, builds programs with and without optimization, checks exit codes and expected exceptions, and runs 64 QEMU boots including context switches, two-CPU job distribution, [live task migration](kernel/SCHEDULER.md#k31-live-task-migration), user-process isolation, the Punjabi shell, read-only dialogue, confirmed edits and disk recovery. The workflow artifact includes logs, hashes, disassembly and the Linux compiler. After extracting the artifact, restore executable permissions with `chmod +x results/nirmal results/greet`. Run `./results/greet` to try the greeting directly on Linux.

## Project guide

- [Implemented language reference](docs/PROTOTYPE.md) and [executable cases](compiler/tests/fixtures/manifest.tsv)
- [Conformance matrix](docs/CONFORMANCE.tsv) for the earlier RFCs
- [Kernel boot protocol, trap test and limitations](kernel/README.md)
- [Task switching, two-CPU jobs and benchmark method](kernel/SCHEDULER.md)
- [User processes, syscall ABI and Gurmukhi output](kernel/USERSPACE.md)
- [Design roadmap](docs/PROTOTYPE-ROADMAP-v0.8.md) and [longer-term design](docs/CORE-SPEC.md)

The older RFCs describe goals. Full ownership checking, a module system, device APIs, general-purpose virtual memory management, general SMP scheduling and preemptible user applications are still future work. The hosted comparison in `kernel/build/scheduler.csv` measures one scheduling workload. The kernel remains experimental.

[Apache License 2.0](LICENSE)
