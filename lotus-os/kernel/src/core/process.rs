
use crate::arch::x86_32::context_switch;

#[derive(Copy, Clone, PartialEq)]
pub enum ProcessStatus {
    Ready,
    Running,
    Blocked,
    Terminated,
}

#[derive(Copy, Clone)]
pub struct ProcessControlBlock {
    pub id: u32,
    pub stack_pointer: usize,
    pub page_directory: usize,
    pub status: ProcessStatus,
    pub parent_id: u32,
}

impl ProcessControlBlock {
    pub fn new(id: u32, entry_point: usize) -> Self {
        // TODO: allocate stack and page directory
        Self {
            id,
            stack_pointer: 0, // placeholder
            page_directory: 0, // placeholder
            status: ProcessStatus::Ready,
            parent_id: 0,
        }
    }
}
