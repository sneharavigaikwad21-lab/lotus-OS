use x86::dtables::{DescriptorTablePointer, lidt};
use x86::segmentation::SegmentSelector;
use core::arch::{asm, global_asm};
use super::io::{outb, inb};

// Default interrupt handler stub in assembly
global_asm!(
    r#"
    .section .text
    .global _default_int_handler_asm
    _default_int_handler_asm:
        pusha
        call default_int_handler
        popa
        iret
    "#,
    options(att_syntax)
);

extern "C" {
    fn _default_int_handler_asm();
}

#[repr(C, packed)]
pub struct InterruptStackFrame {
    pub instruction_pointer: u32,
    pub code_segment: u32,
    pub cpu_flags: u32,
    pub stack_pointer: u32,
    pub stack_segment: u32,
}

#[no_mangle]
pub unsafe extern "C" fn default_int_handler() {
    // Send EOI to both PICs just in case
    outb(0x20, 0x20);
    outb(0xA0, 0x20);
}

// IDT Entry
#[derive(Debug, Clone, Copy, Default)]
#[repr(C, packed)]
pub struct IdtEntry {
    offset_low: u16,
    selector: u16,
    reserved: u8,
    flags: u8,
    offset_high: u16,
}

impl IdtEntry {
    pub fn new(offset: u32, selector: u16, flags: u8) -> Self {
        IdtEntry {
            offset_low: (offset & 0xFFFF) as u16,
            selector,
            reserved: 0,
            flags,
            offset_high: ((offset >> 16) & 0xFFFF) as u16,
        }
    }
}

pub struct Idt {
    entries: [IdtEntry; 256],
}

impl Idt {
    pub const fn new() -> Self {
        Idt {
            entries: [IdtEntry { offset_low: 0, selector: 0, reserved: 0, flags: 0, offset_high: 0 }; 256]
        }
    }

    pub fn set_handler(&mut self, entry: u8, handler: u32) {
        // Flags: Present(1) | DPL(00) | 0 | GateType(1110 = 32-bit Interrupt Gate)
        let flags = 0x8E;
        self.entries[entry as usize] = IdtEntry::new(handler, 0x08, flags); // 0x08 is Kernel Code segment
    }

    pub fn load(&'static self) {
        let ptr = DescriptorTablePointer {
            limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: self.entries.as_ptr() as *const _,
        };
        unsafe { lidt(&ptr) };
    }
}

pub static mut IDT: Idt = Idt::new();

// PIC constants
const PIC1: u16 = 0x20;
const PIC2: u16 = 0xA0;
const PIC1_COMMAND: u16 = PIC1;
const PIC1_DATA: u16 = PIC1 + 1;
const PIC2_COMMAND: u16 = PIC2;
const PIC2_DATA: u16 = PIC2 + 1;

// Remap PIC to avoid conflict with CPU exceptions (0-31)
pub unsafe fn init_pic() {
    let _a1 = inb(PIC1_DATA);
    let _a2 = inb(PIC2_DATA);

    outb(PIC1_COMMAND, 0x11); // ICW1_INIT | ICW1_ICW4
    outb(PIC2_COMMAND, 0x11);

    outb(PIC1_DATA, 0x20); // Map master to 32 (0x20)
    outb(PIC2_DATA, 0x28); // Map slave to 40 (0x28)

    outb(PIC1_DATA, 0x04); // Master has slave at IRQ2
    outb(PIC2_DATA, 0x02); // Slave connected to Master IRQ2

    outb(PIC1_DATA, 0x01); // 8086 mode
    outb(PIC2_DATA, 0x01);

    // Unmask all interrupts for now to test handling (or mask all except timer/keyboard later)
    outb(PIC1_DATA, 0x00);
    outb(PIC2_DATA, 0x00);
}

// PIT Constants
const PIT_CHANNEL0: u16 = 0x40;
const PIT_COMMAND: u16 = 0x43;
const PIT_FREQUENCY: u32 = 1193182;
const TARGET_FREQUENCY: u32 = 1000; // 1000 Hz

pub unsafe fn init_pit() {
    // Mode 3 (square wave), binary mode
    let divisor = PIT_FREQUENCY / TARGET_FREQUENCY;
    outb(PIT_COMMAND, 0x36);
    outb(PIT_CHANNEL0, (divisor & 0xFF) as u8);
    outb(PIT_CHANNEL0, ((divisor >> 8) & 0xFF) as u8);
}

// Wrapper to set up IDT
pub unsafe fn init() {
    use crate::drivers::serial;
    serial::print_str("  [INT] Disable interrupts\n");
    // Disable interrupts
    asm!("cli", options(nomem, nostack));

    // Remap PIC
    serial::print_str("  [INT] Remap PIC\n");
    init_pic();

    // Initialize PIT
    serial::print_str("  [INT] Init PIT\n");
    init_pit();

    // Set up default handlers for all interrupts
    serial::print_str("  [INT] Set handlers\n");
    let handler_addr = _default_int_handler_asm as u32;
    for i in 0..256 {
        IDT.set_handler(i as u8, handler_addr);
    }

    // Load IDT
    serial::print_str("  [INT] Load IDT\n");
    IDT.load();

    // Enable interrupts now that handlers are present
    serial::print_str("  [INT] Enable interrupts\n");
    asm!("sti", options(nomem, nostack));
    serial::print_str("  [INT] Done\n");
}
