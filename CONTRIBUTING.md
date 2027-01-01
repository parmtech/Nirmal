# Nirmal vich yogdaan — ਨਵੇਂ ਬੰਦੇ ਲਈ ਰਾਹ

> **#488 build update.** Use the [Linux x86-64 pure kit](README.md#run-the-example)
> and [native tests](README.md#reproduce-the-tests). Stage0 commands, Cargo,
> Clang paths, LSP, packages and historical test counts below apply to the
> archived compiler at `48bd34b`. They are not current acceptance evidence.
> Contribution and approval rules still apply.

ਪੰਜਾਬੀ ਵਿੱਚ ਸੌਖਾ ਨਿਯਮ: ਪਹਿਲਾਂ ਸੱਚ ਪੜ੍ਹੋ, ਫਿਰ ਛੋਟਾ ਕੰਮ ਲਓ, test ਨਾਲ ਸਾਬਤ ਕਰੋ।

## Pehle 30 minute

1. [STATUS.md](STATUS.md) parho — ki baneya, ki adhoora, ki sirf design.
   Spec files history ne; takraav hove taan STATUS sach hai.
2. README wala sum42 example chalao (jawab 42), phir
   [ਸਲਾਮ](kernel/greet.nirmal) chalao.
3. `cargo test --manifest-path compiler/Cargo.toml --offline --locked`
   chalao. Kernel kam hai taan pure-kit build ton baad
   `results/gen2/nirmal-self kernel-smoke results/gen2 results/kernel-native`
   (QEMU chahida hai, 32 boot tests).
4. Ik chhota issue/kam chuno. Wadda badlav pehla chhote hisseyaan vich todo.

## Rules jo nahi todne

- **Teen layer alag:** formal Gurmukhi compiler, natural Punjabi layer,
  kernel/OS. Natural boli grammar vich na pao.
- **Dialect:** duniya bhar di Punjabi de saare roop samajhne ne; ikko gall
  de saare tareeke ikko canonical matlab den. Sure na hove taan
  clarification — "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?" — guess karke act karna banned hai.
- **Performance:** speed/memory/power/reliability pehle. Benchmark bar
  C/Rust/Zig hai; bina number de koi speed claim nahi
  ([docs/PERFORMANCE.md](docs/PERFORMANCE.md)).
- **Research:** nava tareeka apply karna hai taan hypothesis → prototype →
  measure → faisla document ([docs/RESEARCH.md](docs/RESEARCH.md)).
- **Galti Punjabi vich:** nava error = stable code + Punjabi wajah +
  ਸੁਝਾਅ + fixture test ([docs/DIAGNOSTICS.md](docs/DIAGNOSTICS.md)).
- **Conformance:** nava feature = `docs/CONFORMANCE.tsv` vich case +
  evidence. Score sirf STATUS vich; hor jagah number na likho (stale hunda hai).
- **Push to pehla:** apni branch da diff current main naal check karo;
  doosre da code overwrite na karo. Chhota PR, saaf message, test saboot.

## Kam kithe hai

| Hissa | Jagah | Pehla parho |
| --- | --- | --- |
| Compiler | `compiler/src/` | `docs/PROTOTYPE.md` |
| Kernel | `kernel/` | `kernel/README.md`, `kernel/SCHEDULER.md` |
| Boli/dialect | `docs/spec/NATURAL-PUNJABI-v0.9.md` | v0.10 coverage |
| Tooling | formatter/LSP plan | `docs/TOOLING.md` |
| Performance | benchmarks | `benchmarks/README.md` |

## PR checklist

- [ ] Test chalaye, number/result PR vich likheya
- [ ] STATUS/CONFORMANCE update je sach badleya
- [ ] Nava claim hai taan benchmark saboot naal
- [ ] Punjabi wajah/sujhaav je nava error add kitta
- [ ] Diff sirf apne kam da hai, doosre da code nahi chhedeya

## Forward blueprint and progress

Read the [frozen Forward Blueprint v1](docs/roadmap/FORWARD-BLUEPRINT-v1.md)
and [repository worker instructions](AGENTS.md). Record milestone work in the
[append-only progress ledger](docs/roadmap/progress/README.md); the blueprint
never replaces STATUS, CONFORMANCE or the existing verification rules.

ਹਰ ਵਰਕਰ ਵੱਖਰੀ ਬ੍ਰਾਂਚ ਉੱਤੇ ਕੰਮ ਕਰੇ। ਮੀਲਪੱਥਰ ਦਾ ID, ਹੋਇਆ ਕੰਮ,
ਬਾਕੀ ਕੰਮ ਤੇ ਟੈਸਟਾਂ ਦਾ ਸਬੂਤ ਨਵੀਂ ਐਂਟਰੀ ਵਿੱਚ ਲਿਖੇ। ਡਰਾਫਟ PR ਬਣਾ ਕੇ
ਮਾਲਕ ਦੀ ਸਮੀਖਿਆ ਦੀ ਉਡੀਕ ਕਰੇ। ਆਪਣੇ ਆਪ ਮਰਜ ਨਾ ਕਰੇ। ਮੂਲ ਬਲੂਪ੍ਰਿੰਟ
ਤੇ ਪੁਰਾਣੀਆਂ ਐਂਟਰੀਆਂ ਨਾ ਬਦਲੇ। [Review rules](AGENTS.md) ਵੀ ਪੜ੍ਹੋ।

For international use cases, safety evidence, performance comparisons and
target qualification, see the [global profiles proposal](docs/roadmap/GLOBAL-PROFILES-v1.md).
