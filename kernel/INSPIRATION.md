# Inspiration experiments — alchemy / light / photons / mind

Owner direction (2026-12-12): simulate/test principles from
alchemy, light, photons and mind; document with numbers.
Hosted models (`bench_inspiration.c`), two runs.

## 1. Photon interference → double hashing

Two hash waves cancel collisions like destructive interference.
530 keys, 4096 slots, 2M lookups:

- Single-wave (linear probing): 1.35–1.65 ns/lookup, 166,068 probes
- Interference (double hashing): 1.36 ns/lookup, 158,518 probes

Fewer probes (−4.5%) but no time win at this load factor; the
second hash costs what the saved probes earn. Verdict: keep in
mind for the lexicon hash table if load factor rises past ~50%;
not adopted now. This is the classic double-hashing result —
inspiration confirmed the known optimum, did not beat it.

## 2. Mind attention spotlight → bursty-task boost

Recently-run task keeps a decaying attention boost; during its
burst the spotlight returns to it every third tick.

- WRR: burst-wait 95,000, max lag 30,001
- Attention: burst-wait **63,497 (−33%)**, max lag 33,162 (+10%)

Real trade: responsiveness for the attended task bought with
fairness. Not adopted into the tick policy (fairness is the
kernel's contract); candidate for an explicit interactive class
where the user has *chosen* attention, like a focused window.

## 3. Alchemy staged transmutation → staged passes

Calcination/dissolution/coagulation as three sweeps over 64 KiB
vs one fused sweep, identical checksum:

- Staged: **44.3–44.4 ms**
- Fused: 120.9–152.1 ms

Staged wins ~3× because each simple sweep vectorizes; the fused
loop's multiply-add dependency chain does not. Lesson adopted as
a design rule: simple staged passes over data beat clever fused
loops when the compiler can vectorize each stage — relevant to
future buffer/file transforms in the kernel.

## Rule

Inspiration proposes, measurement disposes. Each principle above
was simulated, numbered, and either adopted as a rule (staged
passes), parked with its condition (interference hashing), or
rejected for the tick path with its trade quantified (attention).
