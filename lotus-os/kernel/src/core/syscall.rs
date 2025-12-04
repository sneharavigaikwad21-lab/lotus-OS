// kernel/src/core/syscall.rs

use crate::core::ipc::{sys_ipc_send, sys_ipc_try_receive, IpcMessage};
use crate::core::scheduler::SCHEDULER;
use core::arch::asm;

// Syscall numbers
const SYSCALL_EXIT: u32 = 1;
const SYSCALL_IPC_SEND: u32 = 50;
const SYSCALL_IPC_RECV: u32 = 51;
const SYSCALL_GETPID: u32 = 52;
const SYSCALL_SCHED_YIELD: u32 = 53;

// Helper to get current PID
fn current_pid() -> u32 {
    SCHEDULER.lock().get_current()
}

// Dispatcher
#[no_mangle]
pub extern "C" fn handle_syscall(num: u32, arg1: u32, arg2: u32, arg3: u32) -> i32 {
    match num {
        SYSCALL_EXIT => {
            0
        },
        SYSCALL_IPC_SEND => {
            let sender = current_pid();
            // arg1=dest, arg2=type, arg3=val1
            let msg = IpcMessage::with_args(sender, arg1, arg2, arg3, 0, 0);
            match sys_ipc_send(arg1, msg) {
                Ok(_) => 0,
                Err(e) => e,
            }
        },
        SYSCALL_IPC_RECV => {
            match sys_ipc_try_receive(current_pid()) {
                Ok(Some(msg)) => msg.arg1 as i32,
                Ok(None) => -11, // EAGAIN
                Err(e) => e,
            }
        },
        SYSCALL_GETPID => current_pid() as i32,
        SYSCALL_SCHED_YIELD => 0,
        _ => -1, // ENOSYS
    }
}

// Assembly wrapper for INT 0x80
core::arch::global_asm!(
    r#"
    .section .text
    .global syscall_entry
    syscall_entry:
        push %edx
        push %ecx
        push %ebx
        push %eax
        call handle_syscall
        add $16, %esp
        iret
    "#,
    options(att_syntax)
);

extern "C" {
    pub fn syscall_entry();
}

pub fn init() {
    // Register INT 0x80 in IDT
    use crate::arch::x86_32::interrupts::IDT;
    unsafe {
        IDT.set_handler(0x80, syscall_entry as u32);
    }
}
