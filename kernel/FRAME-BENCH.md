# Frame allocator experiment — free-list vs bitmap scan

Question: is the Nirmal free-list frame allocator (`frames.nirmal`)
the right strategy, and what does it cost in memory?

## Method

Hosted, clang -O2, shared-CPU VM. Both allocators manage frames
512..32767 (32,256 frames). Workload: drain every frame, verify
exhaustion, release in reverse; checksum of all frame numbers must
match. Median ns/op over 9 reps, three runs. Tool: `bench_frames.c`
against the real `frames-O2.o`; bitmap baseline is a C word-scan
with `ctz` (the standard simple alternative).

## Results

| Allocator | Median ns/op (drain+release) | State memory |
| --- | --- | --- |
| Nirmal free-list | **2.90–3.01** | 128 KB (`[i32; 32768]` state) |
| C bitmap scan | 55.07–81.79 | 4 KB (1 bit/frame) |

## Best / worst, honestly

- Best speed: free-list, ~19–27× faster on drain, because alloc and
  free are both O(1) head operations; bitmap alloc scans words and
  degrades as the map fills.
- Worst memory: free-list state is 32× the bitmap (128 KB bss vs
  4 KB). On a memory-tight target that is the real cost.
- Middle path not yet tried: 16-bit state entries (frame numbers fit
  in u16 with a sentinel redesign) would halve state to 64 KB;
  bitmap + cached first-free word would narrow the speed gap while
  keeping 4 KB. Either needs its own experiment before adoption.
- Decision: keep free-list while the 128 MiB cap and current targets
  hold; revisit if a small-memory target appears. The allocator also
  rejects double-free and un-offered frames, which the bitmap
  baseline here does not check — reliability is part of the result.
