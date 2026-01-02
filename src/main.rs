#![allow(bad_asm_style)]
#![no_main]
#![no_std]

use core::panic::PanicInfo; 
use core::arch::global_asm;
use core::fmt::{self, Write};
use core::ops::Add;


// Custom helpers for bitmask

const MBI_MEMLOWER_MASK: u32 = 1 << 0;
const MBI_BOOT_DEVICE: u32 = 1 << 1;
const MBI_BOOT_LOADER_NAME: u32 = 1 << 9;

fn has(flags: u32, mask: u32) -> bool {
    (flags & mask) != 0
}

#[repr(C, packed)]
struct MultibootInfo {
    flags: u32, 
    mem_lower: u32,
    mem_upper: u32,
    boot_device: u32,
    cmdline: u32,
    mods_count: u32,
    mods_addr: u32,
    syms: [u8; 16],
    mmap_length: u32,
    mmap_addr: u32,
    drives_length: u32,
    drives_addr: u32,
    config_table: u32,
    boot_loader_name: u32,
    apm_table: u32,
    vbe_stuff: [u8; 16],
}   

global_asm!(include_str!("boot.s"));

#[no_mangle]
pub unsafe extern "C" fn memset(s: *mut u8, c: i32, n: usize) -> *mut u8 {
    let c = c as u8;
    for i in 0..n {
        *s.add(i) = c;
    }    

    s
    
}

impl Write for TerminalWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write(s.as_bytes());
        Ok(())
    }
}

#[no_mangle]
pub extern "C" fn kernel_main(mbi_ptr: *const MultibootInfo) -> ! {
    let mut terminal_writer = TerminalWriter::new();
    
    unsafe {
        if has((*mbi_ptr).flags, MBI_BOOT_LOADER_NAME) {

            let boot_name_addr = (*mbi_ptr).boot_loader_name;
            let name_bytes = core::slice::from_raw_parts(boot_name_addr as *const u8, 4);

            terminal_writer.write(name_bytes);

            terminal_writer.putchar(b'\n');
            terminal_writer.write(name_bytes);
        }
    }

    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}


#[allow(dead_code)]
enum VgaColor {
    Black = 0,
	Blue = 1,
	Green = 2,
	Cyan = 3,
	Red = 4,
	Magenta = 5,
	Brown = 6,
	LightGrey = 7,
	DarkGrey = 8,
	LightBlue = 9,
	LightGreen = 10,
	LightCyan = 11,
	LightRed = 12,
	LightMagenta = 13,
	LightBrown = 14,
	White = 15,
}


#[inline]
const fn vga_entry_color(fg: VgaColor, bg: VgaColor) -> u8 {
    fg as u8 | (bg as u8) << 4
}

#[inline]
const fn vga_entry(uc: u8, color: u8) -> u16 {
    (uc as u16) | (color as u16) << 8
}

#[allow(dead_code)]
const VGA_BUFFER_ADDR: usize = 0xb8000;
const VGA_WIDTH: usize = 80;
const VGA_HEIGHT: usize = 25;

struct TerminalWriter {
    terminal_row: usize,
    terminal_column: usize,
    terminal_color: u8,
    terminal_buffer: *mut u16,
}


impl TerminalWriter {
    fn new() -> TerminalWriter {
        let terminal_row = 0;
        let terminal_column = 0;
        let terminal_color = vga_entry_color(VgaColor::LightGrey, VgaColor::Black);
        let terminal_buffer = 0xB8000 as *mut u16;


        for y in 0..VGA_HEIGHT {
            for x in 0..VGA_WIDTH {
                let index = y * VGA_WIDTH + x;
                unsafe {
                    *terminal_buffer.add(index) = vga_entry(b' ', terminal_color);
                }
            }
        }

        TerminalWriter {
            terminal_row,
            terminal_column,
            terminal_color,
            terminal_buffer,
        }
    }

    #[allow(dead_code)]
    fn terminal_setcolor(&mut self, color: u8) {
        self.terminal_color = color;
    }

    fn putentryat(&mut self, c: u8, color: u8, x: usize, y: usize) {
        let index = y * VGA_WIDTH + x;
        unsafe {
            *self.terminal_buffer.add(index) = vga_entry(c, color);
        }
    }

    fn put_u32(&mut self, mut num: u32) {
        if num == 0 {
            self.putchar(b'0');
            return;
        }
        
        let mut div: u32  = 1;
 
        while num / div > 10 {
            div  *= 10;
        }

        while div > 0 {
            let digit = num / div;
            self.putchar(b'0' + digit as u8);
            num %= div;
            div /= 10;
        }
 
    }


    fn put_i32(&mut self, mut num: i32) {
        if num == 0 {
            self.putchar(b'0');
            return;
        }

        if num < 0 {
            self.putchar(b'-');     
            num = -num;
        }
        self.put_u32(num as u32);   
    }

    fn putchar(&mut self, c: u8) {

        if c == b'\n' {
            self.terminal_row += 1;
            self.terminal_column = 0;
            return;

        }

        self.putentryat(
            c,
            self.terminal_color,
            self.terminal_column,
            self.terminal_row
        );
        self.terminal_column += 1;
        if self.terminal_column == VGA_WIDTH {
            self.terminal_column = 0;
            self.terminal_row += 1;
            if self.terminal_row == VGA_HEIGHT {
                self.terminal_row = 0;
            }
        }
    }

    fn write(&mut self, data: &[u8]) {
        for c in data {
            self.putchar(*c);
        }
    }


}

