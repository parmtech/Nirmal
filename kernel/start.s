# SPDX-License-Identifier: Apache-2.0
# Multiboot v1 enters flat 32-bit protected mode with paging disabled.
.section .multiboot, "a"
.balign 4
.long 0x1badb002, 3, -(0x1badb002 + 3)

.section .text.boot, "ax"
.code32
.global _start
_start:
    cli
    cld
    cmpl $0x2badb002, %eax
    jne failed
.ifdef K2_MEMORY
    movl %ebx, %ebp              # save the physical Multiboot information address
    # Make the smoke test independent of any zeroing by the loader.
    movl $bss_start, %edi
    movl $bss_end, %ecx
    subl %edi, %ecx
    movb $0xa5, %al
    rep stosb
.endif
    movl $bss_start, %edi
    movl $bss_end, %ecx
    subl %edi, %ecx
    xorl %eax, %eax
    rep stosb

    # One identity-mapped 2 MiB page, sufficient for this fixed QEMU image.
    movl $(pdpt + 3), pml4
    movl $(pd + 3), pdpt
    movl $0x83, pd
.ifdef K2_MEMORY
    # Read-only alias for the boot data, plus a separate 4 KiB page table.
    movl $0x81, pd+8
    movl $(window_pt + 3), pd+16
.endif
    movl %cr4, %eax
    orl $0x620, %eax             # PAE, OSFXSR, OSXMMEXCPT
    movl %eax, %cr4
    movl $pml4, %eax
    movl %eax, %cr3
    movl $0xc0000080, %ecx       # EFER.LME
    rdmsr
    orl $0x100, %eax
    wrmsr
    lgdt gdtr
    movl %cr0, %eax
    andl $0xfffffff3, %eax       # clear EM and TS
    orl $0x80010003, %eax        # PG, WP, MP, PE
    movl %eax, %cr0
    ljmp $0x08, $long_mode

.code64
long_mode:
    movw $0x10, %ax
    movw %ax, %ss
    movw %ax, %ds
    movw %ax, %es
    leaq stack_top(%rip), %rsp   # SysV AMD64, aligned to 16 before call

.ifdef VERIFY_TRAP
    # Only vector 6 is installed. A valid trap must originate in generated
    # code at the exact UD2 instruction. All other outcomes fail the test.
    leaq invalid_opcode(%rip), %rax
    movw %ax, idt_ud(%rip)
    movw $8, idt_ud+2(%rip)
    movw $0x8e00, idt_ud+4(%rip)
    shrq $16, %rax
    movw %ax, idt_ud+6(%rip)
    lidt idtr(%rip)
    call nirmal_entry
    jmp failed
invalid_opcode:
    movq (%rsp), %rax
    cmpq $nirmal_start, %rax
    jb failed
    cmpq $(nirmal_end - 2), %rax
    ja failed
    cmpw $0x0b0f, (%rax)
    jne failed
    movl $0x11, %eax
    jmp exit_qemu
.else
    # COM1, 115200 baud, 8 data bits, no parity, 1 stop bit.
    movw $0x3f9, %dx
    xorl %eax, %eax
    outb %al, %dx
    movw $0x3fb, %dx
    movb $0x80, %al
    outb %al, %dx
    movw $0x3f8, %dx
    movb $1, %al
    outb %al, %dx
    incw %dx
    xorl %eax, %eax
    outb %al, %dx
    movw $0x3fb, %dx
    movb $3, %al
    outb %al, %dx

.ifdef K2_MEMORY
    .include "kernel/window.s"
.else
    call nirmal_entry
    cmpl $1, %eax
    jl failed
    cmpl $256, %eax
    jg failed
    movl %eax, %r12d
    xorl %ebx, %ebx
next_byte:
    movl %ebx, %edi
    call nirmal_export_boot_byte
    cmpl $255, %eax
    ja failed
    movb %al, %cl
    movw $0x3fd, %dx
wait_ready:
    inb %dx, %al
    testb $0x20, %al
    jz wait_ready
    movw $0x3f8, %dx
    movb %cl, %al
    outb %al, %dx
    incl %ebx
    cmpl %r12d, %ebx
    jb next_byte
    movl $0x10, %eax
    jmp exit_qemu
.endif
.endif

# These instructions use identical encodings in 32-bit and 64-bit mode.
failed:
    movl $0x20, %eax
exit_qemu:
    outl %eax, $0xf4
    hlt
    jmp exit_qemu

.section .rodata
.balign 8
gdt:
    .quad 0, 0x00af9a000000ffff, 0x00cf92000000ffff
gdtr:
    .word gdtr - gdt - 1
    .long gdt
.ifdef VERIFY_TRAP
idtr:
    .word 7 * 16 - 1
    .quad idt
.endif

.section .bss
.balign 4096
.ifdef K3_SMP
.global pml4
.endif
pml4: .skip 4096
pdpt: .skip 4096
pd: .skip 4096
.ifdef VERIFY_TRAP
idt: .skip 6 * 16
idt_ud: .skip 16
.endif
.balign 16
.skip 32768
stack_top:
.section .note.GNU-stack,"",@progbits
