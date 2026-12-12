# Stable release faisla — tayyar checklist (owner layi)

Hun Nirmal **experimental** hai, stable release nahi. Eh file faisla
tayyar rakhdi hai taan ke owner ik vaar vekh ke haan/naa keh sake.
Release owner di marzi bina nahi hovegi.

## Hun di sach halat (2026-12-12)

- Conformance: 127 covered / 6 partial / 2 deferred of 135
  (`docs/CONFORMANCE.tsv`, STATUS.md sach hai).
- Tests: cargo pass, native 22/22, shell 204, 48 QEMU boots PASS
  (worker reports; release vele dobara verify lazmi).
- Bootstrap: emitter subset byte-identical sabit; poore compiler da
  bootstrap proof finish-line vich hai.
- License: Apache-2.0. Koi stable ABI da vaada nahi.

## Release to pehla band karne wale hisse (finish-line)

1. Cross-module generics band.
2. Conformance 4 partial + 4 deferred: band karo, ja wajah likh ke
   deferred rakho (v0.6-20 real MMIO, v0.7-12 locks, v0.7-20 O0/O2,
   v0.10-07 negation corpus; v0.10-01/02/03/17 per-boli verification).
3. Differential known-gap cases band (mismatch 0 barkarar).
4. Per-boli native verification — asal bolan waleyaan ton check;
   eh sirf code naal poora nahi hunda.
5. Poore compiler da bootstrap proof byte-identical.
6. Owner da stable-release faisla (eh file).

## Faisla options (owner chune)

- **A. Experimental rakho:** kam jaari, koi vaada nahi. (Hun di halat)
- **B. Preview release (0.x):** version tag, changelog, "ABI badal
  sakda hai" saaf likho; finish-line 1/3/5 band hon te.
- **C. Stable 1.0:** finish-line saare band + per-boli verification +
  ABI freeze da vaada. Eh sab to vadda vaada hai, jaldi na karo.

Sujhaav: pehla B val vado jad 1/3/5 band hon; C odo jad per-boli
verification vi ho jave. Faisla owner da hai; eh file sirf tayyari hai.

## Chune hoya preparatory faisla (2026-12-12 auto-approve)

Dashboard id 254 approved hoya: best choose karke continue karo.
Chune hoya raah **B. Preview release (0.x) di tayyari** hai — finish-line
1/3/5 band hon te preview tag/changelog tayyar rakho, "ABI badal sakda
hai" saaf likho. Eh sirf tayyari hai: **koi release publish nahi kita
gaya**, stable 1.0 da vaada nahi kita gaya. Publish karna owner di alag
approval naal hi hovega.
