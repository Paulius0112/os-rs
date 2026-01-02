# Bootloader and Multiboot: Getting Your OS to Boot

When you press the power button on your computer, a complex sequence of events unfolds before your operating system can start running. Understanding this boot process is fundamental to OS development, and in this article, I'll explain how I got my Rust-based operating system to boot using the Multiboot specification and GRUB bootloader.

## What is a Bootloader?

Before diving into the technical details, let's understand what a bootloader actually is and why we need it. When your computer starts, the CPU begins executing code from a specific memory address. However, your operating system kernel is stored on disk, not in memory. The bootloader is a small program that bridges this gap: it's responsible for loading your kernel from disk into memory and then transferring control to it.

In the early days of computing, bootloaders were simple programs that fit in the first 512 bytes of a disk (the Master Boot Record, or MBR). Modern systems use more sophisticated bootloaders like GRUB (Grand Unified Bootloader), which can understand filesystems, load modules, and provide a menu for selecting which OS to boot.

## Why Multiboot?

The Multiboot specification is a standard that defines how a bootloader should load a kernel. Before Multiboot, each OS had its own boot protocol, making it difficult for bootloaders to support multiple operating systems. Multiboot provides a common interface that both bootloaders and kernels can follow.

The key benefits of Multiboot are:

1. **Standardization**: Any Multiboot-compliant bootloader (like GRUB) can load any Multiboot-compliant kernel
2. **Information**: The bootloader provides crucial information about the system, especially the memory map
3. **Simplicity**: The kernel doesn't need to probe hardware or parse complex boot structures

For my OS project, using Multiboot means I can leverage GRUB's capabilities without writing my own bootloader from scratch. This lets me focus on the kernel itself rather than the low-level boot code.

## The Multiboot Header

The Multiboot specification requires that your kernel binary contain a special header within the first 8 kilobytes. This header tells the bootloader three things:

1. **Magic Number** (0x1BADB002): This identifies your binary as a Multiboot kernel
2. **Flags**: What features your kernel supports and what information it needs
3. **Checksum**: A value that ensures the header is valid (MAGIC + FLAGS + CHECKSUM must equal 0)

Here's the assembly code I used to create this header:

```assembly
.set ALIGN,    1<<0    /* Align modules on page boundaries */
.set MEMINFO,  1<<1    /* Provide memory map */
.set FLAGS,    ALIGN | MEMINFO
.set MAGIC,    0x1BADB002
.set CHECKSUM, -(MAGIC + FLAGS)

.section .multiboot,"a"
    .align 4
    .long MAGIC
    .long FLAGS
    .long CHECKSUM
```

The `ALIGN` flag tells GRUB to align loaded modules on page boundaries (useful for paging later), and `MEMINFO` requests that GRUB provide a memory map. The memory map is crucial because it tells us which regions of physical memory are available for use and which are reserved (like the kernel itself, or memory-mapped hardware).

The checksum is calculated as the negative of the sum of the magic number and flags. This ensures that if you add all three values together, you get zero, which provides a simple integrity check. If the header is corrupted, the checksum won't match, and GRUB will refuse to load the kernel.

## Setting Up the Stack

Before we can jump into Rust code, we need to set up a valid stack. The stack is a region of memory used for function calls, local variables, and temporary storage. Rust (and most compiled languages) expects a valid stack pointer to be set up before any code runs.

In my boot assembly code, I allocate 16 kilobytes for the stack:

```assembly
.section .bss,"aw",@nobits
    .align 16
stack_bottom:
    .space 16384                 /* 16 KiB */
stack_top:
```

The `.bss` section contains uninitialized data (the "BSS" stands for "Block Started by Symbol"). This is perfect for a stack since we don't need it to have any particular initial values—we just need a region of memory.

The entry point then sets up the stack pointer:

```assembly
_start:
    .code32
    movl $stack_top, %esp        /* Set stack pointer to top */
    pushl %ebx                   /* Save Multiboot info pointer */
    call kernel_main             /* Jump to Rust */
```

Why `stack_top` and not `stack_bottom`? The stack grows downward in memory. When you push something onto the stack, the stack pointer decreases. So we start at the top (highest address) and work our way down.

GRUB passes a pointer to the Multiboot information structure in the `EBX` register. We push this onto the stack so we can pass it as an argument to our Rust `kernel_main` function.

## Understanding the Multiboot Information Structure

When GRUB loads our kernel, it creates a structure containing information about the system. This structure is crucial because it tells us about available memory, boot devices, command-line arguments, and more.

In Rust, I defined this structure as a packed C struct:

```rust
#[repr(C, packed)]
pub struct MultibootInfo {
    pub flags: u32, 
    pub mem_lower: u32,
    pub mem_upper: u32,
    pub boot_device: u32,
    pub cmdline: u32,
    pub mods_count: u32,
    pub mods_addr: u32,
    pub syms: [u8; 16],
    pub mmap_length: u32,    // Length of memory map in bytes
    pub mmap_addr: u32,      // Pointer to memory map entries
    // ... more fields
}
```

The `#[repr(C, packed)]` attribute is critical here. By default, Rust may add padding bytes between struct fields to align them on word boundaries for performance. However, the Multiboot specification defines this structure in C, which doesn't add padding by default. The `packed` attribute tells Rust to match C's layout exactly, preventing any padding that would break the structure.

The two most important fields for my OS are `mmap_length` and `mmap_addr`. These tell us where the memory map is located and how large it is. The memory map is an array of entries, each describing a region of physical memory.

## Parsing the Memory Map

The memory map is perhaps the most important piece of information the bootloader provides. It tells us which regions of physical memory are available for use and which are reserved. This is essential because:

1. We can't use memory where the kernel itself is loaded
2. We can't use memory-mapped hardware regions
3. We need to know what memory is actually available for our allocator

Each memory map entry has this structure:

```rust
#[repr(C, packed)]
pub struct MultibootMmapEntry {
    pub size: u32,        // Size of this entry (includes size field)
    pub base_addr: u64,   // Starting address of the memory region
    pub length: u64,      // Length of the memory region
    pub r#type: u32,      // 1 = available, 2 = reserved, etc.
}
```

The `r#type` field uses Rust's raw identifier syntax (`r#`) because `type` is a reserved keyword in Rust. The value `1` means the region is available RAM that we can use, while `2` means it's reserved (perhaps for hardware or the kernel itself).

To parse the memory map, I convert the raw pointer into a Rust slice:

```rust
pub unsafe fn parse_mmap_entries(&self) -> &[MultibootMmapEntry] {
    let num_of_elems = self.mmap_length as usize 
        / core::mem::size_of::<MultibootMmapEntry>();
    core::slice::from_raw_parts(
        self.mmap_addr as *const MultibootMmapEntry, 
        num_of_elems
    )
}
```

This function is marked `unsafe` because we're creating a slice from a raw pointer. We're trusting that:
1. The bootloader provided valid data
2. The memory map entries are properly formatted
3. The addresses are valid and the memory is readable

In a production OS, you'd want to add validation here, but for learning purposes, trusting the bootloader is reasonable since GRUB is well-tested software.

## The Complete Boot Flow

Let me walk through the complete sequence of events from power-on to kernel execution:

1. **BIOS/UEFI Initialization**: When you power on, the firmware initializes hardware and performs basic system checks.

2. **Bootloader Loading**: The firmware reads the bootloader (GRUB) from disk and loads it into memory. GRUB then reads its configuration and presents a menu (if configured).

3. **Kernel Detection**: GRUB reads your kernel binary from disk and looks for the Multiboot header in the first 8KB. If it finds the magic number and valid checksum, it knows this is a Multiboot kernel.

4. **Kernel Loading**: GRUB loads your kernel binary into memory at a conventional address (typically 1MB, to avoid the first megabyte which contains important BIOS data structures).

5. **Mode Setup**: GRUB switches the CPU into 32-bit protected mode. This is a CPU mode that provides memory protection and segmentation, but is simpler than 64-bit long mode.

6. **Control Transfer**: GRUB jumps to your `_start` function, passing a pointer to the Multiboot information structure in the `EBX` register.

7. **Stack Setup**: Your assembly code sets up the stack pointer and pushes the Multiboot info pointer.

8. **Rust Entry**: Control transfers to your Rust `kernel_main` function, which can now parse the Multiboot information and initialize your OS.

## Key Learnings and Challenges

Building this boot process taught me several important lessons:

**Linker Scripts Matter**: The linker script (linker.ld) is crucial. It ensures your kernel loads at the correct address (1MB+) and that the Multiboot header appears in the first 8KB of the binary. The linker script also defines symbols like `KERNEL_START` and `KERNEL_END`, which we use to know where our kernel is in memory.

**Stack Before Everything**: Rust's standard library and most compiled code expect a valid stack. You can't use Rust features that require allocation or even simple function calls until you've set up a stack in assembly.

**C ABI Compatibility**: When interfacing with bootloader-provided data structures, you must match the C ABI exactly. The `#[repr(C, packed)]` attribute is your friend here, but you must be careful about field ordering and types.

**Trust but Verify**: While we trust the bootloader's data in this implementation, a production OS should validate the memory map entries, check for reasonable values, and handle edge cases.

**32-bit Protected Mode**: GRUB loads us in 32-bit protected mode, not 64-bit long mode. This is actually simpler to start with, and we can switch to 64-bit mode later if needed (though that requires setting up paging first).

## Why This Foundation Matters

Getting the boot process right is foundational to everything else. Without a proper boot setup:
- You can't load your kernel
- You don't know what memory is available
- You can't initialize your memory allocator
- You can't set up proper memory protection

The Multiboot specification and GRUB handle a lot of complexity for us, but understanding what's happening under the hood is essential for debugging issues and understanding how your OS fits into the larger system.

In my next article, I'll explain how I used this memory map information to build a working memory allocator, which is the next critical piece needed before you can use Rust's standard collections like `Vec` and `String`.
