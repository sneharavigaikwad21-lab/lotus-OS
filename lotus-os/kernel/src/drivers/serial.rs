
use crate::arch::x86_32::io::{inb, outb};

const PORT: u16 = 0x3f8;

pub fn init() {
    unsafe {
        outb(PORT + 1, 0x00);    // Disable all interrupts
        outb(PORT + 3, 0x80);    // Enable DLAB (set baud rate divisor)
        outb(PORT + 0, 0x03);    // Set divisor to 3 (lo byte) 38400 baud
        outb(PORT + 1, 0x00);    //                  (hi byte)
        outb(PORT + 3, 0x03);    // 8 bits, no parity, one stop bit
        outb(PORT + 2, 0xC7);    // Enable FIFO, clear them, with 14-byte threshold
        outb(PORT + 4, 0x0B);    // IRQs enabled, RTS/DSR set
    }
}

pub fn is_transmit_empty() -> bool {
    unsafe { inb(PORT + 5) & 0x20 != 0 }
}

pub fn write_byte(a: u8) {
    while !is_transmit_empty() {}
    unsafe { outb(PORT, a); }
}

pub fn print_str(s: &str) {
    for byte in s.bytes() {
        write_byte(byte);
    }
}
