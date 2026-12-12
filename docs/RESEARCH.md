# Nirmal research-apply log — researched systems, apply/test/document

Owner rule: jo duniya vich sab to capable researched system/strategy hai,
oh Nirmal vich **apply karke test karo, number naal document karo** —
best performance strategy hi rakho, baaki wajah likh ke chhaddo.
Benchmark bar C/Rust/Zig hai ([PERFORMANCE.md](PERFORMANCE.md));
research us bar to uppar jaan da rasta hai, shortcut claim nahi.

ਪੰਜਾਬੀ ਵਿੱਚ: ਪਹਿਲਾਂ ਪੜ੍ਹੋ, ਫਿਰ ਛੋਟਾ ਤਜਰਬਾ ਕਰੋ, ਫਿਰ number ਵੇਖ ਕੇ
ਫ਼ੈਸਲਾ ਕਰੋ। ਬਿਨਾਂ ਤਜਰਬੇ ਦੇ ਕੋਈ ਚੀਜ਼ ਨਾ ਅਪਣਾਓ, ਨਾ ਰੱਦ ਕਰੋ।

## Pipeline (har research item ehna kadmaan to langhega)

1. **Intake:** system/paper da naam, ik line vich oh ki karda hai,
   Nirmal de kehde hisse nu fayda (compiler/kernel/dialect/tooling).
2. **Hypothesis:** "eh strategy X metric nu Y behtar karegi" — pehla likho.
3. **Prototype:** sab to chhota version, alag branch/PR, maujuda test
   suite (cargo + 48 boots + conformance guard) pass lazmi.
4. **Measure:** PERFORMANCE protocol — runtime/memory/size/compile,
   C/Rust/Zig bar naal tulna, reliability ghate taan reject.
5. **Faisla document:** rakheya/chhaddeya + number + wajah is file vich.
   Chhaddeya vi record rahe — teacher ohi hai.

## Candidate systems (research queue)

| System / strategy | Ki sikheya ja sakda | Nirmal vich test |
| --- | --- | --- |
| seL4 (formally verified microkernel) | capability security, proof-oriented design | typed MMIO capability (PR #15) nu wadda karo; invariant test likho, proof baad vich |
| CHERI (capability hardware) | pointer = capability, bounds hardware vich | software capability model hun; hardware aave taan backend ready |
| Rust ownership/borrow | zero-cost safety | v0.4 borrow subset (PR #13) — runtime cost napo, zero sabit karo |
| Zig comptime + explicit allocator | compile-time kam, lukeya allocation nahi | comptime-style constant fold; allocator hamesha dikhe |
| eBPF verifier | chhota program pehla verify, phir kernel vich tez | dialect intent / driver chhota code verify-karke-chalao model |
| io_uring | syscall batching, kam context switch | kernel I/O ring experiment, boot/shell latency napo |
| Erlang/OTP supervision | galti te restart, pura system na digge | kernel task supervision: task mare taan restart, 48 boots vich test |
| Arm MTE / pointer tagging | memory galti hardware pakde | software tag experiment; cost napo |
| WASM sandbox | portable, capability-only imports | natural-layer intent sandbox model; speed cost napo |
| LLVM passes (LTO/PGO/BOLT) | profile naal code layout tez | PGO/BOLT benchmark E-suite vich, number naal |
| Formal methods (TLA+/model check) | scheduler/IPI protocol galti pehla pakdo | IPI/TLB protocol model-check, ack bounded sabit |
| Fuzzing (libFuzzer/AFL style) | galat input te crash nahi | compiler + syscall fuzz CI (bharosa queue) |

## Quantum — sach naal

- Quantum computer aam program tez nahi karda. Grover/Shor warge
  algorithm khaas masle layi ne; kernel/compiler/dialect layi hun
  **koi quantum speedup claim nahi, koi quantum hardware target nahi.**
- Jo hun apply ho sakda hai:
  1. **Post-quantum-ready signing:** package/release signature algorithm
     badlan jog rakho (agility), taan ke kal nu PQC te ja sakiye bina
     format tode. Test: signature verify purana+nava dono.
  2. **Quantum-inspired optimization:** simulated annealing / QAOA-style
     khoj sirf offline design khoj layi (scheduler policy, register
     allocation tuning) — jawab hamesha classical test naal parkho.
     Runtime vich koi "quantum" naam da jaadu nahi.
  3. **Randomness quality:** kernel entropy source test (statistical),
     chahe source jo vi hove — number naal, naam naal nahi.
  4. **Future interface:** je kal quantum accelerator aaya, oh ik
     capability-service wangu juddega (typed intent, validated args) —
     formal compiler us to alag rahega, teen-layer rule ohi.
- Research item bane taan pipeline ohi: hypothesis, prototype,
  C/Rust/Zig bar naal number, faisla document. Naam vadda hon naal
  strategy best nahi ban jandi; number bananda hai.

## Faisla log (rakheya / chhaddeya)

| Tarih | Item | Faisla | Saboot |
| --- | --- | --- | --- |
| 2026-12-12 | LLVM backend | rakheya | E1: C de ~10% andar trap samet, size sab to chhota |
| 2026-12-12 | Apna codegen | chhaddeya | saal lagange, fayda sabit nahi; takkar design vich hai |
| 2026-12-12 | GC/runtime | chhaddeya | deterministic + memory control owner focus de khilaf |
| 2026-12-12 | Natural Punjabi grammar vich | chhaddeya | compiler deterministic nahi rahega; alag layer hi sahi |
| 2026-12-12 | Quantum runtime claim | chhaddeya | aam kam layi speedup sabit nahi; PQC-agility rakhi |

Nava faisla aave taan ik line is table vich + experiment number
PERFORMANCE.md vich. Bina saboot de faisla is log vich nahi aavega.
