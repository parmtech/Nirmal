/* A relocation-free x86-64 Linux PIE with no dynamic interpreter. */
ENTRY(_start)
PHDRS {
  read_only PT_LOAD FILEHDR PHDRS FLAGS(4);
  code PT_LOAD FLAGS(5);
  writable PT_LOAD FLAGS(6);
  stack PT_GNU_STACK FLAGS(6);
}
SECTIONS {
  . = SIZEOF_HEADERS;
  .rodata : { *(.rodata .rodata.*) } :read_only
  . += CONSTANT(MAXPAGESIZE);
  .text : { *(.text .text.*) } :code
  . += CONSTANT(MAXPAGESIZE);
  .data : { *(.data .data.*) } :writable
  .bss : {
    *(.bss .bss.[!d]* .bss.d[!r]* .bss.dr[!e]*)
    *(COMMON)
    *(.bss.dream_output .bss.dream_stream)
    *(.bss.*)
  } :writable
  .got : { *(.got .got.*) } :writable
  .plt : { *(.plt .plt.*) } :code
  .rela.dyn : { *(.rela.dyn .rela.plt) } :read_only
  .rel.dyn : { *(.rel.dyn .rel.plt) } :read_only
  .relr.dyn : { *(.relr.dyn) } :read_only
  ASSERT(SIZEOF(.got) + SIZEOF(.plt) + SIZEOF(.rela.dyn) + SIZEOF(.rel.dyn)
         + SIZEOF(.relr.dyn) == 0, "loader-free image requires zero runtime relocations")
  /DISCARD/ : { *(.dynamic .dynsym .dynstr .gnu.hash .hash .comment .eh_frame .eh_frame_hdr .note.gnu.build-id) }
}
