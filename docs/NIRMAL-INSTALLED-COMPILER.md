# Nirmal-written compiler driver — first installed preview

Base 6c61de11cfe4910d1cb2df9d12559d3292139b45. Owner direction: complete the Nirmal-in-Nirmal compiler before dictionary expansion or kernel optimization. The existing selfhost emitter already reaches a three-stage IR fixed point, but previously the installed CLI was Rust and the Nirmal driver example only echoed argv.

This slice adds compiler/selfhost/compiler.nirmal: Nirmal policy for check, emit-ir, emit-obj, build, optimization levels, entry selection, explicit single-core and float flags. It is compiled using the stage3 emitter; the installed kit contains the Nirmal-written driver and emitter plus the hosted I/O object. No stage0 invocation is intended after bootstrap. LLVM/Clang remains the native backend. driver_posix.c is a private generic POSIX bridge (argv, subprocess, temporary files, reading, create-only publication), not a parser or compiler option policy. Its private hashed symbols are verified against emitted IR. The old argv example stays as a fixture.

Strict driver mode checks all concrete function bodies, including unreachable/private functions, and enforces the explicit single-core promise when storage exists in a nonthreaded module. At generic definition time it checks bare returns, returns in void functions, and standalone boolean, text, or character literals against a concrete scalar return type, including literals in parentheses. Full checking of template expressions and dependent types runs on each concrete instantiation. Library mode does not implicitly select main.

Strict mode also validates the parameter and return syntax of unused generic
functions before expansion. The signature check accepts pointer, reference,
qualified, generic and function pointer type syntax. It reports a byte
offset in the combined source. Once source declarations have been collected,
the driver also checks unqualified type names in those signatures against
generic parameters and declared types, including declarations that appear
after the signature. Qualified names and substitution-dependent rules still
go through the concrete instantiation checks.

Bootstrap links its stage 2 and 3 emitter executables with an LLVM loop
unroll threshold of 100. The measured Clang 18 and 19 packages retain the
same fixed-point IR. This setting applies to building the shipped emitter.
Programs built by the installed driver keep their selected optimization level.

The installed Linux x86-64 driver accepts the experimental `--compact-x86`
flag for IR, object, and executable builds. It lowers a public i32 function
whose complete body adds or subtracts a positive integer literal from its
single i32 parameter, or adds or subtracts its two i32 parameters in declaration
order. The normal checker still validates the function, and the generated
assembly traps on signed overflow. Clang assembles and links the result through
the existing driver. For functions referenced in the same compilation, LLVM
can inline the checked definition while the assembly supplies the public entry
in the object. Other function bodies use the ordinary LLVM path. The default
build remains available without the flag.

Compact lowering also handles a straight-line leaf that copies its i32
parameter to a local variable, updates that local with positive literals in
one direction, and returns it. The sum of the magnitudes must fit positive
i32. Every intermediate value lies between the argument and the final value,
so one checked update preserves all overflow cases. A chain that changes
direction or contains other work continues through LLVM.

An unreferenced compact leaf with a body consisting of exactly the
five tokens of a two-operand return can be checked directly by its
validated signature and exact token pattern. The checked assembly is
then emitted without generating a validation-only LLVM body.
Referenced leaves and other function shapes still use the ordinary
checker and LLVM emission. Functions without a loop keep their tokens
for leaf recognition and skip the loop-only binding and write analysis.

Compact object and executable builds filter unreferenced validation-only
IR within the packaged emitter's output buffer. The emitter still checks
each complete body. Public assembly entries and IR used for local inlining
reach LLVM, and emit-ir still provides the full checked IR. An emitter rebuilt
against the ordinary application runtime may include marked definitions in
its output. The marker strings are LLVM comments, so that full IR remains
valid. Application builds use the ordinary runtime.

The installed driver reports emitter rejections on stderr. Generic definition return diagnostics point to the return keyword in the combined source before expansion. Other function-body diagnostics include an approximate byte offset after generic expansion. Original-file line and column mapping remains future work. A failure or invalid ELF is never published. The hosted stdout flush must not report successful exit after failed writes. Output currently requires a new path. The `emit-ir` and `emit-obj` commands accept repeatable `--export NAME=ALIAS` for one-argument `ਪੂਰਨ੩੨ → ਪੂਰਨ੩੨` callbacks. The driver rejects invalid aliases, duplicate targets and incompatible signatures before publishing output. Overwrite, arbitrary extra link arguments (explicit `--link-object FILE.o` is supported, see below), non-x86 targets and full stage0 CLI/diagnostic parity remain unimplemented. For a declared external function, `--extern-symbol NAME=SYMBOL` binds its Nirmal name to an exact linker symbol. Duplicate bindings, defined functions, non-identifier aliases, and compiler-owned symbols are rejected. The signature of an external function must match the library ABI. `emit-ir`, `emit-obj` and `build` accept the option. The direct emitter retains its existing output convention for bootstrap and differential coverage. LLVM validation is not proof that all type, ownership or language rules are complete.

Under `--single-core`, the installed emitter can prove a bounded i32 array reduction in a single leaf entry function. It verifies that the array prefix is initialized with nonnegative residues, the reduction reads only the initialized prefix, the loop bounds are constant, and the body contains no intervening writes or calls. If the upper bound on every prefix sum fits i32 and stays below or equal to the conditional modulo threshold when one is present, it emits a non-overflowing add and a constant false branch. The bounds checks and ordinary parser and type checks still run. Other shapes retain the ordinary checked path.

The scalar loop proof also handles accumulation of `counter % divisor` for a positive literal divisor and a proven nonnegative, increasing counter. It bounds each remainder and every prefix sum before removing an accumulator overflow check. Strict mode can replace the loop with its exact final local values when the function starts with two literal-initialized i32 locals and the loop contains only the accumulator update and the counter increment. The emitter sums complete remainder periods and the partial periods at compile time. It still parses and checks the original body.

CI: exact-head debug/release/native/QEMU, existing differential suite and bootstrap fixed point, then stage3 compiles compiler.nirmal. An isolated installed kit must check source, emit IR/object, build/run, reject invalid and unused invalid functions, enforce storage flag, refuse overwrite, handle path characters literally and rebuild the emitter. The kit is experimental, not a production release. No claim of 100% self-hosting until remaining parity, runtime and driver issues are proven. The hosted shim and LLVM/Clang are explicit dependencies.

## Native backend preview

`nirmal-self build INPUT --native -o NEW_FILE` sends the checked emitter IR
to a Nirmal-written x86-64 backend. It writes a freestanding position-independent
Linux executable when the entry uses i32 returns, local
i32 loads and stores, and supported integer operations. Signed i32 addition,
subtraction and multiplication support two runtime operands and branch to
the shared trap on overflow. Signed division and
remainder trap on a zero divisor and on the signed minimum divided by −1.
A single `ਜੇ`/`ਨਹੀਂਤਾਂ` can return from either arm or rejoin at a shared
continuation. At the join, a local is readable only if all incoming paths
initialized it. A single `ਜਦਤੱਕ` loop with a straight-line body also works. Nested
short-circuit `&&` and `||` expressions can merge the bypass value and the
value of their evaluated right operand, including in a loop condition.
The right operand can contain checked arithmetic. Its temporary values
remain local to that operand.
The loop exit uses the condition's state, so a store inside the body alone
cannot make a local readable on the zero-iteration path. Overflow guards
can appear before, within, or after these structures. A loop can also start
on the remaining path after the other branch returns. A resolved
conditional or completed loop can be followed by another conditional
with a separate initialization state. Consecutive one-arm conditionals
retain their updates to preexisting locals and hide arm-only values. A
nested conditional can share its parent's continuation. Only values
available on every reaching path are visible at that continuation. Inside the loop, a
conditional with one or two arms can rejoin the next iteration without
publishing values defined only in one arm. An arm can return directly
from the function, with the remaining arm continuing. Nested conditional
arms can return through the function's shared epilogue. Loop exits
that leave the function running through an arbitrary jump remain outside
this subset. Signed i64 locals and values support checked addition,
subtraction and multiplication, bitwise AND/OR/XOR, comparisons, and checked
narrowing to i32. Both integer widths support left and right shifts, with
out-of-range counts trapping before the machine shift. Signed division and
remainder support both widths. A zero divisor or signed overflow traps
before the machine divide. Internal calls support up to nine logical
parameters, including integers, Booleans, text and pointers. This
includes forward and recursive calls.
The backend verifies parameter and result types before publishing the ELF. The process entry and
the existing callback export syntax still use i32 results. Direct executable
output requires every call target to be defined within its input.

Native code also supports byte length and byte indexing of text literals
and single-assignment locals initialized from literals. Text bytes live in
a separate read-only, non-executable ELF segment or in relocatable
`.rodata`. Dynamic byte indices preserve the language's `-1` result for
out-of-range indices, including empty text. Passing or returning
text values uses an internal pointer-and-length pair. Each pair occupies
two argument registers or two stack words and returns in RAX/RDX. Public
exports with text arguments remain outside this subset. Native text
slicing checks that start and end fall on
UTF-8 boundaries. Invalid or empty slices return empty text. Native
ordering compares unsigned bytes up to the common length, then compares
the lengths if those bytes are equal.

Module-level i1, i8, i32 and i64 storage declared with `--single-core` supports
loads and stores at constant and dynamic indices. An in-range constant
index folds to a RIP-relative memory operand. Dynamic indices are checked
before the backend forms the address. A separate
read/write, non-executable segment supplies the zero-initialized storage
without adding its bytes to the executable. Relocatable output represents
the same storage in `.bss`, with section-relative `R_X86_64_PC32`
relocations for the Nirmal linker. Each i1 element occupies one byte. Boolean
locals, logical operations and equality comparisons use normalized i1
values. Unsigned byte storage has separate type checks from Boolean
storage. Checked narrowing traps outside 0–255, and widening
zero-extends the byte. This feature covers private storage and
does not add a general pointer ABI or local array literals.

`nirmal-self emit-obj SOURCE --native --export FUNCTION=ALIAS -o LIB.o`
emits an x86-64 ELF relocatable object directly. This mode exports internal
functions. Each export uses the
existing one-argument signed i32 callback ABI and appears as
`nirmal_export_ALIAS` in the symbol table. Internal calls are resolved
within `.text`. A referenced external function with an i32 or i64 result
and up to six i32 or i64 parameters receives an undefined ELF symbol and an
`R_X86_64_PLT32` relocation for each call. For example,
`--extern-symbol callback=nirmal_export_ALIASED_PROVIDER` imports an export
from another object. The system linker resolves the reference when given
both objects. Native objects also support declared pointer and void calls.
A pointer occupies one general-purpose register and has its own checked
signature type, including in internal calls. This subset includes pointer
locals, null, and pointer equality and inequality. Memory access through
a general native pointer is a separate feature. The output carries a non-executable GNU stack note.

`nirmal-self emit-obj PROGRAM --native --entry ਮੁੱਖ -o START.o`
exports a freestanding Linux `_start`. It enters the selected zero-argument
i32 function with an aligned stack and uses its result for the Linux exit
syscall. It can call separately built native objects and can include
`--export` callbacks in the same object. For example, the system linker can
link `ld -pie --no-dynamic-linker -e _start START.o LIB.o -o PROGRAM`
without C startup or libc. Argument and environment access require runtime
support beyond this entry mode.

`nirmal-self link START.o LIB.o -o PROGRAM` uses the Nirmal-written linker.
It accepts the native emitter's ELF64 object layout with RX `.text`, global
function symbols, a GNU non-executable stack note, and optional
`R_X86_64_PLT32` call relocations. It resolves calls across the input objects
and writes a static position-independent executable, with no interpreter or
dynamic relocations. It rejects malformed tables, duplicate definitions,
unresolved calls, and a missing `_start` before publishing output. Generic
ELF objects, archives, dynamic linking and additional sections and relocation
types are outside this preview. The linker also accepts the LLVM object
layout used to build itself and the native backend, including `.rodata`,
four- and sixteen-byte mergeable constants, zero-fill `.bss`,
local and section symbols, and `R_X86_64_PC32` relocations in text and
read-only data. The resulting
ELF assigns RX, R, and RW mappings to code, constants, and zero-fill storage.
The installed linker uses Linux system calls
for binary input and output. Its startup, syscall and zero-fill object is
generated by the Nirmal backend. At runtime the linker and its output have
no libc or dynamic-loader dependency.

The installed linker is linked by a Nirmal-written seed linker. A build
without a seed uses the system linker once to create a temporary seed.
To build the linker from an existing trusted installation, set
`NIRMAL_NATIVE_LINKER` to its `nirmal-link` executable when running
`build-self-driver.sh`. Set `NIRMAL_NATIVE_BACKEND` to its matching
`nirmal-native` to generate the two freestanding runtime objects. Without
a native backend seed, the build uses a temporary hosted generator for
those objects. LLVM still generates the machine-code objects for the backend
and linker sources. The installed compiler driver and other kit components
retain their existing build dependencies.

The object probe compiled a one-argument `(x & 255) + 2` callback. Clang
linked each object to the same separately compiled consumer. All executables
returned 42. The build column measures object emission only and the run column
includes process startup. Each number is the median of seven object builds
or 41 runs. The LLVM, GCC, Clang, and Rust builds used level-two optimization;
Zig used `ReleaseSafe -fstrip`.

| Tool | Object build (ms) | Linked run (ms) | Object (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 3.582 | 0.750 | 736 |
| Nirmal LLVM | 32.690 | 0.738 | 616 |
| GCC 14.2 | 20.476 | 0.777 | 1,096 |
| Clang 18.1.8 | 36.317 | 0.754 | 1,016 |
| Rust 1.88 | 29.821 | 0.769 | 752 |
| Zig 0.15.2 | 219.834 | 0.742 | 896 |

The syscall-based native backend reran the same callback probe with the
previous hosted backend and the same peer flags and sample counts. Both
Nirmal backends emitted identical 736-byte objects. The installed native
backend was 46,816 bytes, compared with 70,184 bytes for the hosted backend.

| Tool | Object build (ms) | Linked run (ms) | Object (B) |
| --- | ---: | ---: | ---: |
| Nirmal native, system calls | 2.848 | 0.746 | 736 |
| Nirmal native, prior hosted backend | 3.588 | 0.758 | 736 |
| Nirmal LLVM | 31.769 | 0.752 | 616 |
| GCC 14.2 | 22.888 | 0.707 | 1,096 |
| Clang 18.1.8 | 32.922 | 0.723 | 1,016 |
| Rust 1.88 | 30.001 | 0.796 | 752 |
| Zig 0.15.2 | 239.688 | 0.746 | 896 |

The relocation probe compiled a callback that called a separately built
Nirmal provider. Clang linked every variant to the same provider and C
consumer. All returned 41. The tool modes and sample counts match the
object probe above.

| Tool | Object build (ms) | Linked run (ms) | Object (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 4.115 | 0.856 | 832 |
| Nirmal LLVM | 34.915 | 0.832 | 768 |
| GCC 14.2 | 22.555 | 0.939 | 1,256 |
| Clang 18.1.8 | 34.873 | 0.894 | 1,160 |
| Rust 1.88 | 38.442 | 0.874 | 896 |
| Zig 0.15.2 | 85.703 | 0.856 | 1,048 |

The entry probe statically linked each implementation against the same
separately compiled native provider with GNU ld. Every executable returned
42 without a dynamic loader. The other backends shared one prebuilt startup
stub, included in the entry-object size. The native object contains its own
startup. Object times exclude the shared stub build and the link.
The sample counts match the object probe above.

| Tool | Object build (ms) | Linked run (ms) | Entry objects (B) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 5.714 | 0.270 | 752 | 4,856 |
| Nirmal LLVM | 41.336 | 0.277 | 1,552 | 9,048 |
| GCC 14.2 | 24.299 | 0.295 | 1,864 | 9,040 |
| Clang 18.1.8 | 43.416 | 0.247 | 1,776 | 9,096 |
| Rust 1.88 | 32.713 | 0.275 | 1,504 | 9,160 |
| Zig 0.15.2 | 74.069 | 0.300 | 1,656 | 8,936 |

The linker probe gave every linker the same two native objects from the
entry test. The output was a stripped static PIE with no program interpreter
and returned 42 in every run. Link and runtime columns show medians of 21
links and 41 runs, respectively. The runtime is mostly process startup.

| Linker | Link (ms) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal | 2.263 | 0.235 | 384 |
| GNU ld 2.44 | 2.840 | 0.254 | 12,864 |
| LLD 18.1.8 | 18.884 | 0.270 | 1,632 |
| Rust LLD 20.1.5 | 7.406 | 0.275 | 1,696 |

After switching the installed linker to direct system calls, a matched
rerun of the same probe produced byte-identical output with the old and new
Nirmal linkers. The other linkers used the same flags as above.

| Linker | Link (ms) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal, system calls | 1.393 | 0.223 | 384 |
| Nirmal, prior libc I/O | 1.976 | 0.203 | 384 |
| GNU ld 2.44 | 2.729 | 0.232 | 12,864 |
| LLD 18.1.8 | 14.972 | 0.239 | 1,632 |
| Rust LLD 20.1.5 | 7.002 | 0.217 | 1,696 |

The self-link probe gave every linker the same LLVM-compiled implementation
object and Nirmal-generated startup object. Each resulting linker then
linked the same native entry and library objects and produced identical
384-byte executables. The build and run columns show medians of 21 links and
41 runs. The run column measures using the built linker on that two-object
input.

| Linker used for build | Build link (ms) | Resulting linker run (ms) | Resulting linker (B) |
| --- | ---: | ---: | ---: |
| Nirmal | 1.729 | 0.294 | 28,767 |
| GNU ld 2.44 | 3.029 | 0.326 | 37,584 |
| LLD 18.1.8 | 15.271 | 0.324 | 29,272 |
| Rust LLD 20.1.5 | 6.731 | 0.304 | 29,336 |
The preview does not accept optimization or Clang flags.

The native backend executable is built from an LLVM object using Nirmal's
linker. It reads IR and writes binaries through Linux system calls and has
no libc or dynamic-loader dependency at runtime. When the installed kit builds a supported
program using `--native`, it launches its Nirmal emitter and its Nirmal backend.
The output ELF is generated directly, including its program headers and
machine code. Driver tests build programs through LLVM and the native backend,
compare their exit status and overflow traps, verify the executable permissions, and
exercise a native build with an empty PATH.

One Linux x86-64 process-startup probe used signed `-85 / -2` with the
operands stored in local variables. All six executables returned 42. The
median covers seven builds and 41 runs per tool, with the tools interleaved
in each round. GCC and Clang used `-O2 -s`, Rust used `opt-level=2` and
stripped symbols, Zig used `ReleaseSafe -fstrip`, and the Nirmal LLVM path
used `-O2`. Optimizing backends can fold this division to a constant, so
the run times primarily measure process startup and output layout.

| Tool | Build (ms) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 3.985 | 0.281 | 460 |
| Nirmal LLVM | 76.740 | 0.854 | 22,520 |
| GCC 14.2 | 38.805 | 0.823 | 14,384 |
| Clang 18.1.8 | 82.252 | 0.751 | 14,472 |
| Rust 1.88 | 115.429 | 1.072 | 344,816 |
| Zig 0.15.2 | 523.100 | 0.306 | 29,288 |

A second probe used checked multiplication, addition, and subtraction with
locals `x = -6` and `y = -7` and returned `x * y + x - y`. Each executable
returned 43. The same modes and sample counts give the following medians.
As in the division probe, the locals are compile-time constants and the
run times mostly measure process startup.

| Tool | Build (ms) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 4.411 | 0.268 | 559 |
| Nirmal LLVM | 121.830 | 0.881 | 22,520 |
| GCC 14.2 | 50.256 | 0.758 | 14,384 |
| Clang 18.1.8 | 92.313 | 0.789 | 14,472 |
| Rust 1.88 | 139.629 | 1.096 | 344,816 |
| Zig 0.15.2 | 602.871 | 0.280 | 29,288 |

The terminal-branch probe used `x = 20` and `y = 22`, adding them when
`x < y` and subtracting otherwise. Each executable returned 42. The same
tool modes and sample counts apply. These measurements again primarily
capture process startup because the optimizing backends can fold the branch.

| Tool | Build (ms) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 3.722 | 0.295 | 539 |
| Nirmal LLVM | 80.617 | 0.932 | 22,520 |
| GCC 14.2 | 38.088 | 0.845 | 14,384 |
| Clang 18.1.8 | 80.234 | 0.837 | 14,472 |
| Rust 1.88 | 107.349 | 1.087 | 344,816 |
| Zig 0.15.2 | 514.272 | 0.311 | 29,288 |

The shared-continuation probe used the same two values and arithmetic as
the terminal probe. Both arms assigned a common local and the continuation
returned that local. The tool modes and sample counts stayed the same, and
every executable returned 42.

| Tool | Build (ms) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 4.062 | 0.269 | 580 |
| Nirmal LLVM | 87.439 | 0.866 | 22,520 |
| GCC 14.2 | 36.345 | 0.885 | 14,384 |
| Clang 18.1.8 | 82.677 | 0.888 | 14,472 |
| Rust 1.88 | 92.000 | 1.256 | 344,816 |
| Zig 0.15.2 | 619.204 | 0.294 | 29,288 |

The loop probe evaluated `acc = ((acc ^ i) & 16383) * 3` for one million
iterations starting with `acc = 0`. Every executable returned the same low
byte, 0. The bound keeps the arithmetic in i32 for every tool. The same
sample counts and build modes apply, with Rust overflow checking enabled.
The native path emits short-lived values to stack slots and is slower than
the optimizing backends on this loop.

| Tool | Build (ms) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 4.122 | 4.924 | 575 |
| Nirmal LLVM | 99.107 | 1.866 | 22,520 |
| GCC 14.2 | 43.313 | 1.971 | 14,384 |
| Clang 18.1.8 | 89.878 | 1.863 | 14,472 |
| Rust 1.88 | 119.077 | 2.031 | 344,816 |
| Zig 0.15.2 | 632.898 | 1.413 | 29,672 |

The call probe moved the same loop recurrence into a two-argument internal
function. All outputs again returned 0. The modes and sample counts were
the same as for the loop probe. The native backend emitted an actual call
each iteration, while the optimizing compilers could inline the function.

| Tool | Build (ms) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 3.423 | 7.230 | 708 |
| Nirmal LLVM | 87.295 | 1.577 | 22,520 |
| GCC 14.2 | 40.100 | 1.797 | 14,384 |
| Clang 18.1.8 | 71.552 | 1.540 | 14,472 |
| Rust 1.88 | 120.566 | 1.778 | 344,816 |
| Zig 0.15.2 | 499.414 | 1.292 | 29,672 |

The wide-integer probe made 100,001 calls to an i64 function inside a loop.
Every executable returned 160. Build and run times are medians of seven
builds and 41 runs. Peak build RSS is the median per-build high-water mark
reported by Linux `wait4` from a small standalone harness. The optimized
backends could inline the function.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.715 | 1,052 | 0.953 | 978 |
| Nirmal LLVM | 80.474 | 82,852 | 0.855 | 22,520 |
| GCC 14.2 | 46.370 | 14,976 | 0.832 | 14,384 |
| Clang 18.1.8 | 77.383 | 93,104 | 0.758 | 14,472 |
| Rust 1.88 | 102.525 | 94,184 | 0.995 | 344,816 |
| Zig 0.15.2 | 472.223 | 103,724 | 0.263 | 30,088 |

A small storage probe wrote and read one dynamically indexed i32 element
and returned 42. GCC, Clang, Rust and Zig used their standard optimized
builds with equivalent volatile storage accesses. Build and run times are
medians of seven builds and 41 runs. Peak build RSS uses the same `wait4`
measurement. These short run times mostly measure process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 3.241 | 1,052 | 0.239 | 550 |
| Nirmal LLVM | 76.182 | 81,352 | 0.855 | 22,520 |
| GCC 14.2 | 34.724 | 12,800 | 0.742 | 14,384 |
| Clang 18.1.8 | 65.461 | 89,836 | 0.756 | 14,472 |
| Rust 1.88 | 89.749 | 93,700 | 0.969 | 344,816 |
| Zig 0.15.2 | 106.345 | 97,108 | 0.228 | 4,856 |

A separate loop accumulated into a fixed storage element one million times.
All outputs returned 128. The native fast path folds the in-range constant
index into the memory access. The peer builds used volatile accesses to
preserve the loop. Measurements use the same seven builds and 41 runs.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native storage baseline | 2.360 | 1,052 | 4.212 | 649 |
| Nirmal native folded storage address | 2.528 | 1,052 | 3.870 | 562 |
| Nirmal LLVM | 72.964 | 83,068 | 1.061 | 22,544 |
| GCC 14.2 | 30.620 | 14,592 | 0.986 | 14,384 |
| Clang 18.1.8 | 58.504 | 92,180 | 1.018 | 14,472 |
| Rust 1.88 | 92.069 | 97,720 | 1.238 | 344,816 |
| Zig 0.15.2 | 94.489 | 97,104 | 0.533 | 4,856 |

The next run used compact stack addressing and shared the existing stack
slots for the fields of checked arithmetic results. The compiler still
checks the same overflow flags. The source and measurement procedure were
the same as in the one-million-update loop above.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native folded storage address | 3.062 | 1,052 | 4.282 | 562 |
| Nirmal native compact stack accesses | 2.448 | 1,052 | 3.688 | 462 |
| Nirmal LLVM | 75.810 | 82,800 | 1.244 | 22,544 |
| GCC 14.2 | 36.686 | 14,592 | 1.105 | 14,384 |
| Clang 18.1.8 | 67.638 | 92,036 | 1.139 | 14,472 |
| Rust 1.88 | 129.778 | 99,416 | 1.411 | 344,816 |
| Zig 0.15.2 | 118.233 | 97,060 | 0.593 | 4,856 |

An alternating 101-run check measured the same loop at 3.961 ms before
and 3.369 ms after the stack change. The earlier wide-integer call probe
also improved from 0.985 ms to 0.924 ms, with its executable shrinking from
978 to 759 bytes. All those runs returned their expected exit status.

A Boolean probe read a zero-initialized element, negated it, stored it at a
checked index and returned 42 after reloading it. The standard peer
builds used equivalent volatile memory operations, with the target index
known at compile time. Build and run measurements use seven builds and
41 runs. The short run includes process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 3.381 | 1,052 | 0.245 | 558 |
| Nirmal LLVM | 85.170 | 81,508 | 0.856 | 22,520 |
| GCC 14.2 | 38.368 | 13,952 | 0.743 | 14,384 |
| Clang 18.1.8 | 70.818 | 91,120 | 0.762 | 14,472 |
| Rust 1.88 | 108.902 | 93,280 | 0.994 | 344,816 |
| Zig 0.15.2 | 127.852 | 97,088 | 0.285 | 4,856 |

A mixed-call probe passed six i32, i64 and i1 arguments to a Boolean
function, then passed its result to a void function that stored the value.
Every build returned 42. The optimized peer compilers were free to inline
calls and fold constant arguments. Build and run times are medians of
seven builds and 41 runs, including process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.719 | 1,052 | 0.213 | 831 |
| Nirmal LLVM | 73.903 | 81,696 | 0.781 | 22,520 |
| GCC 14.2 | 35.444 | 14,336 | 0.716 | 14,384 |
| Clang 18.1.8 | 72.271 | 92,248 | 0.681 | 14,472 |
| Rust 1.88 | 101.507 | 91,020 | 0.914 | 344,816 |
| Zig 0.15.2 | 118.301 | 97,108 | 0.255 | 4,856 |

The UTF-8 probe read the first byte of a Gurmukhi literal and added its
byte length. Every program returned 243. Build and run times are medians
of seven builds and 41 runs. The native executable includes page padding
for the read-only text segment. The short run includes process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.311 | 1,052 | 0.214 | 4,115 |
| Nirmal LLVM | 65.973 | 81,288 | 0.772 | 22,520 |
| GCC 14.2 | 29.325 | 13,312 | 0.659 | 14,384 |
| Clang 18.1.8 | 62.754 | 90,356 | 0.671 | 14,472 |
| Rust 1.88 | 82.796 | 94,124 | 0.882 | 344,816 |
| Zig 0.15.2 | 99.556 | 96,944 | 0.215 | 4,856 |

A text-call probe returned a Gurmukhi literal through one function, passed it
into another, then added its byte length and a UTF-8 continuation byte.
All binaries returned 186. The peer compilers were free to inline and fold
the calls. Build and run times are medians of seven builds and 41 runs. Run
time includes process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.461 | 1,052 | 0.241 | 4,117 |
| Nirmal LLVM | 72.951 | 81,856 | 0.891 | 22,520 |
| GCC 14.2 | 31.283 | 14,080 | 0.757 | 14,384 |
| Clang 18.1.8 | 68.011 | 92,060 | 0.774 | 14,472 |
| Rust 1.88 | 107.776 | 96,100 | 1.038 | 344,816 |
| Zig 0.15.2 | 107.041 | 97,068 | 0.248 | 4,928 |

A text slice and order probe compared a six-byte Gurmukhi prefix with
another word. Every build returned 42. Peers could fold the constant
operands. The seven builds and 41 runs use the same measurement procedure.
The short run includes startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.385 | 1,052 | 0.264 | 4,123 |
| Nirmal LLVM | 77.829 | 81,972 | 0.860 | 22,520 |
| GCC 14.2 | 39.750 | 13,056 | 0.746 | 14,384 |
| Clang 18.1.8 | 90.653 | 90,472 | 0.725 | 14,472 |
| Rust 1.88 | 110.230 | 94,604 | 0.951 | 344,816 |
| Zig 0.15.2 | 109.597 | 97,020 | 0.228 | 4,856 |

The short-circuit scan traversed the bytes in a Gurmukhi string up to an
ASCII delimiter. Each executable returned 18. The seven builds and 41
runs use the same measurement procedure. The peer programs preserved
their byte reads as volatile. The short run includes process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.211 | 1,052 | 0.254 | 4,115 |
| Nirmal LLVM | 69.585 | 82,060 | 0.780 | 22,520 |
| GCC 14.2 | 34.484 | 14,464 | 0.663 | 14,384 |
| Clang 18.1.8 | 66.178 | 92,384 | 0.683 | 14,472 |
| Rust 1.88 | 110.762 | 94,688 | 0.936 | 344,816 |
| Zig 0.15.2 | 107.588 | 97,064 | 0.223 | 4,928 |

The unsigned-byte probe allocated a 65,536-element zero-filled byte array,
performed checked narrowing and widening, and returned 42. Peer compilers
kept equivalent byte reads and writes volatile. Build and run times are
medians of seven builds and 41 runs, including process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 3.299 | 1,052 | 0.219 | 1,389 |
| Nirmal LLVM | 66.549 | 81,040 | 0.762 | 22,520 |
| GCC 14.2 | 33.793 | 14,080 | 0.697 | 14,384 |
| Clang 18.1.8 | 58.035 | 90,912 | 0.677 | 14,472 |
| Rust 1.88 | 81.260 | 93,960 | 0.940 | 344,816 |
| Zig 0.15.2 | 103.963 | 96,968 | 0.264 | 4,856 |

The pointer ABI probe called a compiled provider to obtain a mutable byte
pointer, passed it through an internal function, checked for null, and
called the provider to set and read the byte. All binaries returned 42.
The provider object was built once and shared across the comparisons.
Build times include building the caller and linking the provider. Run
times include startup. These are medians of seven builds and 41 runs.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 6.225 | 1,052 | 0.231 | 532 |
| Nirmal LLVM | 75.411 | 82,868 | 0.764 | 22,688 |
| GCC 14.2 | 38.021 | 13,696 | 0.692 | 14,384 |
| Clang 18.1.8 | 66.550 | 91,668 | 0.705 | 14,472 |
| Rust 1.88 | 96.578 | 87,240 | 0.994 | 344,816 |
| Zig 0.15.2 | 107.957 | 96,988 | 0.244 | 4,856 |

The early-return loop probe emitted four low bytes of a 64-bit input
and returned 42. The peer builds retained equivalent volatile stores
and loads. These are medians of seven builds and 41 runs. Run time
includes process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.539 | 1,052 | 0.245 | 1,190 |
| Nirmal LLVM | 68.772 | 81,692 | 0.767 | 22,520 |
| GCC 14.2 | 35.936 | 14,336 | 0.706 | 14,384 |
| Clang 18.1.8 | 67.022 | 91,872 | 0.720 | 14,472 |
| Rust 1.88 | 105.344 | 98,828 | 1.002 | 344,816 |
| Zig 0.15.2 | 110.624 | 97,080 | 0.246 | 4,856 |

A 100,000-iteration conditional-loop probe added to one array element
during 33,333 iterations and returned 159. Peer builds used equivalent
volatile storage. These are medians of seven builds and 41 runs, with
process startup included.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.906 | 1,052 | 0.606 | 618 |
| Nirmal LLVM | 83.017 | 82,916 | 0.827 | 22,544 |
| GCC 14.2 | 39.672 | 14,592 | 0.765 | 14,384 |
| Clang 18.1.8 | 63.023 | 92,764 | 0.755 | 14,472 |
| Rust 1.88 | 106.216 | 98,492 | 0.973 | 344,816 |
| Zig 0.15.2 | 117.733 | 97,012 | 0.261 | 4,856 |

The two-arm loop probe ran 100,000 iterations, adding three or five
according to the loop index. All builds returned 182. The peer programs
used equivalent volatile storage. These medians use seven builds and
41 runs with process startup included.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.433 | 1,052 | 0.703 | 697 |
| Nirmal LLVM | 75.830 | 82,832 | 0.840 | 22,544 |
| GCC 14.2 | 33.332 | 14,592 | 0.702 | 14,384 |
| Clang 18.1.8 | 64.545 | 92,612 | 0.730 | 14,472 |
| Rust 1.88 | 90.544 | 95,344 | 1.010 | 344,816 |
| Zig 0.15.2 | 108.779 | 97,128 | 0.340 | 4,856 |

The sequential-return probe checked a short text token with three
successive conditions and returned 42. Peer builds retained volatile
byte reads. Times are medians of seven builds and 41 runs. The short
run includes process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 3.018 | 1,052 | 0.278 | 4,099 |
| Nirmal LLVM | 71.191 | 81,500 | 0.899 | 22,520 |
| GCC 14.2 | 35.583 | 14,208 | 0.727 | 14,384 |
| Clang 18.1.8 | 67.044 | 92,232 | 0.732 | 14,472 |
| Rust 1.88 | 108.580 | 94,516 | 0.976 | 344,816 |
| Zig 0.15.2 | 107.927 | 97,072 | 0.248 | 4,928 |

The one-arm branch probe used a sequence drawn from the backend's
stack-slot allocator and returned 42. The peer programs retained
equivalent volatile accesses. These are medians of seven builds and 41
runs. The short run includes process startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.791 | 1,052 | 0.244 | 929 |
| Nirmal LLVM | 75.934 | 81,668 | 0.823 | 22,520 |
| GCC 14.2 | 32.434 | 13,824 | 0.784 | 14,384 |
| Clang 18.1.8 | 64.443 | 91,068 | 0.733 | 14,472 |
| Rust 1.88 | 108.522 | 94,380 | 1.038 | 344,816 |
| Zig 0.15.2 | 121.531 | 97,080 | 0.242 | 4,856 |

The nested-return probe chose among six returns and produced 42 in the
timed case. The peer builds could fold the constant call. Build and run
times are medians of seven builds and 41 runs, with process startup
included.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.576 | 1,052 | 0.266 | 543 |
| Nirmal LLVM | 66.925 | 81,200 | 0.763 | 22,520 |
| GCC 14.2 | 31.406 | 13,056 | 0.747 | 14,384 |
| Clang 18.1.8 | 62.689 | 89,360 | 0.713 | 14,472 |
| Rust 1.88 | 86.199 | 83,664 | 0.900 | 344,816 |
| Zig 0.15.2 | 91.383 | 97,184 | 0.254 | 4,856 |

The nested-join probe selected a value through two conditionals with
shared continuations and returned 42. The peer programs used equivalent
volatile storage. These are medians of seven builds and 41 runs,
including startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 3.134 | 1,052 | 0.247 | 1,229 |
| Nirmal LLVM | 71.701 | 81,584 | 0.898 | 22,520 |
| GCC 14.2 | 37.443 | 13,696 | 0.792 | 14,384 |
| Clang 18.1.8 | 69.268 | 90,876 | 0.778 | 14,472 |
| Rust 1.88 | 103.149 | 93,848 | 1.105 | 344,816 |
| Zig 0.15.2 | 132.734 | 96,952 | 0.263 | 4,856 |

The native emitter now holds up to 256 KiB of machine code per object,
matching the native linker's text-section limit. The code buffer stores
one byte per instruction byte. An over-limit input produces no partial
object. Native branches also preserve the live continuation when a
nested true path returns early and the false path rejoins its enclosing
branch. The installed tests cover all three resulting paths.

A chain of 640 functions returned 42 and produced a 22,423-byte native
text section, beyond the previous 16 KiB limit. An existing small
nested-join probe still produced a byte-identical object. The table uses
median timings from seven builds and 41 runs, including process startup.
Peak build RSS is the median of the per-build peaks. Optimizing peers
could fold the call chain, so the executable sizes and run times reflect
each tool's chosen output for the same source behavior.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 6.601 | 1,308 | 0.310 | 22,599 |
| Nirmal LLVM | 168.500 | 86,244 | 0.959 | 22,520 |
| GCC 14.2 | 78.559 | 18,176 | 0.929 | 14,384 |
| Clang 18.1.8 | 169.024 | 93,836 | 0.910 | 14,472 |
| Rust 1.88 | 221.866 | 111,648 | 1.105 | 344,816 |
| Zig 0.15.2 | 227.343 | 98,436 | 0.297 | 4,856 |

The native backend now maps module-wide temporary names, local addresses,
and labels to separate per-function tables. Each table can hold 1,024
distinct names. Numerically large names and hash collisions are accepted
within those bounds. The installed tests rename all three kinds of
identifiers to colliding values above the old limit and compare the
resulting object byte for byte. An identifier that overflows signed
32-bit parsing is rejected without an object.

On a matched rerun of the 640-function chain, both native versions
produced the same executable. The benchmark uses the same seven-build,
41-run procedure.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native, function-local names | 4.654 | 1,308 | 0.243 | 22,599 |
| Nirmal native, previous | 4.813 | 1,308 | 0.263 | 22,599 |
| Nirmal LLVM | 126.312 | 86,044 | 0.852 | 22,520 |
| GCC 14.2 | 66.168 | 18,176 | 0.675 | 14,384 |
| Clang 18.1.8 | 136.311 | 93,912 | 0.707 | 14,472 |
| Rust 1.88 | 177.954 | 111,744 | 0.934 | 344,816 |
| Zig 0.15.2 | 179.531 | 98,488 | 0.220 | 4,856 |

A nested branch can now return on its true path and continue at its
parent's join on its false path. Four installed tests cover the return,
both paths into that join, and the skipped outer branch. Parameter
names retain their ABI ordinals independently of the local-name tables.

The nested-branch probe returned 42. The previous native backend
rejected this source. Peer compilers can fold the constant arguments.
Medians use seven builds and 41 runs, including startup.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.772 | 1,052 | 0.262 | 425 |
| Nirmal LLVM | 74.773 | 81,256 | 0.821 | 22,520 |
| GCC 14.2 | 35.860 | 13,056 | 0.773 | 14,384 |
| Clang 18.1.8 | 63.918 | 89,536 | 0.738 | 14,472 |
| Rust 1.88 | 98.819 | 84,092 | 0.977 | 344,816 |
| Zig 0.15.2 | 106.273 | 97,000 | 0.230 | 4,856 |

Native text locals with multiple assignments now use stack descriptors.
A load copies the pointer and byte length into a stable value so a later
assignment leaves earlier values intact. The single-assignment path
continues to use immutable descriptors. Missing initialization is
rejected before producing an object. The installed suite checks both
paths through a Punjabi text reassignment and compares them with LLVM.

A Punjabi text reassignment probe returned 42. The previous native
backend rejected the probe. Its earlier nested-branch object still
matches byte for byte. The table uses seven builds and 41 runs,
includes process startup, and allows peers to fold the constant input.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.863 | 1,052 | 0.274 | 4,147 |
| Nirmal LLVM | 92.283 | 81,212 | 0.901 | 22,520 |
| GCC 14.2 | 39.459 | 13,312 | 0.794 | 14,384 |
| Clang 18.1.8 | 78.408 | 91,000 | 0.752 | 14,472 |
| Rust 1.88 | 103.108 | 86,248 | 1.068 | 344,816 |
| Zig 0.15.2 | 126.631 | 97,068 | 0.304 | 4,856 |

Native code generation supports an inner counting loop within the body
of an outer loop, including a short-circuit condition. The inner loop
has its own exit patch and initialization state. The installed suite
covers repeated entry to the inner loop, both zero-iteration paths, and
overflow in an executed iteration.

The nested-loop probe returned 42 after six outer and seven inner
iterations. The previous backend rejected it. Median timings use seven
builds and 41 runs and include process startup. Optimizing peers can
fold the constant loop.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 3.215 | 1,052 | 0.221 | 561 |
| Nirmal LLVM | 79.030 | 82,360 | 0.773 | 22,520 |
| GCC 14.2 | 35.620 | 13,312 | 0.721 | 14,384 |
| Clang 18.1.8 | 64.962 | 90,000 | 0.707 | 14,472 |
| Rust 1.88 | 93.043 | 91,432 | 0.950 | 344,816 |
| Zig 0.15.2 | 114.423 | 96,996 | 0.243 | 4,856 |

Native byte comparisons preserve eight-bit signedness and ordering.
The installed suite compares unsigned byte values across 127, 128
and 255 using all six source comparison operators. In the timed probe,
255 compared greater than 128 and the executable returned 42. The
previous native backend rejected the probe. Median timings use seven
builds and 41 runs and include process startup. Peer compilers can
fold the constants.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 3.041 | 1,052 | 0.240 | 283 |
| Nirmal LLVM | 74.414 | 81,216 | 0.884 | 22,520 |
| GCC 14.2 | 32.121 | 12,800 | 0.718 | 14,384 |
| Clang 18.1.8 | 68.377 | 89,236 | 0.700 | 14,472 |
| Rust 1.88 | 101.793 | 85,708 | 1.007 | 344,816 |
| Zig 0.15.2 | 109.669 | 97,016 | 0.265 | 4,856 |

The native backend now lowers checked unsigned byte addition,
subtraction and multiplication. The LLVM overflow pair's value is
truncated to eight bits and its overflow flag is preserved. The
installed tests compare native and LLVM results at the byte limits,
including overflow and underflow traps. A separate private-IR test
covers the wrapping semantics of a plain byte addition.

The checked-add smoke test returned 42. Each peer used checked byte
addition or an explicit overflow check. Median timings use seven
builds and 41 runs and include process startup. The constant inputs
allow compilers to fold the calculation.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.376 | 1,052 | 0.251 | 389 |
| Nirmal LLVM | 75.446 | 81,364 | 0.786 | 22,520 |
| GCC 14.2 | 32.804 | 13,312 | 0.683 | 14,384 |
| Clang 18.1.8 | 73.149 | 90,284 | 0.743 | 14,472 |
| Rust 1.88 | 95.889 | 94,512 | 0.954 | 344,816 |
| Zig 0.15.2 | 101.772 | 97,000 | 0.248 | 4,856 |

A forward edge after a completed join now uses its current slot state.
It can follow a nested branch with early returns. The installed suite
checks both original branch values and both early return paths. The
same suite tests all 32 levels of structured branching now supported
by the backend. The 33rd level is rejected before an executable is
published. Thirty-two byte-wide state snapshots occupy the same
reserved storage as the previous eight word-wide snapshots.

The following probes measure a forward edge after a completed join
and fourteen nested branches. Both returned 42. Peer compilers can
fold the input. Median timings use seven builds and 41 runs, including
process startup. The byte-wide snapshots left the first probe's
executable byte-for-byte identical.

| Probe | Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | --- | ---: | ---: | ---: | ---: |
| Forward edge | Nirmal native | 2.464 | 1,052 | 0.237 | 419 |
| Forward edge | Nirmal LLVM | 69.736 | 81,408 | 0.757 | 22,520 |
| Forward edge | GCC 14.2 | 29.863 | 12,928 | 0.651 | 14,384 |
| Forward edge | Clang 18.1.8 | 61.985 | 89,480 | 0.680 | 14,472 |
| Forward edge | Rust 1.88 | 89.079 | 85,704 | 0.900 | 344,816 |
| Forward edge | Zig 0.15.2 | 96.065 | 97,020 | 0.221 | 4,856 |
| Fourteen branches | Nirmal native | 4.816 | 1,052 | 0.299 | 997 |
| Fourteen branches | Nirmal LLVM | 93.475 | 81,296 | 0.918 | 22,520 |
| Fourteen branches | GCC 14.2 | 47.031 | 13,056 | 0.815 | 14,384 |
| Fourteen branches | Clang 18.1.8 | 79.734 | 89,596 | 0.752 | 14,472 |
| Fourteen branches | Rust 1.88 | 108.974 | 87,208 | 1.183 | 344,816 |
| Fourteen branches | Zig 0.15.2 | 125.622 | 97,108 | 0.273 | 4,856 |

The backend keeps store lowering in a separate function so compiling the
backend itself stays within the per-function temporary-name limit at
that point. Native consecutive loops now take independent control-flow
snapshots. The installed tests cover two live loops, either loop
skipped, and overflow in the second loop.

The consecutive-loop probe builds 42 by adding 2 six times, then
adding 5 six times. The previous native backend rejected this shape.
Median timings use seven builds and 41 runs and include startup.
The peer compilers can fold the constant loops.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.662 | 1,052 | 0.232 | 551 |
| Nirmal LLVM | 69.169 | 81,552 | 0.821 | 22,520 |
| GCC 14.2 | 31.146 | 13,184 | 0.726 | 14,384 |
| Clang 18.1.8 | 66.057 | 89,816 | 0.745 | 14,472 |
| Rust 1.88 | 106.791 | 93,216 | 0.947 | 344,816 |
| Zig 0.15.2 | 109.566 | 97,072 | 0.238 | 4,856 |

The native backend now lowers a loop in a conditional arm when the loop
exits directly at the branch's common continuation. The loop keeps its
own state until the continuation. Installed tests exercise the running
and zero-iteration loop, both outcomes in the other arm, and overflow.

The branch-loop probe returned 42. The previous native backend rejected
this shape. Median timings use seven builds and 41 runs, including process
startup. Optimizing peers can fold the constant input.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.703 | 1,052 | 0.267 | 574 |
| Nirmal LLVM | 69.355 | 81,576 | 0.822 | 22,520 |
| GCC 14.2 | 32.684 | 13,440 | 0.781 | 14,384 |
| Clang 18.1.8 | 62.387 | 90,492 | 0.736 | 14,472 |
| Rust 1.88 | 102.555 | 91,304 | 1.070 | 344,816 |
| Zig 0.15.2 | 106.962 | 97,012 | 0.255 | 4,856 |

The native backend now passes internal arguments through the stack once
their register class is full. A text pair moves to the stack as a unit
when fewer than two registers remain. Call sites keep the stack aligned,
and the callee resolves its incoming stack offsets after sizing its local
frame. The installed tests cover nine integer arguments, mixed
register and stack arguments, and a call borrowing one remaining
register after a text pair moves to the stack.

The backend now holds up to 2,048 call sites per module. The installed
suite builds and runs a probe with more than 1,024 calls. On the existing
640-function probe, old and new executables matched byte for byte. The
median build times of 21 paired builds were 5.038 ms and 4.759 ms, with
1,308 KiB peak build RSS for both.

The nine-argument probe returned 42. The previous native backend
rejected it. Median timings use seven builds and 41 runs and include
process startup. Peer compilers can fold the constant arguments.

| Tool | Build (ms) | Peak build RSS (KiB) | Run (ms) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal native | 2.752 | 1,052 | 0.259 | 919 |
| Nirmal LLVM | 81.578 | 81,064 | 0.888 | 22,520 |
| GCC 14.2 | 42.740 | 12,800 | 0.763 | 14,384 |
| Clang 18.1.8 | 84.451 | 89,544 | 0.765 | 14,472 |
| Rust 1.88 | 114.157 | 84,632 | 1.059 | 344,816 |
| Zig 0.15.2 | 125.164 | 97,024 | 0.264 | 4,856 |

The native backend accepts the fixed Linux tool drivers' public entry
signature via `--emit-object --driver-library`. Its raw byte pointer
arithmetic sign-extends 32-bit indices. Byte loads and stores through
those pointers and pointer-and-length returns from the freestanding
runtime use the same calling convention as the runtime. The installed
tests link and run a driver using these operations and check the loop
continue path both when it skips overflow and when an iteration traps.

A native object may be larger than its text section. The native linker
accepts input objects up to 512 KiB while keeping its existing text and
data section limits. The backend compiled its own driver to a
286,392-byte object. The Nirmal linker linked it with the freestanding
runtime into a 262,867-byte executable. That executable regenerated
the object byte for byte from the same Nirmal-emitted IR. The installed
suite repeats this build and object comparison.

Median timings below are from seven object builds of the same backend
IR. The seed executable was built with Clang. The rebuilt executable
used Nirmal's object emitter and linker. Clang emitted an optimized
object from the same input.

| Tool | Build (ms) | Peak build RSS (KiB) | Object (B) |
| --- | ---: | ---: | ---: |
| Nirmal seed backend | 12.470 | 1,024 | 286,392 |
| Nirmal rebuilt backend | 104.263 | 1,204 | 286,392 |
| Clang 18.1.8 | 2,323.192 | 103,392 | 173,152 |

This is a fixed point for the code generator. The installed build still
uses Clang to build the ordinary driver and linker, and the Nirmal
emitter used by this test comes from the bootstrap kit.

Both native tools now reproduce from source using an existing Nirmal
emitter, backend and linker on Linux x86-64. Run the same script for each
generation with a fresh output path under an existing directory.

```sh
compiler/selfhost/rebuild-native-tools.sh /path/to/seed-kit /path/to/generation-one
compiler/selfhost/rebuild-native-tools.sh /path/to/generation-one /path/to/generation-two
```

The script copies the existing emitter, emits both tools' IR from
Nirmal source, compiles their relocatable objects, emits both
freestanding runtime objects, and links the tools. The installed suite
runs two generations with a shell-utilities-only PATH and compares
the IR, objects, runtimes and executables byte for byte. Loop lowering
now handles checked work before a continue and successive loops inside
a one-arm conditional, including the linker's read and output paths.

The rebuilt linker executable was 73,873 bytes and the backend was
266,963 bytes. Across seven source rebuilds of both tools, the
Clang-built Nirmal seed kit took a median of 75.873 ms with a median
peak RSS of 2,688 KiB. The fully native seed kit took 274.785 ms and
2,816 KiB and produced the same executables. The emitter and general
compiler driver still have their own bootstrap and host dependencies.

The emitter now stores its source and expansion buffers as unsigned
bytes. Both retain their 16 MiB source capacity. The native backend and
linker allow up to 64 MiB of zero-filled storage so the emitter's two
buffers and metadata can fit in a native image. A 32 MiB regression
probe links a relocatable object and reads and writes at the far end
of the byte buffer and in a second global beyond it. The literal table
also accepts sparse identifiers up to 2,047, which covers the emitter's
highest literal ID in this build.

The old and new Clang-linked emitters produced byte-identical IR for
the same emitter source. The new emitter completed three bootstrap
generations with identical IR. Median timing and per-process peak RSS
below use 21 paired runs on that input.

| Emitter | Emit (ms) | Peak RSS (KiB) | Zero-fill storage (B) | Executable (B) |
| --- | ---: | ---: | ---: | ---: |
| Word-wide source buffers | 79.121 | 5,456 | 144,818,272 | 260,336 |
| Byte-wide source buffers | 73.319 | 3,352 | 44,154,976 | 263,640 |

Native relocatable output now permits up to 1 MiB of text per module,
and the linker accepts object files up to 2 MiB. Text and read-only
data relocation bounds are checked separately. The installed suite
rejects over-capacity code and objects without producing output.

The emitter's exact hosted declarations for byte output, file reads and
argument access are recognized as imports. The native backend can pass
either a literal address or a pointer extracted from a text descriptor
to a byte-output call whose integer result is discarded. The installed
suite links a write provider and checks both forms. An inner loop's
header can also branch to an overflow trap. Tests cover a skipped loop,
a normal iteration path, and overflow during the header check.

Median times from seven object builds of the same backend IR follow.
The native tools regenerated identical objects under the larger limits.

| Tool | Build (ms) | Peak build RSS (KiB) | Object (B) |
| --- | ---: | ---: | ---: |
| Nirmal seed backend | 16.184 | 1,024 | 295,144 |
| Nirmal rebuilt backend | 135.712 | 1,408 | 295,144 |
| Clang 18.1.8 | 2,787.627 | 104,280 | 177,744 |

Native lowering supports the temporary i32 out parameter in the hosted
argument and file-read ABI and can construct a text descriptor from
the returned pointer and length. Construction traps on a negative
length or a null pointer paired with a positive length. A null pointer
with zero length uses a read-only byte sentinel, which preserves the
`-1` result of indexing an empty string. The installed tests call a
freestanding argument provider and cover each of these cases.

The existing nine-argument probe kept the same 919-byte executable.
Across 21 paired builds, the median build time was 2.975 ms before
and 2.971 ms after the change. Both runs used 1,048 KiB of median
peak build RSS.

The native backend maps the names it encounters in a function to dense
slots and snapshots only those slots at branches. Each snapshot
records its slot count so a value first encountered in one branch
cannot appear initialized in another. The backend now accepts 8,192
temporary names and 2,048 label names per function, along with 8,192
call sites per module. Installed tests cover 4,500 temporaries and
1,100 labels in a single function, and more than 2,000 module calls.
They also check calls whose Boolean and text results are discarded
while their side effects remain visible.

The old and new Clang-built native backends both emitted the same
299,824-byte object from the same backend IR. Over 21 paired
runs the median object build time decreased from 18.444 ms to
14.952 ms. Median peak RSS was 1,024 KiB before and 1,152 KiB after.

Native nested loops support a tail-position inner loop whose exit
directly takes the outer loop's next iteration. The installed suite
compares its output with LLVM. The backend now records up to 8,192
storage relocations per object, and the linker can resolve up to
16,384 relocations across its inputs. A regression object contains
more than 4,096 data relocations and runs after native linking.

The Nirmal backend can now produce a complete relocatable object
from the Nirmal emitter's own IR. This is checked in the installed
suite using the rebuilt native tools. The object measured 870,808
bytes, including 723,263 bytes of machine code and 5,299 relocations.

For a separate local probe, the Nirmal linker joined that emitter
object with a temporary freestanding C provider for the hosted
argument, file-read and output interfaces. The resulting executable
emitted its own source with exit status 42 and produced the same
1,521,270 bytes of IR as the hosted bootstrap emitter. The production
Nirmal host adapter and general driver rebuild remain open.

Median timings below use seven object builds of the same emitter IR.
Native used the Nirmal-built backend. Clang used the existing
optimized bootstrap flags. The table measures object generation
before linking any host provider.

| Tool | Build (ms) | Peak build RSS (KiB) | Object (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 274.118 | 3,072 | 870,808 |
| Clang 18.1.8 | 5,013.909 | 119,024 | 443,216 |

For a Linux runtime that owns process startup, use
`nirmal-native input.ll --emit-object --hosted-entry`. It exports
`native_hosted_entry` as an ordinary zero-argument System V function
returning the Nirmal exit status. The runtime can initialize its
arguments and handle output before exiting. Existing `--with-entry`
objects still use the kernel entry convention.

The installed suite links a Nirmal caller and checks that execution
continues after this call with the returned status. The option also
produces a complete 870,824-byte emitter object. In the local probe
with the temporary host provider, the emitter returned 42 to a
Nirmal caller and reproduced all 1,521,270 bytes of its own IR.

Native `--driver-library` objects can export several public functions
and keep private helpers in the same module. The installed test links
a separate Nirmal caller to a provider with scalar and pointer
returns and a caller-owned 32-bit output slot. The whole emitter
object produced with `--hosted-entry` still matches the earlier
870,824-byte object byte for byte.

In a 15-run local comparison, Nirmal took a median of 1.264 ms and
640 KiB peak RSS to produce a 1,104-byte four-function provider
object. Clang 18 used 30.398 ms and 81,436 KiB peak RSS for the same
input IR and produced a 928-byte object. The unchanged emitter
workload used a median of 295.550 ms and 3,072 KiB peak RSS, compared
with 323.311 ms and 3,072 KiB for the previous backend in that run.

### Freestanding emitter rebuild

On Linux x86-64, start with a trusted kit containing `nirmal-emitter`,
`nirmal-native`, and `nirmal-link`. Use fresh destinations so failed
builds cannot replace an existing kit.

```sh
compiler/selfhost/rebuild-native-emitter.sh /path/to/seed /path/to/emitter-one
compiler/selfhost/rebuild-native-emitter.sh /path/to/seed /path/to/emitter-two \
    /path/to/emitter-one/nirmal-emitter
cmp /path/to/emitter-one/nirmal-emitter /path/to/emitter-two/nirmal-emitter
compiler/selfhost/rebuild-native-tools.sh /path/to/seed /path/to/native-kit \
    /path/to/emitter-two/nirmal-emitter
```

The emitter has a Nirmal Linux runtime for arguments, bounded whole-file
reads, UTF-8 checks, and buffered stdout. The native backend emits the
Linux syscalls used by startup and I/O. A failing write exits with status
74, including a closed pipe. This rebuild uses ordinary shell utilities
for file staging. The installed suite performs both emitter generations
and rebuilds the backend and linker using the new emitter with compiler
tools absent from PATH.

The freestanding emitter regenerates the same IR as the existing
emitter. It can also produce the general driver's IR and the native
backend can compile that IR into a 28,072-byte relinkable object. The
general driver still needs its POSIX process and file-management
functions before it can link and run fully natively.

In 15 alternating self-emits of the same emitter source on one machine,
the native executable measured 756,674 bytes, 602.250 ms median, and
3,428 KiB median peak RSS. The existing Clang-built emitter measured
263,640 bytes, 70.598 ms median, and 3,352 KiB median peak RSS. The
new path remains available as an opt-in rebuild.

### Native driver subprocesses

The Linux x86-64 backend can emit the driver's process syscall object
with `--write-driver-process-system`. The process module in
`compiler/native/driver-process-linux.nirmal` runs an explicit
executable path with the caller's argument vector, inherited environment
and optional stdout redirection. A close-on-exec pipe distinguishes an
exec error from a child that exits with status 127. The installed suite
covers both cases, signal termination, a missing executable, a closed
standard descriptor, invalid redirection, and execution of the native
emitter from a path containing spaces.

The installed driver still uses its existing POSIX bridge for the CLI.
The native process module is ready for the driver's argument assembly
and staged file operations.

A 101-run comparison launched `/bin/true` with each small launcher on
one machine. The C launchers used `posix_spawn` and `waitpid`. Rust
and Zig used their standard library process APIs.

| Launcher | Median run (ms) | Median peak RSS (KiB) | Executable (B) |
| --- | ---: | ---: | ---: |
| Nirmal native | 0.957 | 384 | 6,453 |
| GCC 14.2 | 1.495 | 384 | 14,488 |
| Clang 18.1.8 | 1.500 | 384 | 14,568 |
| Rust 1.88 | 1.863 | 976 | 398,064 |
| Zig 0.15.2 | 0.996 | 384 | 33,600 |

The native argument module implements the driver's `nh_begin`,
`nh_byte`, and `nh_sibling` interfaces. It builds stable
NUL-terminated arguments, including empty values. Sibling lookup uses
the running executable's directory and rejects empty names, slash,
`.`, and `..`. The test forwards the argument vector through the
native process module, including a 131,071-byte value, and launches
the emitter from a sibling path containing spaces.

The launcher with native argument assembly and sibling lookup included
measured 1.082 ms and 384 KiB median peak RSS in a new 101-run comparison
on the same `/bin/true` workload. Its executable was 15,341 bytes.
In that comparison GCC, Clang, Rust and Zig measured 1.644, 1.716,
1.979 and 1.113 ms respectively, with median peak RSS of 384, 384,
1,072 and 384 KiB. The hosted CLI's private staging and atomic file publication use its
existing POSIX bridge. The freestanding driver has its own path below.


### Freestanding installed compiler

On Linux x86-64, use the trusted Nirmal seed kit to rebuild all four
executables:

```sh
compiler/selfhost/rebuild-native-driver.sh /path/to/seed /path/to/nirmal-kit
/path/to/nirmal-kit/nirmal-self check example.nirmal
/path/to/nirmal-kit/nirmal-self build example.nirmal -o example
```

The kit contains `nirmal-self`, `nirmal-emitter`, `nirmal-native`, and
`nirmal-link`. The script refreshes the backend from the seed before
building the driver. It uses ordinary shell utilities to assemble the
kit.

A seed kit whose driver includes the rebuild policy can do the same
rebuild without shell, clang, Rust or coreutils:

```sh
/path/to/seed/nirmal-self rebuild /path/to/seed compiler /path/to/nirmal-kit
/path/to/seed/nirmal-self bootstrap /path/to/seed compiler /path/to/nirmal-kit
```

`rebuild` is the driver equivalent of `rebuild-native-emitter.sh`,
`rebuild-native-tools.sh`, `rebuild-native-driver.sh` and
`native-tool-ir.sh` in one private stage directory: seed tools build
the emitter, the rebuilt emitter with the seed backend/linker builds
the tools, and the rebuilt kit builds the driver. `bootstrap` also
verifies the emitter IR fixed point (rebuilt-emitter self-emit equals
seed-emitter self-emit byte for byte), the native equivalent of
`bootstrap.sh --from-emitter`. The output directory must not exist;
publication is create-only and a failed run publishes nothing.
Intermediates (`.ll`/`.o`) are kept in the output directory as
evidence, as with the shell path. The shell scripts remain for seed
creation: `bootstrap.sh` stage0 mode and `build-self-driver.sh`
still need the Rust stage0/clang/host C shim to create the first kit,
and `emit-cache.sh` has no driver equivalent yet. The four executables have no ELF interpreter or dynamic section.
`check` and `emit-ir` use the Nirmal frontend. `emit-obj`, `build`,
and `link` use the supported native backend and linker surface. The
existing hosted path remains available for the larger LLVM backend
surface.

The native driver opens a private staging directory with separate
descriptors for it and the output parent. It creates artifacts
exclusively, verifies regular files, and creates final outputs with
`linkat` so concurrent builds cannot overwrite each other. It relays
the frontend's diagnostic and removes its staging files on normal
return. The installed suite rebuilds the entire kit twice, compares
the executables byte for byte, and exercises the compiler with an
empty PATH. It checks success for the five CLI actions, rejection of
invalid input, checked overflow, existing files and symlinks, and a
race over the same output filename.

The following is a nine-run comparison compiling a program that exits
with status 42. Build measurements include the driver and subprocesses.
The small program measures startup and fixed compiler costs.

| Compiler | Median build (ms) | Median build peak RSS (KiB) | Output (B) | Median run (ms) |
| --- | ---: | ---: | ---: | ---: |
| Nirmal freestanding | 1.382 | 868 | 192 | 0.234 |
| Nirmal hosted driver, native backend | 2.559 | 920 | 192 | 0.251 |
| GCC 14.2 | 34.266 | 12,416 | 14,384 | 0.890 |
| Clang 18.1.8 | 64.165 | 87,724 | 14,472 | 0.834 |
| Rust 1.88 | 102.834 | 85,016 | 344,816 | 1.136 |
| Zig 0.15.2 | 116.796 | 97,124 | 4,856 | 0.252 |

### Native floating-point expressions

The Linux x86-64 backend lowers local binary32 and binary64 expressions
with scalar SSE2. It handles arithmetic, signed conversion, ordered and
unordered comparison, and bit-preserving negation. Decimal constants are
rounded to binary64 with integer arithmetic. Binary32 literals follow the
emitter's existing binary64-to-binary32 conversion path. Integer
conversion retains NaN and out-of-range traps. Floating-point calling
conventions, unsigned conversions and remainder remain open.

The installed suite checks conversion limits, decimal rounding,
subnormal midpoints, unordered comparison, and the 50-million-iteration
float benchmark. A separate local comparison checked 526 decimal bit
patterns against Python's binary64 parser. The native benchmark and the
reference executables all returned 107.

In one paired run, rematerializing binary64 literals cut the native
benchmark from 849 to 741 bytes and the median runtime from 755.147 to
716.114 ms. Median build time was 1.836 ms and median build peak RSS
932 KiB. Runtime medians for the same benchmark were 93.385 ms with GCC,
173.470 ms with Clang, 175.057 ms with Rust, and 152.541 ms with Zig.
The native executable is smaller, and its runtime remains slower on
this workload.

## Whole installed kit self-rebuild

The Nirmal driver accepts explicit repeated `--link-object FILE.o` options
for `build` (clang path; native build rejects them). The Nirmal code
constructs the linker argument vector and prefixes relative paths with
`./` to avoid Clang option/response-file interpretation. This is not
arbitrary `--link-arg` parity. The installed kit retains a prebuilt
native OS support object (`nirmal-driver-posix.o`). CI rebuilds both the
driver and emitter using the installed Nirmal compiler, then repeats with
generation 2 to produce generation 3 and builds/runs a program with each.
No Rust or C source compilation is needed by those rebuild steps; they
reuse the already-built platform objects and use the LLVM/Clang backend.
These are compiler generation tests, not a claim that the external
backend or host I/O is written in Nirmal. Existing bootstrap and
differential gates stay intact.
