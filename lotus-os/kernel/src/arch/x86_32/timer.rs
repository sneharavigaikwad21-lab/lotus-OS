// kernel/src/arch/x86_32/timer.rs

use core::sync::atomic::{AtomicU32, Ordering};
use crate::core::scheduler::SCHEDULER;
use super::io::outb;
use core::arch::asm;
use super::context_switch::context_switch;
use crate::core::process::{PROCESS_TABLE, ProcessState};
use crate::arch::x86_32::CpuContext;

// AtomicU64 is not available on all 32-bit targets without atomic CAS support instructions (like cmpxchg8b)
// We will use AtomicU32 for now to avoid target feature complexity or use a Mutex if needed.
// Or just use two AtomicU32s.
static TICK_COUNT_LOW: AtomicU32 = AtomicU32::new(0);
static TICK_COUNT_HIGH: AtomicU32 = AtomicU32::new(0);

static TICKS_SINCE_SWITCH: AtomicU32 = AtomicU32::new(0);
const TICKS_PER_SLICE: u32 = 10; // 10ms

// External assembly stub that saves context and calls this
#[no_mangle]
pub unsafe extern "C" fn timer_handler() {
    // 1. Increment tick counter
    let low = TICK_COUNT_LOW.fetch_add(1, Ordering::Relaxed);
    if low == u32::MAX {
        TICK_COUNT_HIGH.fetch_add(1, Ordering::Relaxed);
    }

    let ticks = TICKS_SINCE_SWITCH.fetch_add(1, Ordering::Relaxed);

    // 2. Acknowledge interrupt (EOI)
    outb(0x20, 0x20);

    // 3. Check for preemption
    if ticks >= TICKS_PER_SLICE {
        TICKS_SINCE_SWITCH.store(0, Ordering::Relaxed);

        // Schedule next process
        let mut scheduler = SCHEDULER.lock();
        let old_pid = scheduler.get_current();
        let new_pid = scheduler.schedule();

        if old_pid != new_pid {
            // Context switch needed
            drop(scheduler); // Drop scheduler lock

            // Get contexts
            let mut pt = PROCESS_TABLE.lock();

            // Unsafe raw pointer usage to bypass borrow checker for switch
            let old_ctx_ptr: *mut CpuContext = if let Some(old_p) = pt.get_process_mut(old_pid) {
                &mut old_p.context as *mut _
            } else {
                core::ptr::null_mut()
            };

            let new_ctx_ptr: *const CpuContext = if let Some(new_p) = pt.get_process(new_pid) {
                &new_p.context as *const _
            } else {
                core::ptr::null()
            };

            drop(pt); // Release process table lock

            if !old_ctx_ptr.is_null() && !new_ctx_ptr.is_null() {
                context_switch(old_ctx_ptr, new_ctx_ptr);
            }
        }
    }
}

// Assembly wrapper
core::arch::global_asm!(
    r#"
    .section .text
    .global timer_entry
    timer_entry:
        pusha
        push %ds
        push %es
        push %fs
        push %gs

        call timer_handler

        pop %gs
        pop %fs
        pop %es
        pop %ds
        popa
        iret
    "#,
    options(att_syntax)
);

extern "C" {
    pub fn timer_entry();
}

pub fn init() {
    // Register Timer (IRQ0 -> 0x20)
    use crate::arch::x86_32::interrupts::IDT;
    unsafe {
        IDT.set_handler(0x20, timer_entry as u32);
    }
}
