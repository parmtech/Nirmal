# Nirmal — getting started / ਸ਼ੁਰੂਆਤ

> **#488 build update.** Use the [Linux x86-64 pure kit](../README.md#run-the-example)
> and [native tests](../README.md#reproduce-the-tests). Stage0 commands, Cargo,
> Clang paths, LSP, packages and historical test counts below apply to the
> archived compiler at `48bd34b`. They are not current acceptance evidence.
> Contribution and approval rules still apply.

ਪੰਜਾਬੀ ਵਿੱਚ: ਪਹਿਲਾਂ compiler ਬਣਾਓ, ਫਿਰ `examples/` ਵਾਲੀਆਂ
ਮਿਸਾਲਾਂ ਇੱਕ-ਇੱਕ ਕਰਕੇ ਚਲਾਓ। ਹਰ ਮਿਸਾਲ ਦਾ ਜਵਾਬ (exit code)
ਹੇਠਾਂ ਲਿਖਿਆ ਹੈ — ਆਪਣਾ ਜਵਾਬ ਉਸ ਨਾਲ ਮਿਲਾਓ।

Nirmal is experimental. [STATUS.md](../STATUS.md) is the truth
about what works; this page only gets you to a first program.
Supported build host: x86-64 Linux, Rust/Cargo 1.88, Clang
(`clang` on PATH or `NIRMAL_CLANG`), C dev tools, binutils.
`check`, `fmt`, `lsp`, `new` and `pkg tree/check` need no Clang;
only `build`/`pkg build`/`pkg run` link native code.

## 1. Build the compiler

```sh
cargo build --manifest-path compiler/Cargo.toml --release --offline --locked
N=compiler/target/release/nirmal
"$N" --help
```

## 2. Run the examples

```sh
"$N" check examples/01-hello.nirmal
"$N" fmt --check examples/01-hello.nirmal examples/02-loop.nirmal examples/03-enum-match.nirmal
"$N" build examples/01-hello.nirmal -O2 -o ./hello
./hello; echo "exit=$?"        # ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, exit=42
"$N" build examples/02-loop.nirmal -O2 -o ./loop
./loop; echo "exit=$?"         # exit=15  (1+2+3+4+5)
"$N" build examples/03-enum-match.nirmal -O2 -o ./match
./match; echo "exit=$?"        # exit=42  (84/2 via ਚੋਣ + ਮਿਲਾਨ)
```

The entry function is `ਮੁੱਖ` by default; it returns `ਪੂਰਨ੩੨`
and the shell sees its low eight bits as the exit status.
`ਰੱਖ` is an immutable binding, `ਬਦਲ` a mutable one,
`ਵਾਪਸ` returns, `ਜੇ`/`ਨਹੀਂਤਾਂ` is if/else, `ਜਦਤੱਕ` is while.
More rules: [examples/EXAMPLES-AND-RULES-v0.2.md](examples/EXAMPLES-AND-RULES-v0.2.md)
and [LANGUAGE-RULES.md](LANGUAGE-RULES.md).

## 3. Your own package (offline, local dependencies)

```sh
"$N" new my-app
"$N" pkg tree my-app          # dependency graph, read-only
"$N" pkg check my-app         # validate + write my-app/nirmal.lock
"$N" pkg run my-app; echo "exit=$?"   # ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, exit=42
```

`examples/04-package/` shows a local path dependency
(`app` depends on `ganit`, imported as module `ਗਣਿਤ`):

```sh
"$N" pkg tree examples/04-package/app
# app v0.1.0
# `-- ganit v0.1.0
"$N" pkg run examples/04-package/app; echo "exit=$?"   # exit=42
```

There is no registry and no network fetch — a dependency that
is not already on disk does not exist. Full rules and honest
limits: [PACKAGE.md](PACKAGE.md).

## 4. Editor / LSP

`nirmal lsp` speaks LSP over stdio (JSON-RPC, no network):
diagnostics, hover, go-to-definition, completion (including
member completion after `.`/`::`), document symbols (outline)
and same-document references. Rename, formatting-via-LSP and
cross-file references are **not** implemented and are not
advertised. The VS Code folder `editors/vscode/` currently
provides syntax highlighting only; it does not launch the
server yet. Any generic LSP client can launch it with:

```jsonc
// command: /path/to/nirmal   args: ["lsp"]   filetypes: ["nirmal"]
```

Details and limits: [TOOLING.md](TOOLING.md).

## 5. When something fails

- Diagnostics carry a stable code, a Punjabi message, a hint
  (`ਸੁਝਾਅ:`) and a caret span — read the hint first.
- `pkg build` refusing a stale `nirmal.lock` means package
  contents changed since locking: run `pkg check` to re-lock
  explicitly; the build never silently re-locks.
- A missing-import diagnostic in the editor can be a
  single-document limit: run whole-program `check` with all
  module files to confirm.
