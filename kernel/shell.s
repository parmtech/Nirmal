# SPDX-License-Identifier: Apache-2.0
.section .text.entry,"ax"
.code64
.global _start
_start:
    cld
    call shell_main
    ud2
.section .note.GNU-stack,"",@progbits
