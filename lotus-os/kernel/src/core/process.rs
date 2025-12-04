// kernel/src/core/process.rs

use crate::arch::x86_32::CpuContext;
use alloc::collections::BTreeMap;
use spin::Mutex;
use core::sync::atomic::{AtomicU32, Ordering};
use alloc::vec::Vec;

pub type Pid = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Ready,
    Running,
    Blocked,
    Terminated,
}

#[derive(Debug, Clone)]
pub struct ProcessControlBlock {
    pub pid: Pid,
    pub parent_pid: Pid,
    pub state: ProcessState,

    // Context (CPU state)
    pub context: CpuContext,

    // Execution state
    pub entry_point: u32,
    pub kernel_stack: u32, // Pointer to top of kernel stack
    pub user_stack: u32,
    pub kernel_stack_area: Vec<u8>, // Actual stack memory

    // Timing
    pub ticks_allocated: u32,
    pub ticks_used: u32,
    pub last_scheduled: u64,
    pub total_runtime: u64,
}

impl ProcessControlBlock {
    pub fn new(pid: Pid, parent_pid: Pid, entry_point: u32) -> Self {
        // Allocate 16KB kernel stack
        let stack_size = 16 * 1024;
        let mut stack = Vec::with_capacity(stack_size);
        // SAFETY: Initialization with zeros is safe for u8
        unsafe { stack.set_len(stack_size); }
        for i in 0..stack_size { stack[i] = 0; }

        let stack_bottom = stack.as_ptr() as u32;
        let mut stack_top = stack_bottom + stack_size as u32;

        // Prepare initial stack frame for context_switch
        // It pops: ebp, edi, esi, edx, ecx, ebx, eax, eflags, then RET (eip)
        // Stack grows down. We push in reverse order of pops?
        // No, we push in order:
        // [High Addr]
        // EIP (Return Address)
        // EBP
        // EDI
        // ESI
        // EDX
        // ECX
        // EBX
        // EAX
        // EFLAGS
        // [Low Addr] <- ESP

        unsafe {
            let push = |val: u32, sp: &mut u32| {
                *sp -= 4;
                *(*sp as *mut u32) = val;
            };

            // Push EIP (Entry Point) - this is where RET will jump to
            push(entry_point, &mut stack_top);

            // Push EBP
            push(0, &mut stack_top);

            // Push EDI, ESI, EDX, ECX, EBX, EAX
            for _ in 0..6 {
                push(0, &mut stack_top);
            }

            // Push EFLAGS (Interrupts enabled = 0x200)
            push(0x200, &mut stack_top);
        }

        let mut context = CpuContext::new();
        context.esp = stack_top;
        context.eip = entry_point;
        context.eflags = 0x200;
        // CS, DS, etc should be set to Kernel segments for now (Flat model)
        context.cs = 0x08;
        context.ds = 0x10;
        context.es = 0x10;
        context.ss = 0x10;

        ProcessControlBlock {
            pid,
            parent_pid,
            state: ProcessState::Ready,
            context,
            entry_point,
            kernel_stack: stack_top,
            user_stack: 0, // Not used in ring 0 threads
            kernel_stack_area: stack,
            ticks_allocated: 10,
            ticks_used: 0,
            last_scheduled: 0,
            total_runtime: 0,
        }
    }
}

pub struct ProcessTable {
    pub processes: BTreeMap<Pid, ProcessControlBlock>,
    next_pid: AtomicU32,
}

impl ProcessTable {
    pub const fn new() -> Self {
        ProcessTable {
            processes: BTreeMap::new(),
            next_pid: AtomicU32::new(1),
        }
    }

    pub fn allocate_pid(&self) -> Pid {
        self.next_pid.fetch_add(1, Ordering::SeqCst)
    }

    pub fn add_process(&mut self, pcb: ProcessControlBlock) {
        self.processes.insert(pcb.pid, pcb);
    }

    pub fn get_process(&self, pid: Pid) -> Option<&ProcessControlBlock> {
        self.processes.get(&pid)
    }

    pub fn get_process_mut(&mut self, pid: Pid) -> Option<&mut ProcessControlBlock> {
        self.processes.get_mut(&pid)
    }
}

pub static PROCESS_TABLE: Mutex<ProcessTable> = Mutex::new(ProcessTable::new());

/// Creates a new kernel process that will start at `entry_point`.
pub fn create_process_with_entry(parent_pid: Pid, entry_point: u32) -> Pid {
    let mut pt = PROCESS_TABLE.lock();
    let pid = pt.allocate_pid();
    let pcb = ProcessControlBlock::new(pid, parent_pid, entry_point);
    pt.add_process(pcb);

    // Add to scheduler ready queue
    use crate::core::scheduler::SCHEDULER;
    SCHEDULER.lock().add_ready(pid);

    pid
}

pub fn save_process_context(pid: Pid, ctx: &CpuContext) {
    let mut pt = PROCESS_TABLE.lock();
    if let Some(p) = pt.get_process_mut(pid) {
        p.context = *ctx;
    }
}

pub fn load_process_context(pid: Pid) -> Option<CpuContext> {
    let pt = PROCESS_TABLE.lock();
    pt.get_process(pid).map(|p| p.context)
}
