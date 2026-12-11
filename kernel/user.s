# SPDX-License-Identifier: Apache-2.0
# Ring 3, x86-64. The kernel supplies RDI = PID, RSP = 0x806000.
.section .text.entry, "ax"
.code64
.equ buffer, 0x802000
.equ cookie, 0x802100
.global _start
_start:
    cld
    cmpq $0x806000, %rsp
    jne fail
    subq $16, %rsp
    movq %rdi, %r12
    movl $0x808000, %r13d
    movl $0x809000, %r14d
    cmpq $1, %r12
    je pages_ready
    cmpq $2, %r12
    jne fail
    xchgq %r13, %r14
pages_ready:
    movabsq $0x4e49524d414c0000, %r15
    orq %r12, %r15
    movq %r15, cookie
    movq %r15, 8(%rsp)
    movq %r15, (%r13)
    # If instruction fetch from the data page succeeds, raise #UD.
    movw $0x0b0f, buffer
    jmp probe_cli

.macro reject ptr, size
    movl $1, %eax
    movq \ptr, %rdi
    movl $\size, %esi
    int $0x80
    cmpq $-14, %rax
    jne fail
.endm

after_faults:
    reject $0x100000, 1
    reject $0x802fff, 2
    reject $-2, 8
    reject %r14, 1
    reject $buffer, 129
    movl $999, %eax
    int $0x80
    cmpq $-38, %rax
    jne fail

    # Build the private UTF-8 buffer using the compiled Nirmal function.
    xorl %ebx, %ebx
next_byte:
    imull $100, %r12d, %edi
    addl %ebx, %edi
    call nirmal_export_user_byte
    cmpl $-1, %eax
    je complete
    cmpl $255, %eax
    ja fail
    cmpl $20, %ebx
    jae fail
    movb %al, buffer(%rbx)
    incl %ebx
    jmp next_byte
complete:
    movl $buffer, %edi
    movl %ebx, %esi
    movq %r15, %r10
    movq %r15, %xmm0
    call verify
    movl $2, %eax
    int $0x80
    testq %rax, %rax
    jne fail
    call verify
    movl $1, %eax
    int $0x80
    cmpq $20, %rax
    jne fail
    xorl %edi, %edi
    jmp exit

verify:
    cmpq $buffer, %rdi
    jne fail
    cmpq $20, %rsi
    jne fail
    movabsq $0x4e49524d414c0000, %rax
    orq %r12, %rax
    cmpq %rax, %r15
    jne fail
    cmpq %rax, cookie
    jne fail
    cmpq %rax, 16(%rsp)
    jne fail
    cmpq %rax, (%r13)
    jne fail
    cmpq %rax, %r10
    jne fail
    movq %xmm0, %rcx
    cmpq %rax, %rcx
    jne fail
    ret
fail:
    movl $1, %edi
exit:
    movl $3, %eax
    int $0x80
    ud2

# Fixed offsets are part of the kernel's fault-recovery contract. Each
# successful recovery resumes 16 bytes after the start of that probe.
.org 0x300, 0x90
probe_cli:
    cli
    jmp fail
.org 0x310, 0x90
    jmp probe_kernel
.org 0x320, 0x90
probe_kernel:
    movb 0x100000, %al
    jmp fail
.org 0x330, 0x90
    jmp probe_text
.org 0x340, 0x90
probe_text:
    movb $0, 0x800000
    jmp fail
.org 0x350, 0x90
    jmp probe_peer
.org 0x360, 0x90
probe_peer:
    movb (%r14), %al
    jmp fail
.org 0x370, 0x90
    movl $buffer, %ecx
    jmp probe_nx
.org 0x380, 0x90
probe_nx:
    jmp *%rcx
    ud2
.org 0x390, 0x90
    jmp after_faults
.section .note.GNU-stack,"",@progbits
