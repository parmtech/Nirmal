# SPDX-License-Identifier: Apache-2.0
.section .text
.code64
.global console_request, console_address, console_lines, console_input_error
console_request:
    movq %rdi, %rax
    movq %rsi, %rdi
    movq %rdx, %rsi
    int $0x80
    ret
console_address:
    movq %rdi, %rax
    ret
console_lines:
    leaq input_lines(%rip), %rax
    ret
console_input_error:
    movl $65, %edi
    movl $3, %eax
    int $0x80
    ud2
.section .bss
.balign 16
input_lines: .skip 8 * 255
.section .note.GNU-stack,"",@progbits
