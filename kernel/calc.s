# SPDX-License-Identifier: Apache-2.0
.section .text.entry,"ax"
.code64
.global _start
_start:
    call nirmal_entry
    movl %eax, %edi
    movl $3, %eax
    int $0x80
    ud2
.section .note.GNU-stack,"",@progbits
