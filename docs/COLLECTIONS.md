# C13 Hashmap / Collections

`compiler/selfhost/collections.nirmal` — Nirmal vich likhya, stage0
naal build hunda hai, exit 42 parkh (`compiler/tests/native.rs`
selfhost loop). Compiler da symbol table isse te khada hovega;
`checker.nirmal` da 64-slot demo isda chhota purana roop hai
(delete/update/load-limit us vich nahi san).

## ਨਕਸ਼ਾ (map)

- Open addressing, linear probe, capacity 1024, load limit 768
  (75%). Limit paar nava key explicit `ਝੂਠ` naal reject; maujooda
  key da update hamesha chalda hai.
- Key = `(start, len)` slice of a source text, value = `ਪੂਰਨ੩੨`.
  Invalid key (empty, negative, text ton bahar) har API te reject —
  guess kade nahi.
- `ਨਕਸ਼ਾਪਾਓ` insert-or-update, `ਨਕਸ਼ਾਹੈ` + `ਨਕਸ਼ਾਲਓ` lookup
  (`-1` vi asal value hai, is layi hai-check vakhra), `ਨਕਸ਼ਾਹਟਾਓ`
  delete, `ਨਕਸ਼ਾਗਿਣਤੀ`, `ਨਕਸ਼ਾਸਾਫ਼`, `ਨਕਸ਼ਾਜਾਂਚ` invariant parkh.
- Delete tombstone chhad da hai taan jo probe chain na tutte;
  tombstone 256 ton vadhan te agla insert table nu in-place
  compact (rehash) kar dinda hai.
- Probe stats: `ਨਕਸ਼ਾਵੱਧਪੜਤਾਲ` (max), `ਨਕਸ਼ਾਕੁੱਲਪੜਤਾਲ` (total).

## ਸੂਚੀ (vec)

- Bounded list/stack, capacity 1024, static storage, koi
  allocation nahi (freestanding-safe).
- `ਸੂਚੀਪਾਓ` / `ਸੂਚੀਕੱਢੋ` / `ਸੂਚੀਲਓ` / `ਸੂਚੀਰੱਖੋ` /
  `ਸੂਚੀਲੱਭੋ` / `ਸੂਚੀਗਿਣਤੀ` / `ਸੂਚੀਸਾਫ਼`; capacity ja seema
  paar kam explicit `ਝੂਠ`.

## Hash experiment (measured, sach number)

700 milde-julde naam `k0..k699`, capacity 1024, lookup probe:

| Variant | Max probe | Avg probe |
| --- | ---: | ---: |
| 20-bit, `*33`, purana finalizer | 99 | 5.41 |
| 20-bit, `*33`, nava finalizer | 54 | 3.01 |
| 20-bit, `*257` | 161 | 64.91 |
| 20-bit, `*521` + finalizer (`^>>8`, `*131`, `^>>9`) | 27 | 2.20 |
| FNV-1a 32-bit, high bits | 208 | 20.30 |
| FNV-1a 32-bit + murmur finalizer | 39 | 2.08 |

Chuneya `*521` roop: state 20-bit rehnda hai, is layi checked
arithmetic kade trap nahi karda (`h < 2^20`, `h*521 < 2^30`) te
int-to-int conversion di lod nahi (oh hale language vich nahi hai).
Poori parkh (700 insert + 350 delete + reinsert/compaction +
lookup) vich max probe 33, total probe ~8,900; purane hash naal
total ~23,300 si. Binary `-O2` 24,776 B, `-O0`/`-O2` dono exit 42.

## Haddan (honest limits)

- Fixed capacity, heap resize nahi — generics (C11) + allocator
  naal aavega. Value sirf `ਪੂਰਨ੩੨`, key sirf text-slice.
- Ikko global table/vec (single-core storage); multi-instance
  struct roop generics ton baad.
- Hash adversarial (HashDoS) surakhya da dawa nahi — seed/random
  keying hosted stdlib vich aavega.
