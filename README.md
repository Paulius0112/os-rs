# Rust OS - Article 1: Bootloader and Multiboot

A minimal x86 kernel written in Rust demonstrating bootloader concepts and Multiboot specification.

## What's Implemented

- Multiboot header for GRUB compatibility
- 16KB stack allocation in .bss section
- VGA text mode terminal output (80x25)
- Protected mode entry point

## Prerequisites

- Rust nightly toolchain
- `rust-src` component: `rustup component add rust-src`
- Cross-compiler: `i686-elf-gcc` (or adjust linker in `.cargo/config.toml`)
- QEMU for testing: `qemu-system-i386`
- GRUB tools: `grub-mkrescue`, `xorriso`

## Building

```bash
cargo build --release
```

## Running with QEMU

```bash
# Direct kernel boot (no GRUB)
qemu-system-i386 -kernel target/target/release/nixos

# Or create a bootable ISO with GRUB
mkdir -p isofiles/boot/grub
cp target/target/release/nixos isofiles/boot/
echo 'menuentry "nixos" { multiboot /boot/nixos }' > isofiles/boot/grub/grub.cfg
grub-mkrescue -o nixos.iso isofiles
qemu-system-i386 -cdrom nixos.iso
```

## Article

See [articles/1_bootloader_multiboot.md](articles/1_bootloader_multiboot.md) for a detailed explanation of the implementation.
