
use core::arch::asm;
use crate::arch::x86_32::interrupts::IDT;
use crate::core::process::{ProcessStatus, ProcessControlBlock};
use crate::core::scheduler::SCHEDULER;

pub unsafe fn init() {
    // IRQ0 is mapped to 32 (0x20)
    let timer_handler_addr = timer_handler_asm as u32;
    IDT.set_handler(32, timer_handler_addr);
}

// Assembly stub
core::arch::global_asm!(
    r#"
    .section .text
    .global timer_handler_asm
    timer_handler_asm:
        pusha
        call timer_handler
        popa
        iret
    "#,
    options(att_syntax)
);

extern "C" {
    fn timer_handler_asm();
}

#[no_mangle]
pub unsafe extern "C" fn timer_handler() {
    // Send EOI to PIC
    crate::arch::x86_32::io::outb(0x20, 0x20);

    // Schedule next process
    if let Some(mut scheduler) = SCHEDULER.try_lock() {
        if let Some(_next_stack) = scheduler.schedule() {
            // Context switch would happen here
            // trigger_switch(next_stack);
        }
    }
}
