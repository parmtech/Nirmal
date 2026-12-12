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
    .writable : { *(.data .data.*) } :image
    /* The shell's private, zeroed data page is supplied by prepare(). */
    .bss 0x802000 (NOLOAD) : { *(.bss .bss.* COMMON) } :NONE
    ASSERT(SIZEOF(.bss) <= 4096, "shell data page exhausted")
    ASSERT(SIZEOF(.writable) == 0, "user image must be immutable")
    /DISCARD/ : { *(.eh_frame*) *(.note*) *(.comment) }
}
