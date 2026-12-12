# SPDX-License-Identifier: Apache-2.0
# Included from start.s in 64-bit mode with serial and paging enabled.
# Install vector 14 now. The timer probe later installs vector 32.
    leaq page_fault(%rip), %rax
    movw %ax, gate14(%rip)
    movw $8, gate14+2(%rip)
    movw $0x8e00, gate14+4(%rip)
    shrq $16, %rax
    movw %ax, gate14+6(%rip)
    lidt window_idtr(%rip)
    movl %ebp, %edi
.ifdef K2_BADMAP
    # An 88-byte header would cross the end of the 2 MiB boot alias.
    movl $0x1ffff0, %edi
    call bad_map_probe
.else
    call memory_probe
.endif
    testl %eax, %eax
    jnz failed
.ifdef K5_CONSOLE
    call console_probe
    testl %eax, %eax
    jnz failed
    movl $0x16, %eax
.else
.ifdef K4_USER
    call process_probe
    testl %eax, %eax
    jnz failed
    movl $0x15, %eax
.else
.ifdef K3_SMP
    call smp_probe
    testl %eax, %eax
    jnz failed
    movl $0x14, %eax
.else
.ifdef K3_SCHED
    call tasks_probe
    testl %eax, %eax
    jnz failed
    movl $0x13, %eax
.else
    movl $0x12, %eax
.endif
.endif
.endif
.endif
    jmp exit_qemu

# The test operations return zero when they erroneously complete normally.
# Only the handler may redirect execution to fault_observed.
.global try_write, try_read
try_write:
    movq $0, (%rdi)
    xorl %eax, %eax
    ret
try_read:
    movq (%rdi), %rax
    xorl %eax, %eax
    ret
fault_observed:
    movl $1, %eax
    ret
page_fault:
    pushq %rax
    movq %cr2, %rax
    cmpq %rdi, %rax
    jne failed
    cmpq $0x400000, %rax
    jne failed
    movq 16(%rsp), %rax         # saved RIP after RAX and error code
    cmpq $try_write, %rax
    jne check_read
    cmpq $3, 8(%rsp)            # protection violation, supervisor write
    jne failed
    jmp resume
check_read:
    cmpq $try_read, %rax
    jne failed
    cmpq $0, 8(%rsp)            # not present, supervisor read
    jne failed
resume:
    movq $fault_observed, 16(%rsp)
    popq %rax
    addq $8, %rsp
    iretq

.include "kernel/timer.s"

.pushsection .rodata
.global window_idtr
window_idtr:
    .word 66*16-1
    .quad window_idt
.popsection
.pushsection .bss
.balign 4096
.global window_pt
window_pt: .skip 4096
window_idt: .skip 14*16
gate14: .skip 16
.skip 17*16
gate32: .skip 16
.skip 32*16
.global gate65
gate65: .skip 16
.popsection
