# SPDX-License-Identifier: Apache-2.0
# Included in 64-bit mode. One-shot test on the single-CPU QEMU PC.
# The caller has interrupts disabled and has loaded the extended IDT.
.global timer_probe
.type timer_probe, @function
timer_probe:
    cli
    leaq timer_irq(%rip), %rax
    movw %ax, gate32(%rip)
    movw $8, gate32+2(%rip)
    movw $0x8e00, gate32+4(%rip)   # present interrupt gate, IST 0
    shrq $16, %rax
    movw %ax, gate32+6(%rip)
    shrq $16, %rax
    movl %eax, gate32+8(%rip)

    # Reinitialize both 8259s for vectors 32..47, 8086 mode, manual EOI.
    movb $0x11, %al
    outb %al, $0x20
    outb %al, $0xa0
    movb $32, %al
    outb %al, $0x21
    movb $40, %al
    outb %al, $0xa1
    movb $4, %al
    outb %al, $0x21
    movb $2, %al
    outb %al, $0xa1
    movb $1, %al
    outb %al, $0x21
    outb %al, $0xa1
    movb $0xff, %al
    outb %al, $0x21
    outb %al, $0xa1

    # PIT channel 0, low/high byte, rate generator, about 100 Hz.
    movb $0x34, %al
    outb %al, $0x43
    movw $11932, %ax
    outb %al, $0x40
    movb %ah, %al
    outb %al, $0x40

    xorl %esi, %esi
    movq %rsp, %r11
timer_wait:
    movl $0x5a14c3de, %r10d
    movd %r10d, %xmm0
    movb $0xfe, %al               # Only IRQ0 can wake this CPU.
    outb %al, $0x21
    sti
    hlt
timer_woke:
    cli
    cmpq %r11, %rsp
    jne failed
    cmpl $0x5a14c3de, %r10d
    jne failed
    movd %xmm0, %eax
    cmpl %r10d, %eax
    jne failed
    incl %esi
    cmpl %esi, timer_ticks(%rip)
    jne failed
    cmpl $5, %esi
    jb timer_wait
    movl $1, %eax
    ret
.size timer_probe, .-timer_probe

timer_irq:
    # A wake must interrupt the STI/HLT sequence, with IF set in saved RFLAGS.
    cmpq $timer_woke, (%rsp)
    jne failed
    testq $0x200, 16(%rsp)
    jz failed
    pushq %rax
    pushq %rbx
    pushq %rcx
    pushq %rdx
    pushq %rsi
    pushq %rdi
    pushq %rbp
    pushq %r8
    pushq %r9
    pushq %r10
    pushq %r11
    pushq %r12
    pushq %r13
    pushq %r14
    pushq %r15
    cld
    movq %rsp, %rbp
    andq $-16, %rsp
    subq $512, %rsp
    fxsave64 (%rsp)               # Baseline x86-64, no AVX in the guest.
    xorl %r10d, %r10d             # Force both sentinel restores to be observable.
    pxor %xmm0, %xmm0
    movb $0x0b, %al
    outb %al, $0x20
    inb $0x20, %al                # Master in-service register must show IRQ0.
    cmpb $1, %al
    jne failed
    movb $0xff, %al               # Prevent a second IRQ between IRETQ and CLI.
    outb %al, $0x21
    movl timer_ticks(%rip), %edi
    call nirmal_export_tick
    movl timer_ticks(%rip), %ecx
    incl %ecx
    cmpl %ecx, %eax
    jne failed
    movl %eax, timer_ticks(%rip)
    movb $0x20, %al
    outb %al, $0x20               # EOI after the handler committed the tick.
    fxrstor64 (%rsp)
    movq %rbp, %rsp
    popq %r15
    popq %r14
    popq %r13
    popq %r12
    popq %r11
    popq %r10
    popq %r9
    popq %r8
    popq %rbp
    popq %rdi
    popq %rsi
    popq %rdx
    popq %rcx
    popq %rbx
    popq %rax
    iretq

.pushsection .bss
.balign 4
timer_ticks: .skip 4
.popsection
