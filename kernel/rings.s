# SPDX-License-Identifier: Apache-2.0
# Single-CPU K4 entry. Keep the kernel caller's stack separate from the
# TSS trap stack. Only supervisor mappings contain either stack or frame.
.section .text, "ax"
.code64
.global user_enter
.type user_enter, @function
user_enter:
    pushfq
    pushq %rbx
    pushq %rbp
    pushq %r12
    pushq %r13
    pushq %r14
    pushq %r15
    subq $528, %rsp             # 16-byte aligned FXSAVE plus frame pointer
    fxsave64 (%rsp)
    movq %rdi, 512(%rsp)
    movq %rsp, kernel_rsp(%rip)

    fxrstor64 (%rdi)
    movw $0x23, %ax
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %fs
    movw %ax, %gs
    leaq 512(%rdi), %rsp        # Pop directly from the supervisor-owned frame.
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
    addq $16, %rsp              # Skip previous vector and error code.
    iretq                       # RIP, CS, RFLAGS, RSP, SS
.size user_enter, .-user_enter

# The CPU has switched to TSS.RSP0. #GP and #PF already have an error
# code above the hardware frame. Supply a zero for #UD and INT 0x80.
.global rings_ud, rings_gp, rings_pf, rings_call
rings_ud:
    pushq $0
    pushq $6
    jmp from_user
rings_gp:
    pushq $13
    jmp from_user
rings_pf:
    pushq $14
    jmp from_user
rings_call:
    pushq $0
    pushq $128
from_user:
    cmpw $0x1b, 24(%rsp)        # Never attribute a kernel fault to a user.
    jne kernel_fault
    cld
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
    movw $0x10, %ax
    movw %ax, %ss
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %fs
    movw %ax, %gs
    movq kernel_rsp(%rip), %rdx
    movq 512(%rdx), %rdi
    fxsave64 (%rdi)
    addq $512, %rdi
    movq %rsp, %rsi
    movl $22, %ecx              # GPRs, vector, error, five hardware words
    rep movsq

    movq %rdx, %rsp
    fxrstor64 (%rsp)
    addq $528, %rsp
    popq %r15
    popq %r14
    popq %r13
    popq %r12
    popq %rbp
    popq %rbx
    popfq
    ret

kernel_fault:
    movl $0x20, %eax
    outl %eax, $0xf4            # Same fatal test status as start.s.
    cli
    hlt
    jmp kernel_fault

.section .bss
.balign 16
kernel_rsp: .skip 8
.balign 16
.skip 16384
.global rings_stack_top
rings_stack_top:
.section .note.GNU-stack,"",@progbits
