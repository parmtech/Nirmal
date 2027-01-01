# <img src="assets/brand/nirmal-icon.svg" width="44" height="44" align="middle" alt=""> Nirmal • ਨਿਰਮਲ

ਪੰਜਾਬੀ ਵਿੱਚ ਆਪਣਾ ਪਹਿਲਾ ਪ੍ਰੋਗਰਾਮ ਲਿਖੋ। ਹੇਠਾਂ `ਜੋੜ` ਦੋ ਅੰਕ ਜੋੜਦਾ ਹੈ ਤੇ `ਪਰਖ` ਜਵਾਬ ਵਾਪਸ ਕਰਦਾ ਹੈ।

> **ਪਹਿਲਾਂ ਸੱਚ ਪੜ੍ਹੋ:** [STATUS.md](STATUS.md) ਦੱਸਦਾ ਹੈ ਕਿ ਕੀ ਬਣਿਆ ਹੈ, ਕੀ ਅਧੂਰਾ ਹੈ ਤੇ ਕੀ ਸਿਰਫ਼ design ਹੈ (conformance score STATUS ਵਿੱਚ ਹੈ)। ਪੁਰਾਣੀਆਂ spec ਫਾਈਲਾਂ ਇਤਿਹਾਸ ਹਨ; ਟਕਰਾਅ ਹੋਵੇ ਤਾਂ STATUS ਸੱਚ ਹੈ। Formatter ਤੇ LSP ਦੀ ਮੌਜੂਦਾ ਸਮਰੱਥਾ [docs/TOOLING.md](docs/TOOLING.md) ਵਿੱਚ ਹੈ।
>
> **ਮਾਲਕ ਦੀ ਮੰਗ:** Nirmal ਦੁਨੀਆ ਭਰ ਦੀ ਪੰਜਾਬੀ ਦੇ ਸਾਰੇ ਰੂਪ/ਬੋਲੀਆਂ ਸਮਝੇਗੀ — ਇੱਕੋ ਗੱਲ ਜਿਵੇਂ ਵੀ ਕਹੀ ਜਾਵੇ; ਪੱਕਾ ਨਾ ਹੋਵੇ ਤਾਂ "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?" ਪੁੱਛੇਗੀ, ਅੰਦਾਜ਼ਾ ਨਹੀਂ ਲਾਵੇਗੀ। ਇਸਦਾ ਮੁੱਢਲਾ typed-intent resolver subset ਬਣ ਚੁੱਕਾ ਹੈ; ਪੂਰੀ ਭਾਸ਼ਾਈ ਸਮਝ, native-speaker verification ਅਤੇ speech ਅਜੇ ਬਾਕੀ ਹਨ ([v0.9](docs/spec/NATURAL-PUNJABI-v0.9.md), [v0.10](docs/spec/PUNJABI-LINGUISTIC-COVERAGE-v0.10.md))।
>
> **ਪੂਰਾ focus:** ਤੇਜ਼, memory-efficient, powerful, reliable — machine/hardware level ਉੱਤੇ C/Rust/Zig ਵਰਗੀ power ਤੇ performance। Speed ਦਾ ਦਾਅਵਾ ਸਿਰਫ਼ benchmark number ਨਾਲ ਹੋਵੇਗਾ, ਬਿਨਾਂ number ਦੇ ਨਹੀਂ।

```text
ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ ਅ + ਬ;
}
ਕੰਮ ਪਰਖ() -> ਪੂਰਨ੩੨ {
    ਰੱਖ ਨਤੀਜਾ = ਜੋੜ(20, 22);
    ਵਾਪਸ ਨਤੀਜਾ;
}
```

Nirmal is an experimental Gurmukhi-first compiler for x86-64 Linux. The old Rust stage0 driver, C seed/shims and Python compiler tools were deleted by owner order (draft PR, owner merges); the compiler is the pure Nirmal kit (compiler/selfhost/*.nirmal + compiler/native/*.nirmal), rebuilt from an existing kit with the driver `rebuild`/`bootstrap` commands, and gated by the driver `ci` command (no shell, Python, Rust or Clang in compiler/). A seed kit binary is NOT in this repo: keep one before merging. Remaining non-Nirmal code and breakage are listed in the NIR-CODE-02 progress entry for this change. Running the result requires no AI service, compiler, interpreter or network access. Hosted executables use the Linux system toolchain. The [kernel experiment](kernel/README.md) runs the Nirmal physical frame allocator, timer callback and [round-robin scheduler](kernel/SCHEDULER.md). Two independent [Nirmal run queues](kernel/queues.nirmal) also distribute preempted tasks between two logical CPUs. A separate [user-mode test](kernel/USERSPACE.md) runs two copies of a Nirmal executable and prints Gurmukhi text through a kernel call. C and assembly handle CPU state, the boot interface and syscall transitions.

Start with the [published seed](docs/SEED-RELEASE.md). The instructions below require a fresh output directory.

## Run the example

Use x86-64 Linux. From the repository root run the following in Bash.

```sh
manifest=compiler/selfhost/seed-manifest.txt
get() { sed -n "s/^$1=//p" "$manifest"; }
(
  set -eu
  mkdir seed
  curl --proto '=https' --proto-redir '=https' -fsSL "$(get asset_url)" -o seed/kit.tar.gz
  echo "$(get asset_sha256)  seed/kit.tar.gz" | sha256sum -c -
  tar -xzf seed/kit.tar.gz -C seed
  for t in nirmal-self nirmal-emitter nirmal-native nirmal-link; do
    echo "$(get "${t}_sha256")  seed/$t" | sha256sum -c -
  done
  # The pinned seed predates the ci command: build a current
  # gen1 kit with the seed tools exactly as the pure-kit CI
  # workflow bootstrap step does, then run the gate.
  echo "build gen1 per .github/workflows/pure-kit.yml, then:"
  echo "bootstrap/nirmal-self ci \"$PWD/seed\" \"$PWD/results\""
) || exit 1
N=$PWD/results/gen2/nirmal-self
source_file=compiler/tests/fixtures/sum42.nirmal
"$N" check "$source_file"
"$N" build "$source_file" --entry ਪਰਖ -o ./sum42
status=0
./sum42 || status=$?
echo "$status"
```

**ਜਵਾਬ 42 ਆਵੇਗਾ।** ਪ੍ਰੋਗਰਾਮ ਜਵਾਬ ਨੂੰ exit status ਵਜੋਂ ਮੋੜਦਾ ਹੈ। ਉੱਪਰਲੀ ਆਖ਼ਰੀ ਲਾਈਨ ਉਸ ਨੂੰ ਸਕਰੀਨ ਉੱਤੇ ਵਿਖਾਉਂਦੀ ਹੈ।

## Ask for a name in Punjabi

[ਸਲਾਮ](kernel/greet.nirmal) ਪੰਜਾਬੀ ਵਿੱਚ ਨਾਂ ਪੁੱਛਦਾ ਹੈ। ਨਾਂ ਲਿਖ ਕੇ Enter ਦਬਾਓ। ਜੇ ਸਿਰਫ਼ Enter ਦਬਾਓਗੇ ਤਾਂ ਇਹ ਤੁਹਾਨੂੰ ‘ਦੋਸਤ’ ਆਖੇਗਾ।

~~~sh
"$N" build kernel/greet.nirmal -o ./greet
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

## What works

| Command | Result |
| --- | --- |
| `android-tool DIR -o NEW_PACKER` | Build the [Nirmal ARM64 Android sample packer](mobile/android/native/README.md). |
| `fmt [--check] INPUT` | Print a formatted copy, or check one or more inputs. |
| `check INPUT...` | Run the native driver checks. |
| `emit-ir INPUT...` | Emit intermediate code. |
| `emit-obj INPUT... -o FILE` | Generate an object. |
| `build INPUT... -o FILE` | Link a Linux program. The default entry is `ਮੁੱਖ`. |

For `fmt --check`, exit 0 means unchanged, 1 means differences, 2 means
invalid arguments and 3 means empty, unreadable, invalid UTF-8 or over-budget input.
A single check is silent. Multiple checks print changed paths in argument order
and accept up to 16 MiB of source in total. Prefix names starting with `-` with `./`.
Review the preview before applying it. Never redirect stdout to the input path.
The formatter has conservative fallbacks above 65,536 lines or 8,192 tokens per line.
Use the staged rebuild above once with the published seed. Its old driver
does not know the two source files for the new driver. The resulting kit can
then run `"$N" bootstrap "$PWD/kit" "$PWD/compiler" "$PWD/next-kit"`.

Build outputs must be new files. Use `--entry NAME` to select another entry.
The retired stage0 LSP, package, lint, in-place formatting, Dreamer and Clang options
are outside this driver. Full checker parity is still unverified.

## Kernel development

[The frame allocator](kernel/frames.nirmal) uses zeroed, fixed-length storage. Its declarations require the explicit `--single-core` option. This option is available for all four commands. Callers must serialize access. Repeat `--export NAME=ALIAS` for separate callbacks with distinct names.

```sh
"$N" check kernel/frames.nirmal --single-core
"$N" emit-obj kernel/frames.nirmal --single-core --entry ਮੁੱਖ \
  --export ਪੇਸ਼=offer --export ਛੱਡ=release --export ਗਿਣਤੀ=count -o frames.o
nm -g frames.o
```

ਪਹਿਲੇ ੨ MiB ਬੂਟ ਅਤੇ ਕਰਨਲ ਲਈ ਰਾਖਵੇਂ ਹਨ। ਕੰਮ ਲਈ ਮੈਮਰੀ ੪ KiB ਦੇ ਪੰਨਿਆਂ ਵਿੱਚ ਮਿਲਦੀ ਹੈ। ਜਦੋਂ ਪੰਨਾ ਵਾਪਸ ਮਿਲਦਾ ਹੈ, ਕਰਨਲ ਉਸ ਨੂੰ ਅਗਲੀ ਵਾਰ ਦੇਣ ਤੋਂ ਪਹਿਲਾਂ ਸਾਫ਼ ਕਰਦਾ ਹੈ।

## Try the Punjabi console

From a complete CI artifact on Linux with QEMU installed,
run `results/gen2/nirmal-self kernel-terminal` after the kernel smoke
build below (default build directory `kernel/build`; pass the smoke
output directory if you built elsewhere). For a source build, first use the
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
bootstrap/nirmal-self ci "$PWD/seed" "$PWD/results"
results/gen2/nirmal-self library-test "$PWD/results/gen2"
results/gen2/nirmal-self trap-test "$PWD/results/gen2"
# Requires qemu-system-x86 and SeaBIOS; the driver builds and boots
# all 32 kernel payloads itself (no shell/Python/binutils kernel path)
"$PWD/results/gen2/nirmal-self" kernel-smoke "$PWD/results/gen2" "$PWD/results/kernel-native"
```

[Native CI](https://github.com/parmtech/Nirmal/actions/workflows/pure-kit.yml)
compares bootstrap generations and checks the library and fixture corpus.
Historical example expectations below do not establish full stage0 parity.

## Examples (ਮਿਸਾਲਾਂ)

| ਮਿਸਾਲ | ਕੀ ਸਿੱਖੋਗੇ | ਸਬੂਤ |
| --- | --- | --- |
| [sum42](compiler/tests/fixtures/sum42.nirmal) | ਕੰਮ, ਰੱਖ, ਵਾਪਸ | exit 42 |
| [loop15](compiler/tests/fixtures/loop15.nirmal) | ਬਦਲ, ਜਦਤੱਕ | exit 15 |
| [short-circuit](compiler/tests/fixtures/short-circuit.nirmal) | ਜੇ, ਨਹੀਂਤਾਂ, `&&` | exit 0/1/7 |
| [ਸਲਾਮ / greet](kernel/greet.nirmal) | ਲਿਖਤ, ਨਾਂ ਪੁੱਛਣਾ, ਛਾਪਣਾ | ਉੱਪਰ ਵਾਲਾ transcript |
| [borrow](compiler/tests/fixtures/borrow.nirmal) | &T / &ਬਦਲ T ਉਧਾਰ, ਮਾਲਕੀ | exit 42 |
| [struct](compiler/tests/fixtures/struct.nirmal) | ਬਣਤਰ, ਖੇਤਰ | manifest |
| [enum](compiler/tests/fixtures/enum.nirmal) | ਚੋਣ, ਮਿਲਾਨ (exhaustive) | manifest |
| [result](compiler/tests/fixtures/result.nirmal) | ਨਤੀਜਾ, ਚੋਣਵਾਂ, `?` | manifest |
| [module](compiler/tests/fixtures/module-main.nirmal) | ਮੋਡੀਊਲ, ਵਰਤ, ਜਨਤਕ | manifest |
| [float](compiler/tests/fixtures/float.nirmal) | ਦਸ਼ਮਲਵ, ਫਮਾ | manifest |

ਹੋਰ ਮਿਸਾਲਾਂ ਤੇ ਉਹਨਾਂ ਦੇ ਨਿਯਮ: [docs/examples/EXAMPLES-AND-RULES-v0.2.md](docs/examples/EXAMPLES-AND-RULES-v0.2.md)। ਸਾਰੇ ਚੱਲਣ ਵਾਲੇ cases: [manifest.tsv](compiler/tests/fixtures/manifest.tsv)।

## Project guide

- [STATUS.md](STATUS.md) — ਸੱਚ ਵਾਲੀ ਹਾਲਤ: ਬਣਿਆ / ਅਧੂਰਾ / ਸਿਰਫ਼ design
- [Tooling plan](docs/TOOLING.md) — formatter ਤੇ LSP ਦੀਆਂ ਹੱਦਾਂ
- [Diagnostics](docs/DIAGNOSTICS.md) — ਪੰਜਾਬੀ ਗ਼ਲਤੀ ਸੁਨੇਹੇ ਦਾ format/code plan
- [Performance teacher log](docs/PERFORMANCE.md) — best/low, strategy/algorithm experiments, number bina claim nahi
- [Research-apply log](docs/RESEARCH.md) — researched systems apply/test/document, quantum sach naal
- [CONTRIBUTING.md](CONTRIBUTING.md) — ਨਵੇਂ ਬੰਦੇ ਲਈ ਪਹਿਲੇ 30 minute, rules, PR checklist
- [Glossary](docs/GLOSSARY.md) — ਕਿਹੜਾ ਸ਼ਬਦ ਪੰਜਾਬੀ, ਕਿਹੜਾ technical, alias rule
- [Unique design](docs/UNIQUE-DESIGN.md) — Nirmal ki vakhra hai, kyon hai
- [Stable release faisla](docs/RELEASE.md) — release checklist, owner faisla tayyar

- [Implemented language reference](docs/PROTOTYPE.md) and [executable cases](compiler/tests/fixtures/manifest.tsv)
- [Conformance matrix](docs/CONFORMANCE.tsv) for the earlier RFCs
- [Kernel boot protocol, trap test and limitations](kernel/README.md)
- [Task switching, two-CPU jobs and benchmark method](kernel/SCHEDULER.md)
- [User processes, syscall ABI and Gurmukhi output](kernel/USERSPACE.md)
- [Design roadmap](docs/PROTOTYPE-ROADMAP-v0.8.md) and [longer-term design](docs/CORE-SPEC.md)

The older RFCs describe goals. Full ownership checking, a module system, device APIs, general-purpose virtual memory management, general SMP scheduling and preemptible user applications are still future work. The hosted comparison in `kernel/build/scheduler.csv` measures one scheduling workload. The kernel remains experimental.

<p align="center">
  <a href="assets/brand/"><img src="assets/brand/nirmal-wordmark.svg" width="144" alt="ਨਿਰਮਲ"></a>
</p>

[Apache License 2.0](LICENSE)
