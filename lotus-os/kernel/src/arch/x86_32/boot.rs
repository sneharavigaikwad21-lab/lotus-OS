use core::arch::global_asm;

// Multiboot header constants
const MULTIBOOT_MAGIC: u32 = 0x1BADB002;
const MULTIBOOT_ALIGN: u32 = 1 << 0;
const MULTIBOOT_MEMINFO: u32 = 1 << 1;
const MULTIBOOT_FLAGS: u32 = MULTIBOOT_ALIGN | MULTIBOOT_MEMINFO;
const MULTIBOOT_CHECKSUM: u32 = 0u32.wrapping_sub(MULTIBOOT_MAGIC + MULTIBOOT_FLAGS);

#[repr(C, align(4))]
pub struct MultibootHeader {
    magic: u32,
    flags: u32,
    checksum: u32,
}

#[used]
#[link_section = ".multiboot"]
static MULTIBOOT: MultibootHeader = MultibootHeader {
    magic: MULTIBOOT_MAGIC,
    flags: MULTIBOOT_FLAGS,
    checksum: MULTIBOOT_CHECKSUM,
};

// Entry point and stack setup
global_asm!(r#"
.intel_syntax noprefix
.section .text
.global _start
_start:
    /* Setup stack */
    mov esp, offset stack_top

    /* Push Multiboot info (EBX) and Magic (EAX) */
    push ebx
    push eax

    /* Call kernel main */
    call kmain

    /* Halt if kmain returns */
    cli
1:
    hlt
    jmp 1b

.section .bss
.align 16
stack_bottom:
.skip 16384 /* 16 KiB */
stack_top:
"#);

#[no_mangle]
pub unsafe extern "C" fn kmain(magic: u32, mb_info: usize) -> ! {
    // Initialize Core Architecture
    super::cpu::init();       // GDT
    super::memory::init();    // Paging
    super::interrupts::init();// IDT & PIC

    // Initialize Heap
    crate::init_heap();

    // Initialize Core Subsystems (Week 2)
    use crate::core::syscall;
    use crate::arch::x86_32::timer;

    syscall::init(); // Register INT 0x80
    timer::init();   // Register Timer IRQ0

    // Check for Multiboot Modules (Week 3)
    use crate::drivers::vga::{self, Color};
    vga::set_color(Color::LightGreen, Color::Black);
    vga::print_str("Lotus OS v0.1 Booting...\n");
    vga::set_color(Color::White, Color::Black);
    vga::print_str("Kernel initialized successfully.\n");

    if magic == 0x2BADB002 {
        vga::print_str("Multiboot Magic Valid.\n");
        // TODO: Parse mb_info to find modules
        // For now, we assume drivers.bin is loaded
        vga::print_str("Loading Userspace Drivers...\n");
        // Implementation note: Real ELF loading would happen here
    } else {
        vga::set_color(Color::Red, Color::Black);
        vga::print_str("Invalid Multiboot Magic!\n");
    }

    // Test loop
    loop {
        core::arch::asm!("hlt");
    }
}
