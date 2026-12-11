# SPDX-License-Identifier: Apache-2.0
# x86-64 SysV kernel. No error codes on timer vectors or the software gate.
# With the hardware's five words, 15 pushed GPRs maintain 16-byte alignment.
.section .text, "ax"
.code64
.global k3_irq, k3_request, k3_busy, k3_loop_start, k3_loop_end
k3_irq:
    pushq %rax
    movl $1, %eax
    jmp save_context
k3_request:
    pushq %rax
    xorl %eax, %eax
save_context:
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
    subq $512, %rsp
    fxsave64 (%rsp)
    movq %rsp, %rdi
    movl %eax, %esi
    # Clobber task canaries after saving so the restore must be effective.
    xorl %r10d, %r10d
    pxor %xmm0, %xmm0
    call k3_dispatch
    movq %rax, %rsp
    fxrstor64 (%rsp)
    addq $512, %rsp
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

# A CPU-bound worker. No yield, call, halt or software interrupt in this
# loop. Only a hardware timer can let another worker make progress.
# RSI points to the caller-selected stop flag, EDI supplies the tag.
.type k3_busy, @function
k3_busy:
    movl %edi, %r10d
    movd %edi, %xmm0
    xorl %r11d, %r11d
    sti
k3_loop_start:
    incq %r11
    cmpl $0, (%rsi)
    je k3_loop_start
k3_loop_end:
    cli
    movd %xmm0, %eax
    cmpl %edi, %eax
    jne bad_restore
    cmpl %edi, %r10d
    jne bad_restore
    movq %r11, %rax
    ret
bad_restore:
    xorl %eax, %eax
    ret
.size k3_busy, .-k3_busy
# Spurious xAPIC interrupts require no EOI.
.global k3_spurious
k3_spurious:
    iretq
.section .note.GNU-stack,"",@progbits
