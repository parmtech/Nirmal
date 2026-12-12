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

## Quantum simulation — classical vich nakal (owner direction)

Quantum asal hardware te sidha nahi lagda, par **classical machine vich
ohdi simulation/nakal** karke aisa system ban sakda hai jo ohde wangu
behave kare — superposition wali soch (kai jawab ikko vaar parkho),
interference wali chhant (galat raah katto, sahi raah vadhao),
entanglement wali judai (ik faisla dooje nu bandhe). Je eh nakal asal
kam vich wadhiya perform kare, hor wadhiya; na kare taan number likh ke
chhaddo. Naam "quantum" hon naal speed nahi aundi — algorithm te
hardware da best use hi speed dinda hai.

### Simulation tareeke (har ik da kharcha saaf)

| Tareeka | Ki karda hai | Kharcha / hadd | Nirmal test |
| --- | --- | --- | --- |
| State-vector | saare 2^n amplitude rakho | memory exponential; ~30 qubit to agge aam machine rukdi hai | chhote n te sahi jawab parkho; memory napo |
| Stabilizer/Clifford | khaas gate set polynomial vich | har circuit nahi chalda | je masla Clifford vich aave, eh sab to sasta |
| Tensor network / MPS | judai (entanglement) ghatt hove taan compress | zyada judai = kharcha phat da hai | bond dimension vs galti vs time napo |
| Amplitude / Monte Carlo | sample karke andaza | andaza hai, pakka jawab nahi | galti di hadd likho; destructive kam te banned |
| Quantum-inspired classical | annealing, parallel tempering, population search | classical hi hai, jaadu nahi | scheduler/policy khoj vich C/Rust/Zig bar naal napo |

Sach: simulation asal quantum to tez hon da claim nahi hai. Fayda eh hai
ke **soch da tareeka** — kai candidate ikko vaar, interference wali
chhant, judde faisle — classical algorithm nu behtar bana sakda hai,
khaas karke khoj/optimization te dialect matlab chunan vich (kai boli
candidate, context naal sahi wala vadhe, galat katte; sure na hove taan
clarification — ohi rule).

### Hardware da best use, ghatt resources, wadh results

- **Memory pehla:** amplitude float32 vs float64 galti nap ke chuno;
  sparse/bitset representation jithe zero zyada hon; cache-line hisaab
  data rakho. Ghatt memory = cache vich fit = tez.
- **SIMD/vector:** ikko operation kai amplitude te — LLVM auto-vectorize
  sabit karo IR/asm vekh ke, andaza nahi.
- **Parallel:** core hisaab kam vando, lock-free, per-CPU data (kernel
  vich baneya hai) — synchronization kharcha napo.
- **Precision budget:** har experiment vich galti di hadd pehla likho;
  zyada precision bina lod de = resources barbaad.
- **Chhota binary, chhota text:** E1/E3 wali takat rakho; simulation
  library vi size budget vich rahe.

### Experiments queue (wadhiya tests document karo)

- Q1: state-vector chhota prototype (n=10..24), time/memory har n te,
  C/Rust/Zig ikko kam naal tulna. Exponential diwaar kithe aundi hai, likho.
- Q2: tensor/MPS vs state-vector ikko masle te — bond dimension, galti,
  time, memory chaar number.
- Q3: quantum-inspired annealing vs aam hill-climb scheduler policy khoj
  vich — jawab quality + time, checksum parkho.
- Q4: dialect candidate chhant interference-style scoring naal vs aam
  ranking — sahi matlab chunan di accuracy, clarification rate, time.
  Galat execution rate zero hi rehna hai.
- Q5: float32 vs float64 amplitude — galti vs speed/memory faisla.

Har Q experiment da result is file de faisla log + PERFORMANCE.md vich
number naal aavega. Wadhiya result agge use hovega; kamzor result wajah
samet record rahega taan ke dobara ohna raah na turiye.

## Non-tech best techniques — replicate/simulate/test (owner)

Duniya diyaan best techniques sirf tech vich nahi hundiyaan. Jo tareeka
kise hor khetar vich sab to wadhiya sabit hoya hai, ohdi **nakal/simulate
karke Nirmal vich test karo**; number wadhiya aave taan rakho te document
karo, na aave taan wajah likh ke chhaddo. Misaal sirf misaal hai —
saboot hamesha apna test hai.

| Khetar / technique | Asal gall | Nirmal vich nakal | Test / number |
| --- | --- | --- | --- |
| Aviation checklist + CRM | galti yaad te nahi, list te rukdi hai; chhota banda vi rok sakda hai | PR checklist, conformance guard, clarification rule | checklist bina merge hoye PR gino; galti rate |
| Toyota andon / kaizen | line roko jado galti dikhe, chhota sudhaar roz | CI fail = rukna, har round ik chhota experiment | fail to theek hon da time; sudhaar/round |
| F1 pit stop | har bande da ik kam, practice naal second ghatde ne | worker queue vakh-vakh, taiyaar script/tool | kam da time pehla/baad |
| Sports periodization | zor te aaram da chakkar, overtrain nahi | benchmark garam/thanda cache alag napo; load test chakkar vich | thanda vs garam number farak |
| Music deliberate practice | kamzor hisse te zor, pura geet dobara nahi | sab to holi workload te experiment (branch/divmod/array) | kamzor metric da gap ghatna |
| Kheti crop rotation | ikko zameen thakdi hai, badal-badal ke boo | cache/memory layout badal ke test; ikko pattern te na phaso | vakh workload te jeet barkarar hai? |
| Rasoi mise en place | sab taiyaar pehla, phir tez kam | taiyaar fixture/toolchain, compile cache | setup time, compile time |
| Fauj OODA loop | vekho-samjho-faisla-karo, tez chakkar jeetda hai | diagnostics tez, experiment chakkar chhota | galti to faisle tak time |
| Architecture load path | bojh sidha neeh tak, vichkar kamzor kadi nahi | data layout/cache line, zero-cost abstraction | memory bandwidth, size |
| Shikaar/khed strategy | dushman di chaal pehla socho | fuzzing, adversarial input, dialect ambiguity test | crash/galti rate zero rehna |

Rule: non-tech misaal nu naam layi na varton. Pehla Nirmal vich chhota
roop banao, phir C/Rust/Zig bar ya purane tareeke naal number tulna karo,
phir faisla log vich likho. Je number nahi, taan oh sirf kahani hai —
kahani document nahi bandi.

## Inspiration — alchemy / light / photons / mind (owner)

Eh prerna hai, physics da claim nahi. Har principle nu pehla Nirmal de
kam vich badlo, phir test naal parkho; number wadhiya aave taan rakho,
na aave taan prerna sirf kahani rehndi hai, document nahi bandi.

| Prerna | Principle | Nirmal vich roop | Test / number |
| --- | --- | --- | --- |
| Alchemy: solve et coagula | pehla todo, phir jodo | compiler pipeline: parse → check → IR → native; har stage alag parkho | stage time alag napo; galti kehde stage te pakdi |
| Alchemy: transmutation | kachhi cheez pakki bane, keemat vadhe | source → optimized native; dialect boli → canonical matlab | size/speed pehla-baad; matlab sahi rate |
| Alchemy: prima materia | ikko mool to sab bane | canonical meaning registry; ikko AST to sab target | nava target add karan da kam/time |
| Light: interference | sahi raah vadhe, galat katte | candidate scoring (dialect, optimization khoj) | sahi chunav accuracy, clarification rate |
| Light: superposition | kai sambhavna ikko vaar | parallel candidate/annealing population | jawab quality vs time |
| Photons: ghatt bojh, tez safar | halka packet, sidha raah | chhota binary, cache-fit data, zero-copy | size, cache miss, boot time |
| Light: spectrum | ikko roshni, kai rang alag karo | ikko source, vakh target/profile (O0/O2, kernel/hosted) | har profile da number alag |
| Mind: attention | zaroori te zor, baaki chhaddo | hot path optimize, cold path simple rakho | hot workload gap C/Rust/Zig naal |
| Mind: memory consolidation | neend vich yaad pakki hundi hai | offline khoj/profile (PGO, annealing) background vich, runtime halka | profile naal speed farak |
| Mind: prediction | agla kadam pehla andaza, galat hove taan sudharo | branch/layout prediction, prefetch; galat andaza mehnga na hove | prediction sahi rate, galti keemat |
| Mind: clarification | samajh na aave taan puchho | "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?" — guess banned | galat execution zero, clarification rate |

Sach wala rule ohi hai: prerna naam layi nahi, kam layi hai. Je test
number na deve, taan oh principle is table vich prerna hi rahega,
strategy nahi banega.

## Quantum entanglement inspired experiments (owner)

Entanglement da matlab: do hisse aina judde hon ke ik da haal dooje
bina dasseya na ja sake. Classical nakal vich eh **judde faisle** ne —
ik badlav dooje nu bandhda hai. Prerna hai, asal quantum da claim nahi;
har experiment number naal parkheya javega.

| Experiment | Entanglement gall | Nirmal nakal | Napna ki hai |
| --- | --- | --- | --- |
| QE1 Bell-pair correlation | judde jode da jawab hamesha mel khanda hai | do task/process ikko invariant rakhan, ik badle dooja aap sudhre | invariant tode bina badlav rate, time |
| QE2 Teleportation analogy | haal bhejna bina cheez bheje, pehla judai + chhota sandesh | state transfer: pehla shared context, phir sirf farak (delta) bhejo | bheje byte vs pura state, sahi rate |
| QE3 Entanglement swapping | judai ik jode to dooje tak | capability/ownership transfer bina copy | transfer time, copy byte zero sabit |
| QE4 Monogamy | ik hisse di judai hadd vich hai | ik resource ikko malik (borrow exclusive) | takraav reject rate, galti zero |
| QE5 Area law / MPS | judai hadd te nirbhar, andar nahi | tensor/MPS compress jithe judai ghatt | bond dimension, galti, memory, time |
| QE6 Measurement collapse | napde hi kai sambhavna ik jawab | candidate chhant ke ik matlab, sure na hove taan clarification | sahi chunav, clarification rate |
| QE7 No-cloning | anjaan haal di nakal nahi ban sakdi | move semantics: maliki ikko, copy rok | copy reject test, runtime cost zero |

Rule ohi hai: je nakal asal kam vich tez/surakhit sabit hove taan rakho
te PERFORMANCE.md vich number likho; na hove taan wajah likh ke chhaddo.
Entanglement naam layi nahi, judde faisle sahi rakhan layi hai.

## Proactive principles queue (owner bina kahe vi labho)

Nava principle labhna vi kam hai, owner de kehn di wait nahi karni.
Har principle pehla ithe likho, phir chhota test, phir number naal
faisla. Jo pehla hi parkheya gaya hai ohda result PERFORMANCE.md vich hai.

| Principle | Kithe fayda | Pehla test |
| --- | --- | --- |
| RCU (read-copy-update) | read-heavy shared data bina lock | lexicon/scheduler read cost vs lock |
| Work-stealing | khaali core kam chori kare, load barabar | 2 CPU job distribution time |
| NUMA-aware placement | data usi core de nede jithe kam hai | per-CPU data locality napo |
| Huge pages | TLB miss ghatt | boot/kernel mapping TLB miss count |
| False-sharing bachao | ik cache line te do core na ladhan | padded vs unpadded atomic (E19 padded ~4× tez sabit) |
| Arena/pool allocator | ikko vaar saaf, malloc kharcha nahi | arena 0.0017 vs malloc 0.0022 sabit, hor jagah try |
| Memoization | ikko hisaab dobara nahi | Collatz memo 10.8× sabit, hor function te try |
| Bitmap scheduler | bit operation naal agla task | bitmap heap to 13× sabit, kernel vich laago test |
| Branchless select | branch galat andaza mehnga | branchless 0.0505 vs 0.0695 sabit |
| SoA layout | cache vich sirf lod da data | SoA+freelist jod 3.71–4.63 vs 33.58–34.28 ns/iter sabit |

## Completely out of box soch (owner)

Box to bahar sochna matlab purani hadd nu sawal karna: "eh hamesha aiven
hi kyon?" Har out-of-box khayal pehla ithe likho, phir chhota test;
number wadhiya aave taan strategy bane, na aave taan khayal record rahe.
Pagal khayal mana nahi hai — bina test da dawa mana hai.

Sawal jo har hisse te puchho:
- Je eh hissa hi na hove taan ki hovega? (zero-cost, hata ke napo)
- Je ulta kar diye? (data code bane, code data bane; compile time te
  kam kar do taan runtime khaali rahe)
- Je sab pehla hi taiyaar hove? (precompute, table, profile offline)
- Je galti ho hi na sake? (type/proof naal galat haal banan hi na deo)
- Je boli hi interface hove? (Punjabi vich daso, machine samjhe —
  clarification naal, guess bina)
- Je hardware nu sidha gall kariye? (MMIO/DMA capability, vichkarli
  parat ghatt, safety proof naal)
- Je ikko cheez kai kam kare? (canonical matlab to code, doc, test,
  dialect sab bane)

Out-of-box khayal queue: compile-time sab kuch (comptime vadda), data-
oriented kernel, proof-carrying binary, dialect-first shell to pura OS
control, self-tuning offline profile jo runtime nu halka rakhe.
Har khayal da pehla test chhota rakho; vadda khayal, chhota saboot,
phir vadda kadam.

## Brain approach — implementation (owner)

Dimaag wali soch nu Nirmal vich laago karna: prerna nahi, implementation
queue hai. Har approach da chhota roop banao, test karo, number rakho.

| Brain approach | Implementation Nirmal vich | Test / number |
| --- | --- | --- |
| Attention (zor kithe) | hot path profile naal labho, othe optimize; cold path simple | hot workload time, code size |
| Working memory (chhoti, tez) | cache-fit data, register-friendly loop, arena | cache miss, ns/op |
| Long-term memory (pakki, holi) | canonical registry, conformance record, faisla log | lookup time, record sahi rate |
| Prediction (andaza + sudhaar) | branch/layout/prefetch andaza; galat hove taan sasti wapsi | sahi rate, galti keemat |
| Plasticity (sikho, badlo) | offline profile to layout/scheduler policy badlo | profile pehla/baad farak |
| Sleep consolidation | background annealing/PGO, runtime halka | offline time vs runtime jeet |
| Sparse coding (ghatt signal, pura matlab) | bitset/sparse data, dialect alias to canonical ik ID | memory, sahi matlab rate |
| Inhibition (rokna vi kam hai) | trap/proof/clarification — galat raah band | galat execution zero |
| Chunking (tukdeyaan vich yaad) | module ikai, chhote function, ik kam ik jagah | compile time, galti labhan time |
| Dual process (tez andaza, hola pakka) | tez candidate scoring, phir deterministic validation | jawab time + sahi rate dono |

Rule: dimaag di nakal naam layi nahi; je implementation tez/surakhit
sabit hove taan rakho, na hove taan wajah likho. Deterministic validation
hamesha aakhri faisla karegi — andaza kam tez kare, galat kam nahi.

## World best tech — experiment number naal (owner)

Duniya di best technology labho, Nirmal vich experiment karo, number
likho. Naam vadda hon naal tech best nahi bandi; apne test da number
hi faisla karda hai. Har entry: tech, kithe best hai, apna experiment,
number, faisla rakheya/chhaddeya.

| Tech | Kithe best | Apna number (sach) | Faisla |
| --- | --- | --- | --- |
| LLVM codegen | native optimization | C de ~10% andar trap samet, size sab to chhota | rakheya |
| Rust borrow model | zero-cost safety | ownership/borrow chal reha, conformance 122/130 | rakheya |
| Zig comptime soch | compile-time kam | proof naal check hatao, array reduction ~5.4× | rakheya (soch) |
| seL4 capability | kernel security | capability MMIO/DMA misuse reject | rakheya (model) |
| eBPF verifier soch | load-time proof | static proof te trap hatao, proof na hove trap | rakheya (soch) |
| io_uring soch | async IO ghatt syscall | ring push+pop 2.07–2.72 ns/op | try jaari |
| Erlang supervision | fault tolerance | process isolation/restart design | queue |
| Arm MTE | memory tagging safety | target ARM aave taan parkho | queue |
| PGO/BOLT | profile optimization | toolchain theek karke napna baki | queue |
| Annealing/tensor khoj | vaddi khoj sasti | anneal 1.76–4.49 ms vs naive 14.7–37.5 ms | rakheya offline |
| Bitmap scheduler | bit naal agla task | heap to ~13× tez | rakheya |
| SoA layout | cache fayda | SoA jod 3.71–4.63 vs 33.58–34.28 ns/iter | rakheya |

Nava world-best tech mile taan pehla is table vich entry, phir chhota
experiment, phir number naal faisla. Bina apne number de koi tech
"best" nahi aakhi javegi.

## Duniya de best systems — sudhaar karke agge (owner)

Best system di nakal kaafi nahi; ohdi kamzori labh ke **sudhaar** karo,
phir Nirmal har cheez vich agge rakho. Har system layi: ki best hai,
kamzori ki hai, Nirmal sudhaar ki hai, test number ki hai.

| System | Best gall | Kamzori | Nirmal sudhaar |
| --- | --- | --- | --- |
| Linux kernel | har hardware, vadda ecosystem | vadda, C safety haath vich | chhota kernel, capability+ownership, Punjabi shell |
| seL4 | formal proof security | sikhan vich aukha, ecosystem chhota | proof soch + boli samajh, diagnostics Punjabi |
| Rust | zero-cost safety | sikhan da bojh, binary vadda | ohi safety, chhota binary (15.9 KB), Punjabi error |
| C | sidha hardware, tez | safety programmer te | hardware takat + proof/trap safety |
| Zig | saaf, explicit allocator | ecosystem naujawan | explicit soch + dialect/canonical matlab |
| Erlang/OTP | fault tolerance, supervision | raw speed ghatt | supervision soch + native speed |
| io_uring | async IO tez | sirf Linux, complexity | ring model kernel vich, capability naal |
| WASM | sandbox portability | native speed to pichhe | sandbox soch, native execution |

Rule: sudhaar da dawa sirf apne test number naal. Jithe hale pichhe
haan oh gap saaf likho (STATUS/PERFORMANCE), combination badlo, dobara
napo. Har cheez vich agge rehna target hai, ikko vich jeet kaafi nahi.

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
| 2026-12-12 | Reversible/time-travel execution | sparse te rakheya, dense te chhaddeya | E31: sparse undo ~1.3x snapshot ton, dense undo haar gaya |
