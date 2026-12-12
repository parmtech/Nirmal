# Nirmal v0.2 — Example-driven language rules
Status: draft RFC, par **examples hun compile hunde ne** — Example 1 = `compiler/tests/fixtures/sum42.nirmal` (exit 42), Example 2 = `loop15.nirmal` (exit 15), Example 3 = `short-circuit.nirmal` (exit 0/1/7); sab `manifest.tsv` vich evidence naal ne.

ਪੰਜਾਬੀ ਵਿੱਚ: ਹੇਠਾਂ ਤਿੰਨ ਮਿਸਾਲਾਂ ਹਨ — ਜੋੜ, ਗਿਣਤੀ ਵਾਲਾ ਚੱਕਰ (loop), ਤੇ ਫ਼ੈਸਲਾ (ਜੇ/ਨਹੀਂਤਾਂ)। ਹਰ ਮਿਸਾਲ ਦੇ ਹੇਠਾਂ ਉਸ ਦਾ ਨਿਯਮ ਤੇ ਉਮੀਦ ਵਾਲਾ ਜਵਾਬ ਲਿਖਿਆ ਹੈ। ਨਵਾਂ ਬੰਦਾ ਪਹਿਲਾਂ ਇਹ ਤਿੰਨੇ ਚਲਾ ਕੇ ਵੇਖੇ, ਫਿਰ [ਸਲਾਮ](../../kernel/greet.nirmal) ਨਾਲ ਲਿਖਤ (text) ਸਿੱਖੇ।

Extends LANGUAGE-RULES.md v0.1 without silently changing its semantics.

## Example 1: arithmetic and immutable bindings
```text
ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ ਅ + ਬ;
}
ਕੰਮ ਪਰਖ() -> ਪੂਰਨ੩੨ {
    ਰੱਖ ਨਤੀਜਾ = ਜੋੜ(20, 22);
    ਵਾਪਸ ਨਤੀਜਾ;
}
```
Expected: 42. Rules: parameters have declared types; local inference uses the return type; immutable bindings cannot be reassigned; integer overflow traps. Unsuffixed integer literals take an unambiguous contextual integer type, otherwise default to signed 32-bit if representable; out-of-range literals are diagnostics.

## Example 2: loops and mutable state
```text
ਕੰਮ ਜੋੜਤੋੜ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= 5 {
        ਕੁੱਲ = ਕੁੱਲ + ਗਿਣਤੀ;
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ;
}
```
Expected: 15. Rules: conditions must be boolean; while checks before each iteration; assignment requires a mutable binding and compatible type; block-local names do not escape; break exits nearest loop and continue reevaluates its condition.

## Example 3: decisions and short circuit
```text
ਕੰਮ ਸੁਰੱਖਿਅਤਵੰਡ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਜੇ ਬ != 0 && ਅ / ਬ > 0 {
        ਵਾਪਸ 1;
    } ਨਹੀਂਤਾਂ {
        ਵਾਪਸ 0;
    }
}
```
Expected: (10,0) returns 0 without division; (10,2) returns 1; (-10,2) returns 0. Rules: && evaluates left first and skips right if false; integer division truncates toward zero; division by zero and signed minimum divided by -1 trap if evaluated. The function is not a general safe division API; name is illustrative.

## Proposed conformance cases
| Case | Expected |
|---|---|
| Example 1 | 42 |
| Reassign ਰੱਖ binding | Static error |
| Example 2 | 15 |
| Numeric value as condition | Static error |
| Example 3 (10,0) | 0, no division |
| Evaluated 10/0 | Runtime trap |
| 2147483647 + 1 as signed 32-bit | Runtime trap (or equivalent compile-time diagnostic for constant expression, pending RFC) |
| Missing return in non-unit function | Static error |
| Gurmukhi and ASCII digits in one literal | Lexical error |
| ਰੋਕ outside a loop | Static error |

## Next decisions
Specify integer widths and keyword spellings; arrays/slices and bounds; ownership, lifetime and aliasing; module visibility; ABI and freestanding behavior. Machine-readable fixtures ban chuke ne (`compiler/tests/fixtures/manifest.tsv`); navein cases othe hi add karo, sirf doc vich nahi. No performance or memory-safety claim is established by these examples.
