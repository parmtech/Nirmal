# SPDX-License-Identifier: Apache-2.0
# QEMU enforcement shim (NIR-OS-02 + NIR-OS-06): Multiboot
# entry and bootstrap W^X identity map (adapted from
# kernel/qemu_pt_syscall.s), then the Nirmal payload
# (kernel/qemu_enforce.nirmal) builds GDT/IDT and two address
# spaces whose private VA page maps different frames. Ring 3
# runs eight stages across both CR3 roots; every hardware
# page fault is checked against the Nirmal policy expectation
# (error code + CR2). Then the journal sectors are moved to a
# disposable QEMU IDE image by ATA PIO: sector 0 must carry
# the disposable marker or nothing is written, data sector
# first, flush, commit sector last. QEMU/disposable-image
# evidence only, never a live disk or physical device.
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
    jne failed32
    movl $bss_start, %edi
    movl $bss_end, %ecx
    subl %edi, %ecx
    xorl %eax, %eax
    rep stosb
    movl $(pdpt + 3), pml4
    movl $(pd + 3), pdpt
    movl $(kernel_pt + 3), pd
    xorl %ecx, %ecx
1:  movl %ecx, %eax
    shll $12, %eax
    cmpl $stack_guard, %eax
    je 5f
    cmpl $wx_data_start, %eax
    jae 2f
    cmpl $0x100000, %eax
    jae 3f
2:  orl $3, %eax
    movl %eax, kernel_pt(, %ecx, 8)
    movl $0x80000000, kernel_pt + 4(, %ecx, 8)
    jmp 4f
3:  orl $1, %eax
    movl %eax, kernel_pt(, %ecx, 8)
    movl $0, kernel_pt + 4(, %ecx, 8)
    jmp 4f
5:  movl $0, kernel_pt(, %ecx, 8)
    movl $0, kernel_pt + 4(, %ecx, 8)
4:  incl %ecx
    cmpl $512, %ecx
    jb 1b
    movl %cr4, %eax
    orl $0x620, %eax
    movl %eax, %cr4
    movl $pml4, %eax
    movl %eax, %cr3
    movl $0xc0000080, %ecx
    rdmsr
    orl $0x900, %eax
    wrmsr
    lgdt boot_gdtr
    movl %cr0, %eax
    andl $0xfffffff3, %eax
    orl $0x80010003, %eax
    movl %eax, %cr0
    ljmp $0x08, $long_mode
failed32:
    movl $0x20, %eax
    outl %eax, $0xf4
    hlt
    jmp failed32

.code64
long_mode:
    movw $0x10, %ax
    movw %ax, %ss
    movw %ax, %ds
    movw %ax, %es
    leaq stack_top(%rip), %rsp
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
    leaq msg_boot(%rip), %rsi
    call print
    call nirmal_entry
    testl %eax, %eax
    jnz failed
    leaq tss(%rip), %rdi
    call enf_gdt_build
    testl %eax, %eax
    jnz failed
    leaq syscall_handler(%rip), %rdi
    leaq pf_handler(%rip), %rsi
    call enf_idt_build
    testl %eax, %eax
    jnz failed
    xorl %ebx, %ebx
1:  movl %ebx, %edi
    call enf_gdt_word
    leaq live_gdt(%rip), %rcx
    movq %rax, (%rcx, %rbx, 8)
    incl %ebx
    cmpl $7, %ebx
    jb 1b
    movl $14, %edi
    xorl %esi, %esi
    call enf_idt_word
    movq %rax, live_idt + 224(%rip)
    movl $14, %edi
    movl $1, %esi
    call enf_idt_word
    movq %rax, live_idt + 232(%rip)
    movl $128, %edi
    xorl %esi, %esi
    call enf_idt_word
    movq %rax, live_idt + 2048(%rip)
    movl $128, %edi
    movl $1, %esi
    call enf_idt_word
    movq %rax, live_idt + 2056(%rip)
    leaq stack_top(%rip), %rax
    movq %rax, tss + 4(%rip)
    movw $104, tss + 102(%rip)
    movw $55, live_gdtr(%rip)
    leaq live_gdt(%rip), %rax
    movq %rax, live_gdtr + 2(%rip)
    lgdt live_gdtr(%rip)
    pushq $0x08
    leaq 2f(%rip), %rax
    pushq %rax
    lretq
2:  movw $0x10, %ax
    movw %ax, %ss
    movw %ax, %ds
    movw %ax, %es
    movw $0x28, %ax
    ltr %ax
    movw $4095, live_idtr(%rip)
    leaq live_idt(%rip), %rax
    movq %rax, live_idtr + 2(%rip)
    lidt live_idtr(%rip)

    # Build address space A (pid 1), copy tables, then B.
    movl $1, %edi
    leaq tables_a(%rip), %rsi
    leaq user_stack_a(%rip), %rdx
    leaq priv_frame_a(%rip), %rcx
    call build_space
    movl $2, %edi
    leaq tables_b(%rip), %rsi
    leaq user_stack_b(%rip), %rdx
    leaq priv_frame_b(%rip), %rcx
    call build_space
    movl $1, stage(%rip)
    jmp dispatch

# build_space(pid=rdi, tables=rsi, user_stack=rdx, priv=rcx)
build_space:
    pushq %rbx
    pushq %r12
    pushq %r13
    pushq %r14
    pushq %r15
    movl %edi, %ebx
    movq %rsi, %r12
    movq %rdx, %r13
    movq %rcx, %r14
    movl $wx_data_start, %edi
    shrl $12, %edi
    movl $user_code_page, %esi
    shrl $12, %esi
    movq %r13, %rdx
    shrl $12, %edx
    movl $ro_page, %ecx
    shrl $12, %ecx
    call enf_pages_set
    movl $400, %edi            # private VA page 400
    movq %r14, %rsi
    shrl $12, %esi
    movl $stack_guard, %edx
    shrl $12, %edx
    call enf_priv_set
    leaq 4096(%r12), %rdi
    leaq 8192(%r12), %rsi
    leaq 12288(%r12), %rdx
    call enf_tables_set
    movl %ebx, %edi
    call enf_pt_build
    testl %eax, %eax
    jnz failed
    xorl %r15d, %r15d          # table
3:  xorl %ebx, %ebx            # slot
4:  movl %r15d, %edi
    movl %ebx, %esi
    call enf_pt_word
    movq %rax, %r14
    movl %r15d, %edi
    movl %ebx, %esi
    call enf_pt_nx
    testl %eax, %eax
    jz 5f
    movabs $0x8000000000000000, %rax
    orq %rax, %r14
5:  movq %r12, %rcx
    movl %r15d, %eax
    shll $12, %eax
    addq %rax, %rcx
    movq %r14, (%rcx, %rbx, 8)
    incl %ebx
    cmpl $512, %ebx
    jb 4b
    incl %r15d
    cmpl $4, %r15d
    jb 3b
    popq %r15
    popq %r14
    popq %r13
    popq %r12
    popq %rbx
    ret

# Launch ring-3 stage in stage(%rip). Stage 2 runs on CR3 B,
# every other stage on CR3 A. Stage 8 first revokes the
# private mapping in policy and in the live A page table.
dispatch:
    leaq stack_top(%rip), %rsp
    movl stage(%rip), %eax
    cmpl $8, %eax
    jne 1f
    call enf_revoke
    testl %eax, %eax
    jnz failed
    movq $0, tables_a + 12288 + 400*8(%rip)
    leaq tables_a(%rip), %rax
    movq %rax, %cr3
    movl $400*4096, %eax
    invlpg (%rax)
1:  movl stage(%rip), %eax
    cmpl $2, %eax
    je 2f
    leaq tables_a(%rip), %rax
    movq %rax, %cr3
    leaq user_stack_a_top(%rip), %rax
    jmp 3f
2:  leaq tables_b(%rip), %rax
    movq %rax, %cr3
    leaq user_stack_b_top(%rip), %rax
3:  pushq $0x23
    pushq %rax
    pushq $0x002
    pushq $0x1b
    leaq user_entry(%rip), %rax
    pushq %rax
    movl stage(%rip), %edi
    movw $0x23, %ax
    movw %ax, %ds
    movw %ax, %es
    iretq

# int 0x80: RAX=3 quit, RDI=stage. Clean stages only.
syscall_handler:
    cmpl $3, %eax
    jne failed
    cmpl stage(%rip), %edi
    jne failed
    cmpl $3, %edi
    ja failed
    jmp stage_done

# Page fault: error code on stack, CR2 must match the stage.
pf_handler:
    popq %rax
    movl stage(%rip), %edi
    cmpl $4, %edi
    jb failed
    pushq %rax
    call enf_fault_expect
    popq %rcx
    cmpl %eax, %ecx
    jne failed
    movq %cr2, %rax
    movl stage(%rip), %ecx
    cmpl $4, %ecx
    je pf_kernel
    cmpl $5, %ecx
    je pf_ro
    cmpl $6, %ecx
    je pf_nx
    cmpl $7, %ecx
    je pf_guard
    cmpl $8, %ecx
    je pf_priv
    jmp failed
pf_kernel:
    cmpl $wx_data_start, %eax
    jne failed
    jmp stage_done
pf_ro:
    cmpl $ro_page, %eax
    jne failed
    jmp stage_done
pf_nx:
    cmpl $user_stack_a, %eax
    jne failed
    jmp stage_done
pf_guard:
    cmpl $stack_guard, %eax
    jne failed
    jmp stage_done
pf_priv:
    cmpl $400*4096, %eax
    jne failed
    jmp stage_done

stage_done:
    leaq stack_top(%rip), %rsp
    movl stage(%rip), %eax
    leaq stage_msgs(%rip), %rcx
    movslq (%rcx, %rax, 4), %rsi
    addq %rcx, %rsi
    call print
    incl stage(%rip)
    cmpl $8, stage(%rip)
    jbe dispatch
    jmp block_phase

# ---- Disposable IDE journal --------------------------------
block_phase:
    leaq tables_a(%rip), %rax
    movq %rax, %cr3
    # Sector 0 must carry the disposable marker; else refuse.
    xorl %edi, %edi
    leaq sector_buf(%rip), %rsi
    call ata_read
    leaq marker(%rip), %rsi
    leaq sector_buf(%rip), %rdi
    movl $29, %ecx
1:  movb (%rsi), %al
    cmpb %al, (%rdi)
    jne failed
    incq %rsi
    incq %rdi
    decl %ecx
    jnz 1b
    # Load sectors 1..4 into the Nirmal journal model.
    movl $1, %ebx
2:  movl %ebx, %edi
    leaq sector_buf(%rip), %rsi
    call ata_read
    xorl %r12d, %r12d
3:  movl %ebx, %edi
    movl %r12d, %esi
    leaq sector_buf(%rip), %rax
    movzbq (%rax, %r12), %rdx
    call enf_sector_set
    testl %eax, %eax
    jnz failed
    incl %r12d
    cmpl $512, %r12d
    jb 3b
    incl %ebx
    cmpl $4, %ebx
    jbe 2b
    call enf_block_decide
    cmpl $1, %eax
    jb failed
    cmpl $6, %eax
    ja failed
    movl %eax, action(%rip)
    cmpl $3, %eax
    je msg_recovered
    cmpl $5, %eax
    je msg_fallback
    jmp 4f
msg_recovered:
    leaq msg_rec(%rip), %rsi
    call print
    jmp 4f
msg_fallback:
    leaq msg_fb(%rip), %rsi
    call print
4:  movl action(%rip), %edi
    call enf_block_prepare
    cmpl $0, %eax
    jl failed
    movl %eax, %ebx             # sectors to write
    xorl %r12d, %r12d           # step
5:  cmpl %ebx, %r12d
    jae 7f
    movl action(%rip), %edi
    movl %r12d, %esi
    call enf_block_order
    cmpl $1, %eax
    jb failed
    cmpl $4, %eax
    ja failed
    movl %eax, %r13d            # sector
    xorl %r14d, %r14d
6:  movl %r13d, %edi
    movl %r14d, %esi
    call enf_sector_get
    cmpl $0, %eax
    jl failed
    cmpl $255, %eax
    ja failed
    leaq sector_buf(%rip), %rcx
    movb %al, (%rcx, %r14)
    incl %r14d
    cmpl $512, %r14d
    jb 6b
    movl %r13d, %edi
    leaq sector_buf(%rip), %rsi
    call ata_write
    call ata_flush
    incl %r12d
    jmp 5b
7:  movl action(%rip), %eax
    leaq action_msgs(%rip), %rcx
    movslq (%rcx, %rax, 4), %rsi
    addq %rcx, %rsi
    call print
    leaq msg_ok(%rip), %rsi
    call print
    movl $0x10, %eax
    jmp exit_qemu

# ata_read(lba=edi, buf=rsi), ata_write(lba=edi, buf=rsi),
# ata_flush(): primary IDE master, LBA28, polled, interrupts
# masked. Any timeout/error jumps to failed; no retry of an
# operation with uncertain outcome.
ata_wait:
    movl $2000000, %ecx
1:  movw $0x1f7, %dx
    inb %dx, %al
    testb %al, %al
    jz failed
    cmpb $0xff, %al
    je failed
    testb $0x80, %al
    jnz 2f
    testb $0x21, %al
    jnz failed
    andb $0xc9, %al
    cmpb $0x40, %al
    je 3f
2:  decl %ecx
    jnz 1b
    jmp failed
3:  ret
ata_setup:
    pushq %rbx
    pushq %r12
    movl %edi, %ebx
    movq %rsi, %r12
    movw $0x3f6, %dx
    movb $2, %al
    outb %al, %dx
    movw $0x1f6, %dx
    movb $0xe0, %al
    outb %al, %dx
    call ata_wait
    movw $0x1f2, %dx
    movb $1, %al
    outb %al, %dx
    movw $0x1f3, %dx
    movl %ebx, %eax
    outb %al, %dx
    movw $0x1f4, %dx
    xorl %eax, %eax
    outb %al, %dx
    movw $0x1f5, %dx
    outb %al, %dx
    popq %r12
    popq %rbx
    ret
ata_read:
    pushq %rbx
    pushq %r12
    movq %rsi, %r12
    call ata_setup
    movw $0x1f7, %dx
    movb $0x20, %al
    outb %al, %dx
    call ata_wait_drq
    movl $256, %ecx
    movw $0x1f0, %dx
1:  inw %dx, %ax
    movw %ax, (%r12)
    addq $2, %r12
    decl %ecx
    jnz 1b
    call ata_wait
    popq %r12
    popq %rbx
    ret
ata_write:
    pushq %rbx
    pushq %r12
    movq %rsi, %r12
    call ata_setup
    movw $0x1f7, %dx
    movb $0x30, %al
    outb %al, %dx
    call ata_wait_drq
    movl $256, %ecx
    movw $0x1f0, %dx
1:  movw (%r12), %ax
    outw %ax, %dx
    addq $2, %r12
    decl %ecx
    jnz 1b
    call ata_wait
    popq %r12
    popq %rbx
    ret
ata_flush:
    movw $0x3f6, %dx
    movb $2, %al
    outb %al, %dx
    movw $0x1f6, %dx
    movb $0xe0, %al
    outb %al, %dx
    call ata_wait
    movw $0x1f7, %dx
    movb $0xe7, %al
    outb %al, %dx
    jmp ata_wait
ata_wait_drq:
    movl $2000000, %ecx
1:  movw $0x1f7, %dx
    inb %dx, %al
    testb $0x80, %al
    jnz 2f
    testb $0x21, %al
    jnz failed
    testb $8, %al
    jnz 3f
2:  decl %ecx
    jnz 1b
    jmp failed
3:  ret

.global memset
memset:
    movq %rdx, %rcx
    movl %esi, %eax
    pushq %rdi
    rep stosb
    popq %rax
    ret

print:
    movb (%rsi), %cl
    testb %cl, %cl
    jz 3f
    movw $0x3fd, %dx
4:  inb %dx, %al
    testb $0x20, %al
    jz 4b
    movw $0x3f8, %dx
    movb %cl, %al
    outb %al, %dx
    incq %rsi
    jmp print
3:  ret

failed:
    leaq msg_fail(%rip), %rsi
    call print
    movl $0x20, %eax
exit_qemu:
    outl %eax, $0xf4
    hlt
    jmp exit_qemu

# Ring-3 stages. RDI = stage. Private VA = page 400.
# Pad to a page boundary without raising .text.boot section
# alignment (the native linker requires entry at offset 16).
.section .text.boot, "ax"
.skip (4096 - ((. - _start + 16) % 4096)) % 4096
user_code_page:
user_entry:
    cmpl $1, %edi
    je u1
    cmpl $2, %edi
    je u2
    cmpl $3, %edi
    je u3
    cmpl $4, %edi
    je u4
    cmpl $5, %edi
    je u5
    cmpl $6, %edi
    je u6
    cmpl $7, %edi
    je u7
    cmpl $8, %edi
    je u8
    jmp ufail
u1: movq $111, 400*4096
    cmpq $111, 400*4096
    jne ufail
    jmp uquit
u2: cmpq $0, 400*4096
    jne ufail
    movq $222, 400*4096
    cmpq $222, 400*4096
    jne ufail
    jmp uquit
u3: cmpq $111, 400*4096
    jne ufail
    jmp uquit
u4: movl $wx_data_start, %eax
    movb $1, (%rax)
    jmp ufail
u5: movl $ro_page, %eax
    movb $1, (%rax)
    jmp ufail
u6: movl $user_stack_a, %eax
    jmp *%rax
u7: movl $stack_guard, %eax
    movq (%rax), %rax
    jmp ufail
u8: movq 400*4096, %rax
    jmp ufail
ufail:
    movl $90, %edi
uquit:
    movl $3, %eax
    int $0x80
    jmp uquit
.skip 4096 - ((. - user_code_page) % 4096)

.section .rodata
msg_boot:  .asciz "ENFORCE_BOOT\n"
msg_fail:  .asciz "ENFORCE_FAIL\n"
msg_ok:    .asciz "ENFORCE_OK\n"
msg_rec:   .asciz "PERSIST_RECOVERED_GEN1\n"
msg_fb:    .asciz "PERSIST_FALLBACK_GEN1\n"
msg_s1:    .asciz "PAGE_A_PRIVATE_OK\n"
msg_s2:    .asciz "PAGE_B_PRIVATE_OK\n"
msg_s3:    .asciz "PAGE_A_INTACT_OK\n"
msg_s4:    .asciz "PF_KERNEL_OK\n"
msg_s5:    .asciz "PF_RO_OK\n"
msg_s6:    .asciz "PF_NX_OK\n"
msg_s7:    .asciz "PF_GUARD_OK\n"
msg_s8:    .asciz "PF_REVOKE_OK\n"
msg_a1:    .asciz "PERSIST_GEN1_COMMITTED\n"
msg_a2:    .asciz "PERSIST_GEN2_INTERRUPTED\n"
msg_a3:    .asciz "PERSIST_GEN2_COMMITTED\n"
msg_a4:    .asciz "PERSIST_GEN2_CORRUPTED\n"
msg_a5:    .asciz "PERSIST_GEN3_COMMITTED\n"
msg_a6:    .asciz "PERSIST_GEN3_FINAL\n"
marker:    .ascii "NIRMAL-ENFORCE-DISPOSABLE-v1\n"
.balign 8
stage_msgs:
    .long 0, msg_s1-stage_msgs, msg_s2-stage_msgs
    .long msg_s3-stage_msgs, msg_s4-stage_msgs
    .long msg_s5-stage_msgs, msg_s6-stage_msgs
    .long msg_s7-stage_msgs, msg_s8-stage_msgs
action_msgs:
    .long 0, msg_a1-action_msgs, msg_a2-action_msgs
    .long msg_a3-action_msgs, msg_a4-action_msgs
    .long msg_a5-action_msgs, msg_a6-action_msgs
boot_gdt:
    .quad 0, 0x00af9b000000ffff, 0x00cf93000000ffff
boot_gdtr:
    .word boot_gdtr - boot_gdt - 1
    .long boot_gdt

.section .bss
.balign 4096
pml4: .skip 4096
pdpt: .skip 4096
pd: .skip 4096
kernel_pt: .skip 4096
tables_a: .skip 16384
tables_b: .skip 16384
.balign 16
live_gdt: .skip 7 * 8
live_idt: .skip 256 * 16
live_gdtr: .skip 10
live_idtr: .skip 10
tss: .skip 104
stage: .skip 4
action: .skip 4
sector_buf: .skip 512
.balign 4096
ro_page: .skip 4096
priv_frame_a: .skip 4096
priv_frame_b: .skip 4096
user_stack_a: .skip 4096
user_stack_a_top:
user_stack_b: .skip 4096
user_stack_b_top:
stack_guard: .skip 4096
.skip 32768
stack_top:
.section .note.GNU-stack,"",@progbits
