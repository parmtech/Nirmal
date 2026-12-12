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
