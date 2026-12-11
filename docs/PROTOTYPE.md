# Nirmal prototype reference

This document describes the executable subset of the v0.8 roadmap. Earlier RFCs are design history. The [fixture manifest](../compiler/tests/fixtures/manifest.tsv) and [test driver](../compiler/tests/native.rs) are the runnable contract. Syntax is deliberate and deterministic. Free-form spoken input remains outside the compiler.

## Reading a program

| Source | Meaning |
| --- | --- |
| `ਕੰਮ` | Define a function. Parameters have explicit types. |
| `ਰੱਖ` | Bind a value once. |
| `ਬਦਲ` | Bind a variable which can be reassigned. |
| `ਜੇ` and `ਨਹੀਂਤਾਂ` | Select one of two branches using a boolean. |
| `ਜਦਤੱਕ` | Repeat while the condition is true. Check it before each iteration. |
| `ਜਾਰੀ` and `ਰੋਕ` | Recheck or exit the nearest loop. |
| `ਵਾਪਸ` | Return from the current function. |
| `ਪੂਰਨ੩੨` or `ਪੂਰਨ32` | Signed 32-bit integer from −2147483648 through 2147483647. |
| `ਤਰਕ` | Boolean with values `ਸੱਚ` and `ਝੂਠ`. |
| `ਖਾਲੀ` | Unit result. Omitting a function result selects this type. |

```text
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਕੁੱਲ = ੦;
    ਬਦਲ ਗਿਣਤੀ = ੧;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ੫ {
        ਕੁੱਲ = ਕੁੱਲ + ਗਿਣਤੀ;
        ਗਿਣਤੀ = ਗਿਣਤੀ + ੧;
    }
    ਵਾਪਸ ਕੁੱਲ;
}
```

ਇੱਥੇ `ਗਿਣਤੀ` ਇੱਕ ਤੋਂ ਪੰਜ ਤੱਕ ਜਾਂਦੀ ਹੈ। ਹਰ ਗੇੜ ਵਿੱਚ ਉਸ ਦੀ ਕੀਮਤ `ਕੁੱਲ` ਵਿੱਚ ਜੁੜਦੀ ਹੈ। ਅਖ਼ੀਰ ਵਿੱਚ ਜਵਾਬ ੧੫ ਬਣਦਾ ਹੈ।

## Source text and grammar

- Source is UTF-8. Offsets are zero-based bytes in the unmodified input. Lexical and syntax errors include a byte offset. Semantic errors include the function or declaration name. Precise semantic spans remain open.
- ASCII whitespace separates tokens. Line comments start with `//` and end at CR, LF or end of input. Block comments use `/* ... */` without nesting.
- Names start with an underscore, ASCII letter or supported Gurmukhi letter. The exact letter and combining-mark ranges live in [the lexer](../compiler/src/lib.rs). Decimal digits of either script can continue names. Latin letters and Gurmukhi letters or marks cannot occur together in one name. Invisible formatting controls are rejected in code. Comments are skipped.
- Names are case-sensitive. The lexer applies canonical decomposition of the six composition-excluded Gurmukhi letters and orders nukta before virama in a combining run. For example `ਖ਼` and `ਖ਼` have the same identity. This rule covers the restricted alphabet. General Unicode identifiers, confusable detection and spelling correction remain open.
- Decimal literals use either ASCII or Gurmukhi digits. Binary and hexadecimal use ASCII `0b` and `0x` prefixes with ASCII digits and hexadecimal letters where applicable. One underscore can separate adjacent digits. Signs are unary operators.
- The [v0.1 expression and statement grammar](LANGUAGE-RULES.md#4-grammar-sketch-ebnf-initial-subset) applies with three value types, boolean and integer literals, and the UTF-8 byte lookup below. A file contains zero or more functions and optional module storage declarations in the single-core profile. Assignment is a statement. Braces delimit blocks. Simple statements end in a semicolon. Parentheses are required for calls. Comma lists omit trailing commas. Keywords and implemented type names are reserved.
- Highest to lowest binding order is primary expressions, unary `!` and `-`, multiplicative `* / %`, additive `+ -`, ordering `< <= > >=`, equality `== !=`, logical AND `&&`, logical OR `||`. Binary operators associate left. Chained ordering comparisons are rejected. The parser limits recursive expression depth, expression tree height and nested block depth to 64 each.

## Static checks

A first pass collects function signatures. Forward calls and recursion are valid. Arity and types must match. Function and local names use separate namespaces. Parameters are immutable. Local declarations require an initializer and enter scope after it. Type annotations must match the initializer. Names cannot shadow visible locals or parameters. Disjoint blocks can reuse a name.

Only functions can have a unit result. A unit function may fall through or use a bare return. A unit call can be an expression statement. Every non-unit function must return a value on all paths. Both branches of a conditional must terminate for the conditional itself to terminate. A loop is conservatively assumed to execute zero times. Statements after an unconditional transfer in the same block are invalid.

Arithmetic and ordering require integers. Equality requires two values of the same non-unit type. Conditions and logical operators require booleans. There is no implicit conversion. The accepted minimum integer is written with unary minus. A positive literal of 2147483648 alone is rejected.

## UTF-8 literal bytes

~~~text
ਕੰਮ ਪੜ੍ਹ(ਥਾਂ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ ਬਾਈਟ("ਨਿਰਮਲ ੧\n", ਥਾਂ);
}
~~~

`ਬਾਈਟ` takes a double-quoted literal followed by a signed 32-bit index.
The result is a signed 32-bit value from 0 through 255 for a valid byte
and −1 otherwise. Indexing starts at zero. For the example, indices 0–2
give 224, 168, 168 for `ਨ`. Index 19 returns LF and index 20 returns −1.
The index expression runs once even for an empty literal.

Text preserves its UTF-8 bytes, including distinct spellings of equivalent
characters. The allowed escapes are `\\`, `\"`, `\n`, `\r` and `\t`.
Unescaped control characters and unrecognized escapes are errors. The
compiler pools identical literals in private read-only data. Quoted
text is accepted only as the first argument of this form. Ordinary
numeric calls to a user function named `ਬਾਈਟ` still work. General string
variables, concatenation and character indexing remain outside the subset.
See the [native fixture](../compiler/tests/fixtures/text.nirmal) and the
[shell's Gurmukhi vocabulary](../kernel/shell.nirmal).

## Explicit single-core storage

```text
ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; ੪];
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਖਾਨੇ[੩] = ੪੨;
    ਵਾਪਸ ਖਾਨੇ[੩];
}
```

All four CLI commands reject storage declarations without `--single-core`. The reserved declaration prefix is `ਅਸੁਰੱਖਿਅਤ ਬਦਲ`. Each module-private array has a positive literal length. The entire module may contain at most 65,536 signed 32-bit cells, or 256 KiB. Zero initialization occurs once at startup. Contents persist across calls in the same program instance. Names cannot overlap function, parameter or local names. The only supported operations on these arrays are indexed reads and writes.

Indices and stored values have type `ਪੂਰਨ੩੨`. An unsigned comparison rejects negative indices and indices at or beyond the array length before the backend forms an element address. Invalid accesses trap, including constant out-of-bounds indices. For a store, the index is evaluated once and checked before evaluating the right-hand side. The [storage fixture](../compiler/tests/fixtures/storage.nirmal) checks observable evaluation order, skipped effects, zero initialization and four illegal accesses at both optimization levels.

The compiler emits ordinary loads and stores. The caller must guarantee exclusive access to the module for the duration of each call, including any native or interrupt callbacks. The flag enables syntax and documents this obligation. It provides no locking, volatile I/O, borrow checking or automatic interrupt masking. Library users must explicitly call `parse_module`, `check_module` and `emit_module` for this profile. The scalar-only API remains available.

## Machine-code behavior

1. Evaluate operands and call arguments from left to right. `&&` skips its right operand when the left is false. `||` skips it when the left is true.
2. LLVM overflow intrinsics guard addition, subtraction, multiplication and unary negation. Division truncates toward zero. Remainder has the dividend's sign or is zero. Both operations trap on a zero divisor and on `-2147483648` with divisor `-1`.
3. Overflow calls `llvm.trap`. Tests require an illegal-instruction signal on x86-64 Linux at both optimization levels. The freestanding probe checks the invalid-opcode exception in the generated code.
4. The type checker validates the AST before emission. The backend assigns LLVM types during lowering and reserves local slots in the entry block. There is no separate persistent typed AST or machine-independent optimization pass yet.
5. LLVM functions have `noredzone` and `nounwind`. Without explicit exports the provisional `nirmal_fn_N` index follows source order. Selecting an entry or a callback makes these implementation symbols internal. An optional `--entry` wrapper exports `nirmal_entry() -> i32`. Hosted builds add a C-compatible `main`. The compiler checks the ELF header before renaming a staged file over its destination. A failed compilation leaves an earlier build intact.

## Calling Nirmal from C or assembly

`emit-obj` and `emit-ir` accept multiple optional callback exports. Each source name and each alias must be unique within the export list. The syntax is `--export NAME=ALIAS`. The source function must take one `ਪੂਰਨ੩੨` argument and return `ਪੂਰਨ੩੨`. The alias must match `[A-Za-z_][A-Za-z0-9_]*`. Clang emits a SysV AMD64 symbol named `nirmal_export_ALIAS`. It remains callable when the source order changes. This boundary has no general FFI or pointer support.

```sh
compiler/target/release/nirmal emit-obj kernel/boot.nirmal --entry ਮੁੱਖ --export ਸੁਨੇਹਾ=boot_byte -O2 -o boot.o
nm -g boot.o
```

The boot shim uses the equivalent of these two C declarations.

```c
#include <stdint.h>
int32_t nirmal_entry(void);
int32_t nirmal_export_boot_byte(int32_t index);
```

## Reading test results

The [conformance matrix](CONFORMANCE.tsv) preserves the 110 proposed checks across six drafts. Its rows describe coverage, never independent pass totals. Several rows use the same fixture. `covered` points to a direct executable check, `partial` marks narrower evidence and `deferred` marks outstanding work. The scalar manifest lists distinct source and entry pairs. Separate integration tests run the storage fixture and native callbacks. Each executable pair is tested at O0 and O2 in both Cargo profiles on x86-64 Linux. A signal case succeeds only when the expected trap occurs.

The [scheduler experiment](../kernel/SCHEDULER.md) applies this profile to task selection, accounting and interrupt-driven execution. One two-CPU probe calls an ordinary stateless Nirmal function concurrently. [K3.1](../kernel/SCHEDULER.md#k31-live-task-migration) compiles the same queue source twice with private storage and distinct exports. Each CPU alone calls its own instance with interrupts masked. The native adapter coordinates task transfers with atomic operations. [K4](../kernel/USERSPACE.md) runs a separately linked Nirmal user executable in two fixed address spaces. Its assembly adapter invokes the kernel write, yield and exit services. [K5](../kernel/CONSOLE.md) uses the literal form for command recognition in ring 3, and launches a second compiled Nirmal program on demand. The current kernel experiment uses a Multiboot startup shim. See [the boot contract](../kernel/README.md) for exact assumptions. General FFI, source-level raw pointers, ownership checking, a general interrupt framework, general SMP scheduling, arbitrary application loading, a production bootloader and a full operating system remain outside this prototype.
