/* --- force AT&T syntax & 32-bit mode --- */
.att_syntax prefix

/* ===== Multiboot header constants ===== */
.set ALIGN,    1<<0
.set MEMINFO,  1<<1
.set FLAGS,    ALIGN | MEMINFO
.set MAGIC,    0x1BADB002
.set CHECKSUM, -(MAGIC + FLAGS)

/* ===== Multiboot header (must be within first 8 KiB of file) ===== */
.section .multiboot,"a"
    .align 4
    .long MAGIC
    .long FLAGS
    .long CHECKSUM

/* ===== Stack (16 KiB, 16-byte aligned) ===== */
.section .bss,"aw",@nobits
    .align 16
stack_bottom:
    .space 16384                 /* 16 KiB */
stack_top:

/* ===== Entry point ===== */
.section .text
    .globl _start
    .type _start, @function
_start:
    .code32

    /* Set up 32-bit stack pointer */
    movl $stack_top, %esp        /* AT&T: sized mov with immediate */
    
    pushl %ebx
    /* Jump into Rust */
    call kernel_main

1:  hlt
    jmp 1b

.size _start, . - _start
