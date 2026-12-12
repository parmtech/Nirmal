# Nirmal — Unique Design (owner, 2026-12-12)

Apna design bilkul vakhra: duniya diyaan saariyaan languages ton zyada
behtar, zyada structured, bahut shortcut (chhota code, wadda kam),
bahut tez, ghatt resources, reliability sab ton wadh, safe/security
wala. Har slice ehna principles naal measure hunda hai; number bina
daava nahi.

## Principles

1. **Shortcut = canonical short form + dialect alias, guess nahi.**
   Har concept da ik chhota canonical Gurmukhi naam, naal boli-alias
   (ਹਿੱਸਾਚਲਾਓ = ਵੰਡਚਲਾਓ). Ambiguity hove taan clarify
   ("ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?"), chup-chaap guess kabhi nahi.
2. **Proof hi shortcut hai.** Jo compiler prove kar lave (bounds,
   overflow, partition disjointness), oh code vich likhna hi nahi
   painda — na runtime check, na bookkeeping. Jo prove na hove, oh
   saaf reject ya trap; adhoora daava nahi.
3. **Structured by construction.** Ownership/borrow/partition/DMA
   token — galat program likheya hi nahi ja sakda, test te nahi
   rukda. Safety ghata ke speed kabhi nahi.
4. **Zero-cost, ghatt resources.** Native width, no boxing, no
   runtime, binary ~16 KB jithe Rust ~3.7 MB. Har slice binary/RSS
   number document.
5. **Sirf hardware limitation.** Artificial caps hataye jaande ne;
   bachi hadd hardware/representation di hai te document hundi hai.
6. **Brain + hardware perfect combination.** Sparse event-driven,
   sirf active hisse compute, disjoint tile/core, SIMD proven
   reduction, predictive prefetch — per-part best, combined beast.
7. **Apne hi target beat karo.** Best result target banda hai;
   agla experiment oh ton uppar, number naal (PERFORMANCE.md).

## Slice scorecard (har slice eh nap)

| Nap | Tareeka |
|---|---|
| Code size | same kam da Nirmal vs C vs Rust source bytes |
| Time | min/median, runs, opt level, workload saaf |
| Binary/RSS | bytes, KB |
| Safety | cargo tests, trap fixtures, conformance recount |

## E35 scorecard (partitioned ownership + prefetch, 2026-12-12)

- Code size (4-thread partition fill): Nirmal 1107 B · C 386 B ·
  Rust 445 B — **shortcut hale haar hai sach**: storage declaration,
  chaar spawn + chaar join lines verbose ne. Agla shortcut target:
  spawn/join group form, canonical short, alias naal.
- Time (1M cells x200, 4 thread): Nirmal 0.0132/0.0180s ·
  C 0.0127/0.0168s · Rust atomic 0.1096/0.1876s.
- Binary: Nirmal 16,280 B · C 16,176 B · Rust 3,710,280 B.
- Safety: duplicate partition reject, direct call reject, unmasked
  access reject; cargo suite + fixture exit 42.
- Sparse prefetch: tile-once ਅਗਾਊਂਲਿਆਓ 0.0016/0.0016s — apna
  0.0017s target beat; har-iteration prefetch 0.0055s haar, chhaddeya.

---
# Nirmal unique design — ki vakhra hai, kyon hai

Nirmal kise hor language di nakal nahi hai. Eh ohna gallan da jod hai
jo pehla ikko jagah nahi miliyaan; har vakhri gall da kaaran te saboot
ithe hai. Jo ban chuka hai oh STATUS.md vich hai; eh file design di
pehchaan hai, dawa nahi.

## Vakhri pehchaan

1. **Punjabi pehla, formal pakka.** Source Gurmukhi formal hai
   (deterministic compiler), te natural layer saari Punjabi boliyaan
   samajhdi hai. Do parat alag ne taan ke boli di narmi compiler di
   pakki nu na tode.
2. **Matlab ikko, boli kai.** Canonical meaning registry: har boli/
   alias ikko matlab ID naal judda hai. Sure na hove taan clarification
   "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?" — guess karke galat kam karna banned hai.
3. **Safety proof naal, speed naal.** Check othe hatao jithe static
   proof hai; proof na hove taan trap rakho. Fast + reliable + secure
   + safe ikko vaar, ghatt resources vich wadh results.
4. **Sirf hardware limitation.** Software apni koi hadd nahi laundi;
   jo rok hai oh hardware di hai ya safety/proof di.
5. **Combined beast.** Har hisse vich best-of-best tareeka — scheduler,
   array, divmod, branch, dialect, kernel — alag combination try karke,
   number naal best chuno, phir sab jod ke ikko system.
6. **Apne target beat karo.** Rival C/Rust/Zig bahar wala nap hai;
   asal takkar apne kal de best naal hai. Best labh ke hi agge vado.
7. **Kernel tak ikko boli.** Language to kernel tak ikko design:
   capability MMIO/DMA, ownership, Punjabi shell — hardware nu gall
   aiven karo jiven native Punjabi bande nu samjha rahe ho.
8. **Sach wala record.** Har experiment, haar samet, number naal
   document; bina saboot de dawa nahi. Conformance score agge rakho.

## Jo jaan-bujh ke nahi kita

- Natural Punjabi formal grammar vich nahi paayi (deterministic nahi
  rahega).
- GC/runtime nahi (memory control te determinism layi).
- Apna codegen hun nahi (LLVM rakheya; takkar design vich hai).
- Quantum da jhootha dawa nahi (simulation/prerna test naal hi).

Eh pehchaan hi Nirmal hai: boli di samajh, machine di takat, saboot
di pakki — teeno ikko vaar, koi ik dooje di keemat te nahi.

## Saariyaan vich agge

Ik cheez vich agge te dooji vich pichhe — eh manzoor nahi. Speed,
memory, size, reliability, security, safety, boli samajh, compile/boot
time: har cheez vich agge rehna hai. Jithe pichhe haan, oh gap saaf
likho, combination badlo, dobara napo — jad tak agge na ho jao, try
jaari rakho. Server/cloud vade paimane layi vi ohi rule hai: ghatt
resources, wadh results, har cheez vich agge.

## Drivers vi Nirmal vich

Device drivers vi Nirmal vich likhe jaange — bahar di boli vich driver
te andar Punjabi design, eh jod nahi chalega. Driver da matlab:
capability MMIO/DMA naal hardware nu sidha gall, ownership naal buffer
safety, misuse compile/run te reject, te har driver da test number
(latency, throughput, galti rate). Pehla chhote driver (timer, console,
disk) pakke karo, phir network/GPU val vado; har driver bina saboot de
"chal reha hai" nahi aakhya javega.

## Self-hosting roadmap (compiler Rust bridge sirf temporary)

Har design decision self-hosting dhyaan vich: jo feature Nirmal
vich likheya nahi ja sakda, oh design adhoora hai.

1. Lexer/parser Nirmal vich (text, enum, match — hun mumkin).
2. Checker Nirmal vich (hash map/storage chahida — capability +
   arena pehlan).
3. LLVM IR emitter Nirmal vich (text building, deterministic).
4. Bootstrap proof: stage0 Rust compiler stage1 Nirmal compiler
   banave, stage1 apne aap nu compile karke stage2, stage1/stage2
   output byte-identical — oh hi proof, daava nahi.
5. Rust bridge sirf stage0; har hisse da test number (compile
   time, binary, conformance) PERFORMANCE.md vich.
## Self-hosting — compiler Nirmal vich hi

Hun da compiler Rust vich hai — eh pul (bridge) hai, manzil nahi.
Benchmark number Nirmal de banaye native code de ne, compiler da time
ohna vich nahi gineya janda. Owner order hai: compiler nu Nirmal vich
hi banana shuru karo; jad compiler pura ho jave taan agle test owner
dasange.

Raah: pehla lexer/parser Nirmal vich, phir checker, phir IR emit —
har hisse da output Rust wale naal mel khanda sabit karo (ikko input,
ikko jawab). Jad Nirmal compiler apne aap nu compile karke ohi jawab
deve, odo self-hosting sabit hovegi; us to pehla dawa nahi.
