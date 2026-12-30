# SPDX-License-Identifier: Apache-2.0
# QEMU page-table + ring-3 syscall shim (NIR-OS-02/03/04 slice):
# Multiboot v1 entry and a bootstrap W^X identity map (adapted
# from kernel/qemu_wire.s) get to long mode; then the Nirmal
# payload (kernel/qemu_pt_syscall.nirmal) builds the live GDT
# (kernel/user segments + TSS), IDT (DPL-3 int 0x80 trap gate,
# DPL-0 page-fault gate) and a fresh 4-level page table with
# the checked builders. This shim copies the built words into
# its tables, loads lgdt/ltr/lidt, switches CR3 to the
# Nirmal-built map, drops to ring 3 on the user code/stack
# pages, and services int 0x80 through the Nirmal syscall
# decision (grant mask + shape + user-range). Ring 3 checks
# ABI_VERSION, PRINTs, probes an unknown service, times 10000
# ABI_VERSION calls with rdtsc, then writes a kernel page and
# must page-fault (US isolation). Serial markers per stage;
# isa-debug-exit 0x10 on success (QEMU status 33), 0x20 on
# any failure (status 65).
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
2:  orl $3, %eax               # present + writable, NX high dword
    movl %eax, kernel_pt(, %ecx, 8)
    movl $0x80000000, kernel_pt + 4(, %ecx, 8)
    jmp 4f
3:  orl $1, %eax               # present, read-only, executable
    movl %eax, kernel_pt(, %ecx, 8)
    movl $0, kernel_pt + 4(, %ecx, 8)
    jmp 4f
5:  movl $0, kernel_pt(, %ecx, 8)
    movl $0, kernel_pt + 4(, %ecx, 8)
4:  incl %ecx
    cmpl $512, %ecx
    jb 1b
    movl %cr4, %eax
    orl $0x620, %eax           # PAE, OSFXSR, OSXMMEXCPT
    movl %eax, %cr4
    movl $pml4, %eax
    movl %eax, %cr3
    movl $0xc0000080, %ecx     # EFER
    rdmsr
    orl $0x900, %eax           # EFER.LME + EFER.NXE (W^X)
    wrmsr
    lgdt boot_gdtr
    movl %cr0, %eax
    andl $0xfffffff3, %eax     # clear EM and TS
    orl $0x80010003, %eax      # PG, WP, MP, PE
    movl %eax, %cr0
    ljmp $0x08, $long_mode

.code64
long_mode:
    movw $0x10, %ax
    movw %ax, %ss
    movw %ax, %ds
    movw %ax, %es
    leaq stack_top(%rip), %rsp
    # COM1, 115200 baud, 8N1 (same init as kernel/start.s).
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
    call nirmal_export_gdt_build
    testl %eax, %eax
    jnz failed
    leaq syscall_handler(%rip), %rdi
    leaq pf_handler(%rip), %rsi
    call nirmal_export_idt_build
    testl %eax, %eax
    jnz failed
    # pt_build(pdpt, pd, pt, data_page, user_code, user_stack,
    # guard): page numbers are address >> 12.
    leaq new_pdpt(%rip), %rdi
    leaq new_pd(%rip), %rsi
    leaq new_pt(%rip), %rdx
    movl $wx_data_start, %ecx
    shrl $12, %ecx
    movl $user_code_page, %r8d
    shrl $12, %r8d
    movl $user_stack_page, %r9d
    shrl $12, %r9d
    movl $stack_guard, %eax
    shrl $12, %eax
    pushq %rax
    call nirmal_export_pt_build
    addq $8, %rsp
    testl %eax, %eax
    jnz failed

    # Copy the 7 built GDT words (null, kernel/user code+data,
    # TSS low/high).
    xorl %ebx, %ebx
1:  movl %ebx, %edi
    call nirmal_export_gdt_word
    leaq live_gdt(%rip), %rcx
    movq %rax, (%rcx, %rbx, 8)
    incl %ebx
    cmpl $7, %ebx
    jb 1b
    # Copy IDT gates 14 and 128; the rest stays not-present.
    movl $14, %edi
    xorl %esi, %esi
    call nirmal_export_idt_word
    movq %rax, live_idt + 224(%rip)
    movl $14, %edi
    movl $1, %esi
    call nirmal_export_idt_word
    movq %rax, live_idt + 232(%rip)
    movl $128, %edi
    xorl %esi, %esi
    call nirmal_export_idt_word
    movq %rax, live_idt + 2048(%rip)
    movl $128, %edi
    movl $1, %esi
    call nirmal_export_idt_word
    movq %rax, live_idt + 2056(%rip)

    # TSS: rsp0 = kernel stack top, iomap base past the limit
    # (no IO permission bitmap: ring 3 port IO faults).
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
    leaq msg_gdt_idt(%rip), %rsi
    call print

    # Copy the four Nirmal-built page tables, ORing the
    # separate NX flag into bit 63 of each entry.
    xorl %ebx, %ebx          # table
3:  xorl %r12d, %r12d        # slot
4:  movl %ebx, %edi
    movl %r12d, %esi
    call nirmal_export_pt_word
    movq %rax, %r13
    movl %ebx, %edi
    movl %r12d, %esi
    call nirmal_export_pt_nx
    testl %eax, %eax
    jz 5f
    movabs $0x8000000000000000, %rax
    orq %rax, %r13
5:  leaq new_pml4(%rip), %rcx
    movl %ebx, %eax
    shll $12, %eax
    addq %rax, %rcx
    movq %r13, (%rcx, %r12, 8)
    incl %r12d
    cmpl $512, %r12d
    jb 4b
    incl %ebx
    cmpl $4, %ebx
    jb 3b
    # Switch to the Nirmal-built map (identity, so execution
    # continues; the CR3 load flushes the TLB).
    leaq new_pml4(%rip), %rax
    movq %rax, %cr3
    leaq msg_pt(%rip), %rsi
    call print

    # Drop to ring 3: iretq frame SS/RSP/RFLAGS/CS/RIP.
    pushq $0x23
    leaq user_stack_top(%rip), %rax
    pushq %rax
    pushq $0x002   # IF=0: no timer IRQ gate yet
    pushq $0x1b
    leaq user_entry(%rip), %rax
    pushq %rax
    movw $0x23, %ax
    movw %ax, %ds
    movw %ax, %es
    iretq

# int 0x80 handler (ring 0 on the TSS stack): RAX=service,
# RDI=ptr/arg, RSI=len. The Nirmal decision returns the ABI
# result; PRINT bytes are copied to COM1 only after it passes.
syscall_handler:
    pushq %rbx
    pushq %rcx
    pushq %rdx
    pushq %rsi
    pushq %rdi
    pushq %r8
    pushq %r9
    pushq %r10
    pushq %r11
    pushq %r12
    movq %rax, %rbx          # service
    movq %rdi, %r10          # ptr
    movq %rsi, %r11          # len
    movl $1018, %edi         # shell grant mask
    movl %ebx, %esi
    movq %r10, %rdx
    movl %r11d, %ecx
    movl $user_code_page, %r8d
    shrl $12, %r8d
    movl $user_stack_page, %r9d
    shrl $12, %r9d
    pushq %r10
    pushq %r11
    call nirmal_export_syscall_decide
    popq %r11
    popq %r10
    cmpq $1000, %rax
    jl 9f
    cmpq $1255, %rax
    jle quit_path
9:
    movq %rax, %r12
    cmpq $1, %rbx
    jne 6f
    testq %rax, %rax
    js 6f
    # PRINT approved: copy exactly len bytes from user ptr.
    movq %r10, %rsi
    movq %r11, %rcx
7:  testq %rcx, %rcx
    jz 6f
    movb (%rsi), %al
    pushq %rcx
    pushq %rsi
    movb %al, %cl
    movw $0x3fd, %dx
8:  inb %dx, %al
    testb $0x20, %al
    jz 8b
    movw $0x3f8, %dx
    movb %cl, %al
    outb %al, %dx
    popq %rsi
    popq %rcx
    incq %rsi
    decq %rcx
    jmp 7b
6:  movq %r12, %rax
    popq %r12
    popq %r11
    popq %r10
    popq %r9
    popq %r8
    popq %rdi
    popq %rsi
    popq %rdx
    popq %rcx
    popq %rbx
    iretq
quit_path:
    # QUIT (1000+code): only code 0 is success in this proof.
    cmpq $1000, %rax
    jne failed
    leaq msg_quit(%rip), %rsi
    call print
    jmp finish

# Page-fault handler: the ring-3 write to a kernel page must
# fault with error 0x7 (present + write + user) at the kernel
# data address. Anything else is a failure. On the expected
# fault, abandon the user frame and finish in ring 0.
pf_handler:
    popq %rax                # error code
    cmpq $7, %rax
    jne failed
    movq %cr2, %rax
    cmpl $wx_data_start, %eax
    jne failed
    leaq stack_top(%rip), %rsp
    leaq msg_pf(%rip), %rsi
    call print
    jmp finish

finish:
    # Report the ring-3 rdtsc total for 10000 int 0x80 calls,
    # stored by user code at user_stack_top-16.
    leaq msg_cycles(%rip), %rsi
    call print
    movq user_stack_top - 16(%rip), %rax
    call print_u64
    leaq msg_nl(%rip), %rsi
    call print
    leaq msg_ok(%rip), %rsi
    call print
    movl $0x10, %eax
    jmp exit_qemu

# memset: the payload's table storage lowering references it;
# byte fill, SysV args rdi=dst esi=byte rdx=len, returns dst.
.global memset
memset:
    movq %rdx, %rcx
    movl %esi, %eax
    pushq %rdi
    rep stosb
    popq %rax
    ret

# print_u64: unsigned decimal in %rax to COM1.
print_u64:
    pushq %rbx
    leaq num_buf + 32(%rip), %rbx
    movb $0, (%rbx)
    movl $10, %ecx
1:  xorl %edx, %edx
    divq %rcx
    addb $48, %dl
    decq %rbx
    movb %dl, (%rbx)
    testq %rax, %rax
    jnz 1b
    movq %rbx, %rsi
    call print
    popq %rbx
    ret

# print: NUL-terminated string in %rsi to COM1. Clobbers rax/rcx/rdx.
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
    movl $0x20, %eax
exit_qemu:
    outl %eax, $0xf4
    hlt
    jmp exit_qemu

# Ring-3 code on its own user page. No kernel data access:
# every check goes through int 0x80, failure is QUIT 90+.
.section .text.user, "ax"
.balign 4096
user_code_page:
user_entry:
    movl $9, %eax            # ABI_VERSION
    xorl %edi, %edi
    xorl %esi, %esi
    int $0x80
    cmpl $1, %eax
    jne user_fail
    movl $1, %eax            # PRINT
    leaq user_msg(%rip), %rdi
    movl $user_msg_len, %esi
    int $0x80
    cmpl $user_msg_len, %eax
    jne user_fail
    movl $2, %eax            # reserved/unknown service
    xorl %edi, %edi
    xorl %esi, %esi
    int $0x80
    cmpl $-38, %eax
    jne user_fail
    movl $1, %eax            # PRINT of a kernel pointer: -22
    movl $wx_data_start, %edi
    movl $4, %esi
    int $0x80
    cmpl $-22, %eax
    jne user_fail
    # Time 10000 ABI_VERSION traps with rdtsc.
    rdtsc
    shlq $32, %rdx
    orq %rdx, %rax
    movq %rax, %rbx
    movl $10000, %ecx
1:  movl $9, %eax
    xorl %edi, %edi
    xorl %esi, %esi
    int $0x80
    decl %ecx
    jnz 1b
    rdtsc
    shlq $32, %rdx
    orq %rdx, %rax
    subq %rbx, %rax
    movq %rax, user_stack_top - 16(%rip)
    # Write a kernel page: must page-fault (US=0), never land.
    movl $wx_data_start, %eax
    movb $1, (%rax)
    # Reached only if isolation is broken.
    movl $91, %edi
    jmp user_quit
user_fail:
    movl $90, %edi
user_quit:
    movl $3, %eax            # QUIT, code in RDI... ABI v1
    movl %edi, %esi          # carries it in the len slot here
    xorl %edi, %edi
    int $0x80
    jmp user_quit
user_msg: .ascii "USER_PRINT_OK\n"
user_msg_len = . - user_msg
.balign 4096

.section .rodata
msg_boot:       .asciz "NIRMAL_PT_SYSCALL_BOOT\n"
msg_gdt_idt:    .asciz "GDT_IDT_TSS_OK\n"
msg_pt:         .asciz "PAGETABLE_CR3_OK\n"
msg_pf:         .asciz "USER_ISOLATION_PF_OK\n"
msg_quit:       .asciz "USER_QUIT_OK\n"
msg_cycles:     .asciz "SYSCALL_10000_CYCLES="
msg_nl:         .asciz "\n"
msg_ok:         .asciz "NIRMAL_PT_SYSCALL_OK\n"
.balign 8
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
new_pml4: .skip 4096
new_pdpt: .skip 4096
new_pd: .skip 4096
new_pt: .skip 4096
.balign 16
live_gdt: .skip 7 * 8
live_idt: .skip 256 * 16
live_gdtr: .skip 10
live_idtr: .skip 10
tss: .skip 104
num_buf: .skip 40
.balign 4096
user_stack_page: .skip 4096
user_stack_top:
.balign 4096
stack_guard: .skip 4096
.skip 32768
stack_top:
.section .note.GNU-stack,"",@progbits
