
use crate::arch::x86_32::interrupts::InterruptStackFrame;

pub fn init() {
    // Registered in IDT (interrupts.rs)
    // IDT Index 0x80 maps to syscall_handler
}

// System call dispatcher
pub extern "C" fn syscall_handler(frame: &mut InterruptStackFrame) {
    // EAX = syscall number
    // EBX, ECX, EDX = arguments
    let syscall_num = unsafe {
        let eax: u32;
        core::arch::asm!("mov {}, eax", out(reg) eax);
        eax
    };

    match syscall_num {
        1 => sys_exit(),
        2 => sys_print(),
        _ => {},
    }
}

fn sys_exit() {
    // Terminate current process
}

fn sys_print() {
    // Print string
}
