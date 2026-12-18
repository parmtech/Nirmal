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

The installed driver reports emitter rejections on stderr. Generic definition return diagnostics point to the return keyword in the combined source before expansion. Other function-body diagnostics include an approximate byte offset after generic expansion. Original-file line and column mapping remains future work. A failure or invalid ELF is never published. The hosted stdout flush must not report successful exit after failed writes. Output currently requires a new path; overwrite, extra link args, arbitrary exports, non-x86 targets and full stage0 CLI/diagnostic parity remain unimplemented. The direct emitter retains its existing output convention for bootstrap and differential coverage. LLVM validation is not proof that all type, ownership or language rules are complete.

Under `--single-core`, the installed emitter can prove a bounded i32 array reduction in a single leaf entry function. It verifies that the array prefix is initialized with nonnegative residues, the reduction reads only the initialized prefix, the loop bounds are constant, and the body contains no intervening writes or calls. If the upper bound on every prefix sum fits i32 and stays below or equal to the conditional modulo threshold when one is present, it emits a non-overflowing add and a constant false branch. The bounds checks and ordinary parser and type checks still run. Other shapes retain the ordinary checked path.

The scalar loop proof also handles accumulation of `counter % divisor` for a positive literal divisor and a proven nonnegative, increasing counter. It bounds each remainder and every prefix sum before removing an accumulator overflow check. Strict mode can replace the loop with its exact final local values when the function starts with two literal-initialized i32 locals and the loop contains only the accumulator update and the counter increment. The emitter sums complete remainder periods and the partial periods at compile time. It still parses and checks the original body.

CI: exact-head debug/release/native/QEMU, existing differential suite and bootstrap fixed point, then stage3 compiles compiler.nirmal. An isolated installed kit must check source, emit IR/object, build/run, reject invalid and unused invalid functions, enforce storage flag, refuse overwrite, handle path characters literally and rebuild the emitter. The kit is experimental, not a production release. No claim of 100% self-hosting until remaining parity, runtime and driver issues are proven. The hosted shim and LLVM/Clang are explicit dependencies.
