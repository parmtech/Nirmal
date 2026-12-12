# K4 user processes on the x86-64 QEMU PC

ਇੱਕੋ ਨਿਰਮਲ ਪ੍ਰੋਗਰਾਮ ਦੋ ਵਾਰ ਚੱਲਦਾ ਹੈ। ਪਹਿਲਾ ਆਪਣਾ ਸੁਨੇਹਾ ਬਣਾ ਕੇ ਦੂਜੇ ਨੂੰ
ਵਾਰੀ ਦਿੰਦਾ ਹੈ। ਜਦੋਂ ਪਹਿਲੇ ਨੂੰ ਮੁੜ ਵਾਰੀ ਮਿਲਦੀ ਹੈ, ਉਹ ਆਪਣਾ ਸੁਨੇਹਾ ਤੇ
ਆਪਣੀਆਂ ਸੰਭਾਲੀਆਂ ਕਦਰਾਂ ਪਰਖਦਾ ਹੈ। ਦੋਵੇਂ ਪ੍ਰੋਗਰਾਮ ਆਪੋ-ਆਪਣਾ ਸੁਨੇਹਾ
ਛਾਪਣ ਲਈ ਕਰਨਲ ਨੂੰ ਬੇਨਤੀ ਕਰਦੇ ਹਨ।

A single CPU runs two instances of one embedded ELF executable. Both use
the same virtual addresses for code, data and stack. Each has a private
page table root and five separate physical frames. Each user instance
constructs its own UTF-8 message, yields, resumes, writes and exits. When
PID 1 runs first, the serial output between the K2 and K4 reports is

~~~text
ਨਿਰਮਲ ੧
ਨਿਰਮਲ ੨
~~~

Starting PID 2 reverses these lines. The [runner](user.sh) requires the
exact bytes in both orders at both optimization levels, along with the
96 MiB memory probe transcript and QEMU exit status 43.

## Building and loading

Use the [kernel test command](README.md#run-the-probes). The user ELF
files are stored as `kernel/build/user-O0.elf64` and `user-O2.elf64`. They
target this guest ABI. To boot the PID 1 first image directly after building,
use the following from the repository root.

~~~sh
status=0
timeout -k 2s 15s qemu-system-x86_64 \
  -machine pc,accel=tcg -cpu qemu64 -m 96M -smp 1 \
  -display none -monitor none -nic none -no-reboot -serial stdio \
  -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
  -kernel kernel/build/process1-O2.elf || status=$?
test "$status" -eq 43
~~~

1. The Nirmal compiler exports `ਅੱਖਰ` in [user.nirmal](user.nirmal) as
   `nirmal_export_user_byte`. The input is 100 times the PID plus a byte
   index. It returns one UTF-8 byte, or −1 at the end. [user.s](user.s)
   supplies entry, the user buffer loop, register checks and syscall stubs.
   [user.ld](user.ld) links them as a distinct executable. The supervisor
   image contains the ELF bytes and has no callable user function symbol.
2. [loader.c](loader.c) accepts a restricted little-endian x86-64
   executable with one read-only executable load segment at file offset
   4096, virtual and physical address fields 0x800000, and entry 0x800000.
   File and memory lengths must be equal and in 1–8192 (two code pages).
   The loader checks
   all required fields and the supplied file extent before copying. It
   zeroes unused bytes. It ignores section headers and performs no dynamic
   linking or relocations.
3. [process.c](process.c) obtains frames from the Nirmal allocator. The
   supervisor uses a temporary writable, non-executable mapping to populate
   a page, then removes that mapping before making the page accessible to
   the process. The first 2 MiB remain supervisor-only. Unlisted user
   addresses are absent.

| Virtual address | PID 1 | PID 2 | Permissions in user mode |
| --- | --- | --- | --- |
| 0x800000 | Code | Code | Read and execute |
| 0x801000 | Code | Code | Read and execute |
| 0x802000 | Data | Data | Read and write |
| 0x805000 | Stack | Stack | Read and write |
| 0x808000 | Private page | Absent | Read and write for PID 1 |
| 0x809000 | Absent | Private page | Read and write for PID 2 |

## Privilege transition and syscall ABI

[rings.c](rings.c) installs a GDT, TSS and interrupt table with one gate
callable from privilege level 3. The initial stack pointer is 0x806000
and RDI holds the PID. [rings.s](rings.s) enters with `iretq`. A trap
switches to a separate supervisor stack through TSS.RSP0 and saves general
registers, the return frame and x87/SSE state. The kernel restores its own
stack and floating point state before inspecting the user frame.

The user requests a service with `int $0x80`. RAX holds the number on
entry and a signed 64-bit result on return. RDI and RSI hold arguments.

| RAX | Call | Result in this probe |
| ---: | --- | --- |
| 1 | Write from RDI for RSI bytes | Return the byte count. Reject an invalid range with −14 before copying any user bytes. |
| 2 | Yield | Resume the caller later with 0. |
| 3 | Exit with status RDI | No return. Both test processes must exit with 0. |
| 999 | Unknown service test | Return −38. |

Write accepts 1–128 bytes wholly inside one readable user page owned by the
current process. The kernel checks the allowed range, user and present
bits, and backing frame. It copies into a bounded kernel buffer before
writing COM1. The mapping cannot change during this single-threaded copy.
The five invalid writes per PID cover a supervisor pointer, a page boundary,
address wraparound, the other process's page and an oversized request.

## Evidence and limits

Each process intentionally triggers five faults. The kernel checks the
fault site, vector, error code and, for page faults, CR2. It resumes only
at the matching recovery site in this fixed executable.

| User operation | Required exception | Error code |
| --- | --- | ---: |
| Disable interrupts | General protection | 0 |
| Read the kernel mapping | Page fault | 5 |
| Modify executable code | Page fault | 7 |
| Read the peer's private page | Page fault | 4 |
| Fetch an instruction from data | Page fault | 21 |

Both processes must preserve distinct values on their stacks, data pages,
private pages and in integer and SSE registers across yield. On exit the
kernel switches back to its bootstrap page tables, removes user mappings,
clears each frame through a supervisor mapping and returns all ten frames.
The kernel verifies the initial free count. The page tables and process
descriptors themselves live in fixed kernel storage.

[loader_test.c](loader_test.c) tests the linked user executable, all
truncations before the end of its segment, 960 individual header bit
changes and 12,779,520 combinations of PID, page, offset and length. CI
also runs the loader and its host tests under address and undefined
behavior sanitizers.

This is a controlled guest test with interrupts masked. The script checks
a fixed call and fault sequence. Unexpected operations fail the entire
test image. Preemptible user processes, general exception recovery,
and external application loading remain open. The separate [K5.1 shell](CONSOLE.md)
uses a small file store and the shared [guest adapter](guest.c). It suspends
the caller while a calculator or interactive greeting runs in a fresh address space.
