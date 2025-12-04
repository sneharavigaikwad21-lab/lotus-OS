// kernel/src/lib.rs - Kernel library root
#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]
#![allow(dead_code)]

pub mod arch;           // Architecture-specific (x86-32)
pub mod core;           // Core kernel (scheduler, memory, IPC)
pub mod drivers;        // Kernel drivers (VGA, PIT)
pub mod sync;           // Synchronization primitives

use ::core::panic::PanicInfo;

/// Panic handler - called on kernel panic
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // Write to VGA: "KERNEL PANIC"
    loop {
        unsafe { ::core::arch::asm!("hlt") }
    }
}
