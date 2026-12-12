# SPDX-License-Identifier: Apache-2.0
# Only this small real-mode stub moves. The GDT and both protected-mode
# routines remain at their linked, identity-mapped physical addresses.
.section .rodata
.balign 8
ap_gdt:
    .quad 0
    # Accessed bits preset (read-only rodata under W^X).
    .quad 0x00af9b000000ffff   # 0x08 64-bit code
    .quad 0x00cf93000000ffff   # 0x10 flat data
    .quad 0x00cf9b000000ffff   # 0x18 flat 32-bit code
ap_gdt_end:
ap_mxcsr: .long 0x1f80

.code16
.global ap_stub, ap_stub_end
ap_stub:
    cli
    cld
    # A SIPI enters with CS based at vector*4096, IP=0. Keep the GDTR
    # relative to that CS. No temporary stack or BIOS call is needed.
    lgdtl %cs:(ap_gdtr - ap_stub)
    movl %cr0, %eax
    orl $1, %eax
    movl %eax, %cr0
    ljmpl $0x18, $ap_protected
ap_gdtr:
    .word ap_gdt_end - ap_gdt - 1
    .long ap_gdt
ap_stub_end:

.section .text
.code32
ap_protected:
    movw $0x10, %ax
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %ss
    movw %ax, %fs
    movw %ax, %gs
    movl %cr4, %eax
    orl $0x620, %eax           # PAE, OSFXSR, OSXMMEXCPT
    movl %eax, %cr4
    movl $pml4, %eax
    movl %eax, %cr3
    movl $0xc0000080, %ecx
    rdmsr
    orl $0x900, %eax           # EFER.LME + EFER.NXE (W^X)
    wrmsr
    movl %cr0, %eax
    andl $0x9ffffff3, %eax     # clear CD, NW, EM, TS
    orl $0x80010003, %eax      # PG, WP, MP, PE
    movl %eax, %cr0
    ljmp $0x08, $ap_long

.code64
ap_long:
    leaq ap_stack_top(%rip), %rsp
    xorl %ebp, %ebp
    fninit
    ldmxcsr ap_mxcsr(%rip)
    movl $1, %eax
    cpuid
    shrl $24, %ebx
    cmpl $1, %ebx
    jne ap_stop
    # Publish only after the AP is in long mode on its private stack.
    movl $1, %eax
    xchgl %eax, ap_online(%rip)
    testl %eax, %eax
    jnz ap_stop
    call ap_worker
ap_stop:
    cli
    hlt
    jmp ap_stop

.section .text
.code64
.global ipi_entry
ipi_entry:
    pushq %rax
    pushq %rcx
    pushq %rdx
    pushq %rsi
    pushq %rdi
    pushq %r8
    pushq %r9
    pushq %r10
    pushq %r11
    call ipi_handle
    popq %r11
    popq %r10
    popq %r9
    popq %r8
    popq %rdi
    popq %rsi
    popq %rdx
    popq %rcx
    popq %rax
    iretq

.section .bss
.balign 4096
.global ap_stack_guard
ap_stack_guard: .skip 4096
ap_stack: .skip 32768
ap_stack_top:
.section .note.GNU-stack,"",@progbits
