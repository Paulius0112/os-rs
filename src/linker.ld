ENTRY(_start)

/* Multiboot constants */
MB_MAGIC    = 0x1BADB002;
MB_FLAGS    = 0x00000003;          /* ALIGN | MEMINFO */
MB_CHECKSUM = -(MB_MAGIC + MB_FLAGS);

SECTIONS
{
  /* Conventional kernel load address (virtual) */
  . = 1M;

  /* Multiboot header MUST be within the first 8 KiB of the FILE.
     Putting it as the very first output section guarantees that. */
  .multiboot ALIGN(4) : {
    LONG(MB_MAGIC)
    LONG(MB_FLAGS)
    LONG(MB_CHECKSUM)
  }

  .text : { *(.text*) }
  .rodata : { *(.rodata*) }
  .data  : { *(.data*) }
  .bss   : { *(.bss*) *(COMMON) }
}
