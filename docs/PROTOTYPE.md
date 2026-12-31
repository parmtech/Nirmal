# Nirmal prototype reference

This document describes the executable subset of the v0.8 roadmap. Earlier RFCs are design history. The [fixture manifest](../compiler/tests/fixtures/manifest.tsv) and [test driver](https://github.com/parmtech/Nirmal/blob/48bd34b155fcd55ecf35e5dcb024cb0195d27977/compiler/tests/native.rs) are the runnable contract. Syntax is deliberate and deterministic. Free-form spoken input remains outside the compiler.

> **Reality note (2026-12-12):** implemented subset is file to wadda ho
> gaya hai — integer widths, float, ਅੱਖਰ, borrow/raw pointer, struct,
> enum/match, ਨਤੀਜਾ/ਚੋਣਵਾਂ, modules, volatile/atomic MMIO, C-layout,
> destructor. Sach layi [STATUS.md](../STATUS.md) (conformance score othe
> hai), shabad layi [GLOSSARY.md](GLOSSARY.md), te chalde example layi
> `compiler/tests/fixtures/` dekho. Eh file purane core subset da
> reference hai; navein feature da varnan STATUS + fixture vich hai.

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
| `ਲਿਖਤ` | Immutable UTF-8 text. |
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
- Names start with an underscore, ASCII letter or supported Gurmukhi letter. The exact letter and combining-mark ranges live in [the lexer](https://github.com/parmtech/Nirmal/blob/48bd34b155fcd55ecf35e5dcb024cb0195d27977/compiler/src/lib.rs). Decimal digits of either script can continue names. Latin letters and Gurmukhi letters or marks cannot occur together in one name. Invisible formatting controls are rejected in code. Comments are skipped.
- Names are case-sensitive. The lexer applies canonical decomposition of the six composition-excluded Gurmukhi letters and orders nukta before virama in a combining run. For example `ਖ਼` and `ਖ਼` have the same identity. This rule covers the restricted alphabet. General Unicode identifiers, confusable detection and spelling correction remain open.
- Decimal literals use either ASCII or Gurmukhi digits. Binary and hexadecimal use ASCII `0b` and `0x` prefixes with ASCII digits and hexadecimal letters where applicable. One underscore can separate adjacent digits. Signs are unary operators.
- The [v0.1 expression and statement grammar](LANGUAGE-RULES.md#4-grammar-sketch-ebnf-initial-subset) applies with four types and boolean, integer and UTF-8 text literals. A file contains zero or more functions and optional module storage declarations in the single-core profile. Assignment is a statement. Braces delimit blocks. Simple statements end in a semicolon. Parentheses are required for calls. Comma lists omit trailing commas. Keywords and implemented type names are reserved.
- Highest to lowest binding order is primary expressions, unary `!` and `-`, multiplicative `* / %`, additive `+ -`, ordering `< <= > >=`, equality `== !=`, logical AND `&&`, logical OR `||`. Binary operators associate left. Chained ordering comparisons are rejected. The parser limits recursive expression depth, expression tree height and nested block depth to 64 each.

## Static checks

A first pass collects function signatures. Forward calls and recursion are valid. Arity and types must match. Function and local names use separate namespaces. Parameters are immutable. Local declarations require an initializer and enter scope after it. Type annotations must match the initializer. Names cannot shadow visible locals or parameters. Disjoint blocks can reuse a name.

Only functions can have a unit result. A unit function may fall through or use a bare return. A unit call can be an expression statement. Every non-unit function must return a value on all paths. Both branches of a conditional must terminate for the conditional itself to terminate. A loop is conservatively assumed to execute zero times. Statements after an unconditional transfer in the same block are invalid.

Arithmetic and ordering require integers. Equality requires two values of the same non-unit type. Conditions and logical operators require booleans. There is no implicit conversion. The accepted minimum integer is written with unary minus. A positive literal of 2147483648 alone is rejected.

## UTF-8 text

~~~text
ਕੰਮ ਸਲਾਮ(ਨਾਂ: ਲਿਖਤ) -> ਲਿਖਤ {
    ਜੇ ਲੰਬਾਈ(ਨਾਂ) == 0 { ਵਾਪਸ "ਦੋਸਤ"; }
    ਵਾਪਸ ਨਾਂ;
}

ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਰੱਖ ਨਾਂ = ਸਲਾਮ(ਪੜ੍ਹੋ());
    ਲਿਖੋ("ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, ");
    ਲਿਖੋ(ਨਾਂ);
    ਲਿਖੋ("!\n");
    ਵਾਪਸ 0;
}
~~~

A `ਲਿਖਤ` value is an immutable view of UTF-8 bytes. Locals may infer
the type, and functions can take or return it. A `ਬਦਲ` binding can receive
another view. Existing views retain their bytes. Equality and inequality
compare content. For example, `"ਖ਼" != "ਖ਼"` because the encodings differ.
There is no normalization of text, implicit conversion, concatenation,
ordering, character indexing or writable text array.

| Operation | Contract |
| --- | --- |
| `ਲੰਬਾਈ(s)` | Return the number of bytes as `ਪੂਰਨ੩੨`. For example, `ਲੰਬਾਈ("ਅ")` is 3. |
| `ਬਾਈਟ(s, i)` | Evaluate each argument once. Return 0–255 at a zero-based byte index or −1 for a negative or out-of-range index. |
| `ਲਿਖੋ(s)` | Write the bytes without adding a newline. Return the byte count or −1 on an output error. A prefix may already have been written. |
| `ਪੜ੍ਹੋ()` | Return one validated line as `ਲਿਖਤ`. An empty line gives `""`. Invalid input ends the program with status 65. |

Double-quoted literals allow `\\`, `\"`, `\n`, `\r` and `\t` escapes. Raw
control characters and unrecognized escapes are errors. The compiler
pools identical literals in private read-only data. User functions with
these names take precedence, except that a two-argument `ਬਾਈਟ` call
whose first argument is text always uses the built-in. Existing numeric
calls to a function named `ਬਾਈਟ` continue to work.

### Input limits and linkage

The hosted Linux [runtime](https://github.com/parmtech/Nirmal/blob/48bd34b155fcd55ecf35e5dcb024cb0195d27977/compiler/src/host_io.c) accepts LF, CRLF
or a nonempty final line ending at EOF. Embedded NUL is data. Reading
past EOF, an I/O error, invalid UTF-8, more than 4,096 bytes in one
line or more than 65,536 total payload bytes ends the program with
a diagnostic and status 65. These limits exclude line endings. The
single-threaded runtime retains all input bytes until the program exits.
The [serial guest](../kernel/CONSOLE.md) has smaller limits and echoes
input. Both runtimes validate UTF-8 with [the same code](https://github.com/parmtech/Nirmal/blob/48bd34b155fcd55ecf35e5dcb024cb0195d27977/compiler/src/utf8.h).

LLVM represents a view internally as `{ ptr, i32 }`. An empty view
may have a null pointer. Pure text operations require no external I/O
symbols. The `build` command embeds the hosted adapter at link time if
the program needs it. With `emit-obj`, the caller supplies the used hooks.

~~~c
int32_t nirmal_write(const uint8_t *data, int32_t len);
const uint8_t *nirmal_read(int32_t *byte_len);
~~~

A successful read must initialize the nonnegative length and keep
the corresponding immutable bytes alive. A failed read must not return.
The public entry and callback signatures remain integer-only.
See the [hosted tests](https://github.com/parmtech/Nirmal/blob/48bd34b155fcd55ecf35e5dcb024cb0195d27977/compiler/tests/text_values.rs), [literal byte
fixture](../compiler/tests/fixtures/text.nirmal) and [dual-target
example](../kernel/greet.nirmal).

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

The [scheduler experiment](../kernel/SCHEDULER.md) applies this profile to task selection, accounting and interrupt-driven execution. One two-CPU probe calls an ordinary stateless Nirmal function concurrently. [K3.1](../kernel/SCHEDULER.md#k31-live-task-migration) compiles the same queue source twice with private storage and distinct exports. Each CPU alone calls its own instance with interrupts masked. The native adapter coordinates task transfers with atomic operations. [K4](../kernel/USERSPACE.md) runs a separately linked Nirmal user executable in two fixed address spaces. Its assembly adapter invokes the kernel write, yield and exit services. [K5.1](../kernel/CONSOLE.md) matches commands in ring 3 and launches the calculator or interactive greeting in a separate address space. The current kernel experiment uses a Multiboot startup shim. See [the boot contract](../kernel/README.md) for exact assumptions. General FFI, source-level raw pointers, ownership checking, a general interrupt framework, general SMP scheduling, arbitrary application loading, a production bootloader and a full operating system remain outside this prototype.
