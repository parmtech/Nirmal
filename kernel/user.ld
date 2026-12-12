/* SPDX-License-Identifier: Apache-2.0 */
OUTPUT_FORMAT(elf64-x86-64)
ENTRY(_start)
PHDRS {
    image PT_LOAD FLAGS(5);
}
SECTIONS {
    . = 0x800000;
    .text : {
        KEEP(*(.text.entry))
        *(.text .text.*)
    } :image
    .rodata : { *(.rodata .rodata.*) } :image
    ASSERT(_start == 0x800000, "unexpected user entry")
    ASSERT(. <= 0x802000, "user image exceeds two pages")
    .writable : { *(.data .data.* .bss .bss.* COMMON) } :image
    ASSERT(SIZEOF(.writable) == 0, "user image must be immutable")
    /DISCARD/ : { *(.eh_frame*) *(.note*) *(.comment) }
}
