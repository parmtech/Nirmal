# SPDX-License-Identifier: Apache-2.0
# QEMU wiring shim (NIR-OS-01 slice): Multiboot v1 entry, W^X
# identity map of the first 2 MiB and a bootstrap GDT (adapted
# from kernel/start.s), then the Nirmal payload
# (kernel/qemu_wire.nirmal) builds the real GDT/IDT with the
# checked builders from draft PRs #457/#451 and exercises the
# handle table (#450) and IPC queue (#456) in-guest. This shim
# copies the built descriptor words into its tables, loads them
# with lgdt/lidt, reloads CS/DS/SS from the Nirmal-built GDT,
# and fires int3 + int 0x42 through the Nirmal-built IDT.
# Serial markers, one per stage; isa-debug-exit 0x10 on success
# (QEMU status 33), 0x20 on any failure (status 65).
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
    # Nirmal payload: build GDT/IDT, exercise handle + IPC.
    call nirmal_entry
    testl %eax, %eax
    jnz failed
    leaq int_handler(%rip), %rdi
    call nirmal_export_idt_build
    testl %eax, %eax
    jnz failed
    call nirmal_export_handle_ipc
    testl %eax, %eax
    jnz failed
    leaq msg_handle_ipc(%rip), %rsi
    call print

    # Copy the 5 built GDT words (null + kernel/user code/data).
    xorl %ebx, %ebx
1:  movl %ebx, %edi
    call nirmal_export_gdt_word
    leaq live_gdt(%rip), %rcx
    movq %rax, (%rcx, %rbx, 8)
    incl %ebx
    cmpl $5, %ebx
    jb 1b
    # Copy IDT words for vectors 3 and 0x42; the rest of the
    # table stays zero (not-present) from the bss clear.
    movl $3, %edi
    xorl %esi, %esi
    call nirmal_export_idt_word
    movq %rax, live_idt + 48(%rip)
    movl $3, %edi
    movl $1, %esi
    call nirmal_export_idt_word
    movq %rax, live_idt + 56(%rip)
    movl $66, %edi
    xorl %esi, %esi
    call nirmal_export_idt_word
    movq %rax, live_idt + 1056(%rip)
    movl $66, %edi
    movl $1, %esi
    call nirmal_export_idt_word
    movq %rax, live_idt + 1064(%rip)

    # Load the Nirmal-built GDT and reload every segment from it.
    movw $39, live_gdtr(%rip)  # 5 slots; bss holds no initial values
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
    # Load the Nirmal-built IDT.
    movw $4095, live_idtr(%rip)  # 256 gates
    leaq live_idt(%rip), %rax
    movq %rax, live_idtr + 2(%rip)
    lidt live_idtr(%rip)
    leaq msg_gdt_idt(%rip), %rsi
    call print

    int3
    int $0x42
    cmpq $2, int_count(%rip)
    jne failed
    leaq msg_int(%rip), %rsi
    call print
    leaq msg_ok(%rip), %rsi
    call print
    movl $0x10, %eax
    jmp exit_qemu

int_handler:
    incq int_count(%rip)
    iretq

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

.section .rodata
msg_boot:       .asciz "NIRMAL_QEMU_WIRE_BOOT\n"
msg_handle_ipc: .asciz "HANDLE_IPC_OK\n"
msg_gdt_idt:    .asciz "GDT_IDT_OK\n"
msg_int:        .asciz "INT_OK\n"
msg_ok:         .asciz "NIRMAL_OS_QEMU_OK\n"
.balign 8
boot_gdt:
    # Accessed bits preset: read-only rodata under W^X.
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
.balign 16
live_gdt: .skip 5 * 8
live_idt: .skip 256 * 16
live_gdtr: .skip 10
live_idtr: .skip 10
int_count: .skip 8
.balign 4096
stack_guard: .skip 4096
.skip 32768
stack_top:
.section .note.GNU-stack,"",@progbits
