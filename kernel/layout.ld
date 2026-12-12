/* SPDX-License-Identifier: Apache-2.0 */
OUTPUT_FORMAT(elf64-x86-64)
ENTRY(_start)
PHDRS {
    code PT_LOAD FLAGS(5);
    data PT_LOAD FLAGS(6);
}
SECTIONS {
    . = 1M;
    .multiboot : { KEEP(*(.multiboot)) } :code
    .text : {
        *(.text.boot)
        nirmal_start = .;
        *(.text .text.*)
        nirmal_end = .;
    } :code
    .rodata : { *(.rodata .rodata.*) } :code
    . = ALIGN(4096);
    wx_data_start = .;
    .data : { BYTE(0) *(.data .data.*) } :data
    .bss (NOLOAD) : ALIGN(4096) {
        bss_start = .;
        *(.bss .bss.*) *(COMMON)
        . = ALIGN(16);
        bss_end = .;
    } :data
    ASSERT(bss_end <= 2M, "bootstrap mappings exhausted")
    /DISCARD/ : { *(.eh_frame*) *(.note*) *(.comment) }
}
