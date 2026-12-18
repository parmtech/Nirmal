# Nirmal on the x86-64 QEMU PC

[frames.nirmal](frames.nirmal) allocates physical frames. [timer.nirmal](timer.nirmal)
counts timer callbacks. A small C and assembly layer reads the loader's memory
map, installs page translations and handles CPU exceptions and interrupts.
[The K3 scheduler](SCHEDULER.md) switches kernel tasks on one CPU.
A separate image distributes independent Nirmal jobs across two CPUs.
[K3.1](SCHEDULER.md#k31-live-task-migration) resumes interrupted workers on a
second CPU and checks transfers in both directions.
[K4](USERSPACE.md) runs two isolated instances of an embedded Nirmal
executable in ring 3. Both issue system calls to display Gurmukhi text.

[K5.1](CONSOLE.md) runs a Punjabi shell, calculator and interactive greeting.
The file store supports nested moves and copies in RAM or on a dedicated QEMU image.

## Run the probes

Use a Linux x86-64 shell from the repository root with Rust, Clang 18, GCC,
GNU binutils, GNU coreutils, Python 3, QEMU system x86 and SeaBIOS.

```sh
export NIRMAL_CLANG=clang-18
cargo build --release --offline --locked --manifest-path compiler/Cargo.toml
bash kernel/smoke.sh
(cd kernel/build && sha256sum -c SHA256SUMS)
```

Use the `--build-only` option when the emulator is unavailable. This runs
the hosted models, builds the images and explicitly reports the skipped boots.
The full command fails on a missing emulator, timeout or unexpected guest exit.

### Native backend boot probes

With the [freestanding Nirmal kit](../docs/NIRMAL-INSTALLED-COMPILER.md),
run the kernel probes with Nirmal-generated payload objects:

```sh
bash kernel/smoke.sh --native-boot /path/to/nirmal-kit /path/to/boot-results
```

The 23 boots check memory and IRQ handling, invalid boot-map rejection,
task switching and weights, work sharing across two CPUs, live migration,
ring-3 process isolation, Punjabi console and disk persistence, the exact
`NIRMAL_BOOT_OK` marker, and a guest `#UD` at the generated checked-add
instruction. The native backend generates the allocator, timer, scheduler,
job, queue, user, serial, shell recognizer, calculator and greeting payload
objects. In this mode, `map.nirmal` validates the Multiboot memory map and
seeds the frame allocator. `loader.nirmal` validates ELF images and loads
code pages, and `app_io.nirmal` handles the greeting app's bounded console
I/O and UTF-8 validation. The native backend generates the x86-64 shim
for its ring-3 syscall interface. Writes split at user-page boundaries, as the kernel
validates one page per request. The native linker resolves the kernel
objects into an ELF64 image with separate RX and RW segments within the
first 2 MiB, then writes the Multiboot ELF32 wrapper with the same segment
addresses, bytes and permissions. Symbol tables remain in the link input
objects. GNU tools still assemble the Multiboot and several kernel
entry shims. The kernel supervisors and shell adapter still use C.
The native boot build compiles those C objects for the kernel's ABI,
with compiler-inserted CET instrumentation disabled.

The native backend writes the scheduler context switch and the ring-3
entry and trap handlers directly. The boot suite compares their machine
code, exported symbol offsets, relocations and BSS layout against the
GNU-assembled references before running the QEMU cases.
Across 31 alternating builds the median scheduler object took 0.569 ms
versus 2.056 ms for GNU `as`, and the ring-3 object took 0.573 ms versus
2.175 ms. The native objects were 1,024 and 1,184 bytes versus 1,232
and 1,360 bytes.

The native backend also generates the secondary CPU startup object,
including its movable real-mode stub, long-mode entry, guarded stack
and IPI handler. The suite compares its code, read-only data, symbols
and relocations with the GNU reference. The two-CPU test and both
migration kernels link to byte-identical images. Across 31 alternating
builds assembly took a median 1.829 ms versus 0.519 ms for the native
writer. The object files were 1,968 and 1,608 bytes respectively.

Over 31 alternating links with identical kernel objects, the median
boot marker link took 0.778 ms versus 1.855 ms for GNU `ld`. The memory
probe took 1.746 ms versus 2.100 ms, and the disk console took 3.350 ms
versus 2.762 ms. The native disk-console ELF64 was 81,992 bytes versus
88,632 bytes. These times include startup and file I/O.

The native linker links all four ring-3 programs and embeds their ELF
files directly into the kernel's read-only executable segment. It shares
the guest ELF validation with the kernel loader. Each guest executable
has one read-only executable segment at `0x800000`, limited to two pages.
The kernel supplies the private zeroed data page separately. The native
backend generates the calculator, greeting and shell entry objects and
emits the kernel entry symbol directly. GNU `as` still builds the process
probe entry shim.

In 31 alternating comparisons with the same guest ELF files and kernel
objects, direct embedding plus linking took 2.287 ms versus 4.088 ms for
the process image and 3.178 ms versus 6.063 ms for the disk console. The
earlier path assembled an intermediate object with GNU `.incbin` before
linking. Both paths produced byte-identical kernel images.

In 31 alternating builds, the median time for the native entry object was
0.521 ms versus 2.256 ms for GNU `as`. The console shim took 0.550 ms versus
2.385 ms. The two native objects were 712 and 920 bytes, compared with 920
and 1,024 bytes. The linked calculator and greeting executables matched
the previous native builds byte for byte.

Over 31 alternating links of each set of identical guest objects, the
median times include startup and file I/O. The native guest images omit
section and symbol tables. Object files retain the disassembly metadata.

| Guest | Nirmal link | GNU link | Nirmal image | GNU image |
| --- | ---: | ---: | ---: | ---: |
| Process probe | 0.882 ms | 2.387 ms | 5,605 B | 6,648 B |
| Calculator | 0.668 ms | 1.995 ms | 4,301 B | 4,752 B |
| Greeting | 1.257 ms | 2.463 ms | 9,997 B | 10,896 B |
| Shell | 1.108 ms | 2.446 ms | 11,799 B | 12,704 B |

Across 51 alternating conversions of the same boot ELF64, the native
wrapper took a median 0.634 ms versus 1.942 ms for GNU `objcopy`, including
startup and file I/O. The 13 native boot images totalled 573,737 bytes
versus 614,744 bytes for the GNU wrappers.

In nine alternating runs that loaded the same greeting ELF 20,000 times,
the Nirmal loader using native bulk copy and fill had a median runtime
of 35.495 ms, compared with 145.659 ms for the GCC-built C loader and
108.861 ms for Clang. All three returned the same checksum and had the
same measured peak RSS of 640 KiB. The Nirmal loader object was 7,616
bytes compared with 2,072 and 1,728 bytes.

In nine alternating runs that seeded 4,096 copies of the same six-record
64 MiB memory map using a common allocator callback, the native map decoder
took a median of 262.055 ms, compared with 132.753 ms for GCC and
128.686 ms for Clang. All three offered the same frames. The native map
object was 15,520 bytes, compared with 2,528 and 2,304 bytes.

## Boot contract

The [Multiboot v1 specification](https://courses.cs.washington.edu/courses/cse451/25wi/documentation/multiboot.pdf)
defines the loader handoff. The QEMU PC target enters `_start` in 32-bit
protected mode. [start.s](start.s) checks the magic in EAX and preserves the
physical information pointer from EBX for K2. The linker puts the image at
1 MiB and rejects images extending outside the first 2 MiB. The loader-facing
ELF32 header describes a 32-bit entry. All relocations, including those for
the 64-bit code, are resolved before conversion.

K2 fills BSS with a nonzero pattern before explicitly clearing it. Startup
sets up long mode, a GDT, a 32 KiB stack, a supervisor identity mapping and
CR0.WP. A second read-only mapping aliases the low 2 MiB for boot reads.
A separate 4 KiB page table serves two test slots at virtual addresses
`0x400000` and `0x401000`. The bootstrap identity mapping is W^X: the first
2 MiB is mapped in 4 KiB pages with EFER.NXE set, kernel code and rodata
read-only executable, and low memory, data, bss, stacks and page tables
writable non-executable. No bootstrap page is both writable and executable.

## How a frame reaches Nirmal

1. [map.nirmal](map.nirmal) in the native build, or [map.c](map.c) in the
   legacy build, bounds-checks the header and variable-length records
   against the 2 MiB alias. The decoder requires the map flag. It rejects
   unsupported flags, nonempty loader modules, out-of-range boot strings,
   malformed lengths, overflowing ranges and more than 256 records. An error
   in the map cannot expose a partially validated set of frames.
2. The decoder clips ranges to [2 MiB, 128 MiB), merges adjacent and
   overlapping RAM spans and vetoes every frame that touches a non-RAM
   range. The first 2 MiB are reserved for startup, metadata, page tables
   and the kernel. Only fully usable, aligned 4096-byte frames are offered.
3. Nirmal keeps an indexed free list in zero-initialized storage. Each entry
   holds 0 for never offered, -1 for allocated or one plus the next free
   frame number. The head uses 0 as its end marker. Allocation and release
   each take a fixed number of list operations. The first allocation seals
   the offer phase, even if the list was empty.
4. [memory.c](memory.c) drains every frame through an independent bitset,
   checks uniqueness and exhaustion, and restores the set. Its two-slot
   mapping layer clears each page before handing it out. It checks a
   generation number, slot and frame on every protection or release request.
   Release revokes the translation and invalidates the local TLB entry before
   the physical frame is recycled. A stale mapping cannot release or protect
   its replacement. Raw frame numbers remain a trusted internal interface.

| Nirmal function | Native interface | Result |
| --- | --- | --- |
| ਪੇਸ਼ | `nirmal_export_offer(frame)` | 1 for a new eligible frame, 0 on rejection |
| ਮੁੱਖ | `nirmal_entry()` | Frame number, or -1 when exhausted |
| ਛੱਡ | `nirmal_export_release(frame)` | 1 on release, 0 on invalid or repeated release |
| ਗਿਣਤੀ | `nirmal_export_count(0)` | Current number of free frames |
| ਧੜਕਣ | `nirmal_export_tick(previous)` | Next counter value for the five-tick IRQ probe |

An offer callback failure terminates startup. The decoder cannot roll back a
prefix already accepted by a failing allocator. The allocator assumes calls
are serialized with IRQs masked. The IRQ handler owns separate storage.

## Exception and timer checks

[window.s](window.s) installs a page-fault gate. A write to a protected page
must fault with error code 3. A read after unmapping must fault with code 0.
The handler checks the fault address, saved instruction address and error
code before redirecting execution to the probe's recovery point. Other
faults fail the boot. The test also checks data isolation, reuse of the same
physical frame, zeroing across all 4096 bytes and rejection of stale handles.

[timer.s](timer.s) enables only the timer IRQ and uses the legacy PC timer
and interrupt controller. Five separate wait cycles must wake through vector
32, advance the Nirmal counter by one and return with the stack and register
sentinels intact. The handler verifies IRQ0 is in service, sends an end-of-
interrupt acknowledgement and restores saved state. The probe leaves
interrupts masked. Timer accuracy is outside the scope of this check.

## Test evidence

The host map test compares 1,024 generated overlap cases with a byte-level
model and exercises truncated records, holes and unsupported metadata.
CI also runs the parser with address and undefined-behavior sanitizers.
The hosted frame test links the same object as the kernel. Empty, sparse
and full pools exercise rejection, exhaustion and recovery. Each nonempty
pool receives 100,000 deterministic operations per optimization level.

The runner uses TCG, no networking and a 15-second timeout per boot.
Job distribution and task migration use two CPUs. The other probes use one.
Each row runs with Nirmal code at both `-O0` and `-O2`. The shell and I/O
C adapters use `-Os` in both cases to fit the one-page executable contract.

| Guest probe | Boots total | Required evidence |
| --- | ---: | --- |
| Memory and IRQ | 6 | 32, 96 and 192 MiB. Matching frame counts across optimization levels, page faults, zeroed reuse, stale mapping rejection and five timer ticks. Exit 37. |
| Invalid header | 2 | A header crossing the alias boundary yields `NIRMAL_BAD_MAP_REJECTED` with no allocation. Exit 37. |
| Serial | 4 | Nirmal computes the length and every byte of `NIRMAL_BOOT_OK` followed by LF. Two boots at each level. Exit 33. |
| Signed overflow | 2 | The invalid-opcode handler must find UD2 at a generated-code address. Empty serial output. Exit 35. |
| Task switching | 4 | Three workers, 28 switches, sleep and early wake, return of 12 stack frames. Equal and weighted round-robin. Exit 39. |
| Two CPUs | 2 | Both processors execute Nirmal jobs. Every one of 4,096 jobs has one owner and the expected result. Exit 41. |
| Live migration | 8 | Two starting CPUs, two repeats and both optimization levels. Each 96 MiB boot checks 21 local timer interrupts, four transfers, six exits and 24 reclaimed frames. Exit 41. |
| User processes | 4 | Both PID orders. Each boot requires 10 expected faults, 10 invalid write rejections, two unknown call rejections, exact UTF-8 output and ten reclaimed frames. Exit 43. |
| Console and storage | 16 | RAM, interactive I/O, saves, restart, fallback, writes after recovery, nested transfers, restart after copying and refusal of an unmarked image. Exit 45 for clean shutdown or 65 for required refusal. |

`kernel/build/` contains ELF images, SHA-256 checksums, symbol reports,
object disassembly, serial captures, stderr and `status.log`. The 192 MiB
guest tests the 128 MiB management cap. The current implementation has no
general page-table allocator, preemptible user tasks, general SMP scheduler, UEFI or
physical-machine qualification. The IRQ test uses baseline x86-64 saved
state and assumes guest code without AVX.
