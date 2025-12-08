
use super::process::{ProcessControlBlock, ProcessStatus};
use spin::Mutex;

// Simple round-robin scheduler
pub struct Scheduler {
    processes: [Option<ProcessControlBlock>; 32], // Fixed size for v0.1
    current_pid: usize,
}

impl Scheduler {
    pub const fn new() -> Self {
        Self {
            processes: [None; 32],
            current_pid: 0,
        }
    }

    pub fn add_process(&mut self, process: ProcessControlBlock) -> Result<u32, &'static str> {
        for (i, slot) in self.processes.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(process);
                return Ok(i as u32);
            }
        }
        Err("Process table full")
    }

    pub fn schedule(&mut self) -> Option<usize> {
        // Find next ready process
        let start = (self.current_pid + 1) % 32;
        let mut i = start;

        loop {
            if let Some(p) = &self.processes[i] {
                if p.status == ProcessStatus::Ready {
                    self.current_pid = i;
                    return Some(p.stack_pointer);
                }
            }

            i = (i + 1) % 32;
            if i == start {
                break;
            }
        }
        None
    }
}

pub static SCHEDULER: Mutex<Scheduler> = Mutex::new(Scheduler::new());
