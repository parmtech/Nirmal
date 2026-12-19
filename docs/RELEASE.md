# Stable release faisla — tayyar checklist (owner layi)

Hun Nirmal **experimental** hai, stable release nahi. Eh file faisla
tayyar rakhdi hai taan ke owner ik vaar vekh ke haan/naa keh sake.
Release owner di marzi bina nahi hovegi.

Versioning/stability policy Ramanpreet ne **2026-12-19 nu approve**
kiti hai; published policy `docs/STABILITY.md` hai. Policy publish
hona stable release da vaada nahi hai. `1.0.0` layi STABILITY.md
mutabik **full conformance** lazmi hai — partial/deferred row,
scoped-out samet, 1.0.0 nu rokda hai. C ABI stability source
stability ton alag owner declaration hai.

## Hun di sach halat (2026-12-12)

- Conformance (main `c8d6f647`, 2026-12-19 recount):
  141 covered / 7 partial / 0 deferred of 148
  (`docs/CONFORMANCE.tsv`, STATUS.md sach hai). Policy row
  v0.11-06 owner approval ton baad, merged-policy evidence
  verify karke hi covered hovegi.
- Tests: cargo pass, native 22/22, shell 204, 48 QEMU boots PASS
  (worker reports; release vele dobara verify lazmi).
- Bootstrap: emitter subset byte-identical sabit; poore compiler da
  bootstrap proof finish-line vich hai.
- License: Apache-2.0. Koi stable ABI da vaada nahi.

## Release to pehla band karne wale hisse (finish-line)

1. Cross-module generics band.
2. Conformance saare partial band karo (STABILITY.md: 1.0.0 layi
   koi partial/deferred nahi chalega): v0.6-20 real-device MMIO,
   v0.10-01/02/03/07/17 per-boli native-speaker verification,
   v0.11-06 policy merged evidence.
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
