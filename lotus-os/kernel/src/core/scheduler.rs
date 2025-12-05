// kernel/src/core/scheduler.rs

use alloc::collections::VecDeque;
use spin::Mutex;
use crate::core::process::{PROCESS_TABLE, Pid, ProcessState};
use crate::core::stats::update_context_switch_stats;

pub struct Scheduler {
    pub ready_queue: VecDeque<Pid>,
    pub current_pid: Pid,
    pub total_processes: u32,
    pub context_switches: u64,
    pub ticks_since_schedule: u32,
}

impl Scheduler {
    pub const fn new() -> Self {
        Scheduler {
            ready_queue: VecDeque::new(),
            current_pid: 0, // 0 = Idle
            total_processes: 0,
            context_switches: 0,
            ticks_since_schedule: 0,
        }
    }

    pub fn schedule(&mut self) -> Pid {
        // If current process was running, put it back in queue unless it blocked/exited
        if self.current_pid != 0 {
             let mut pt = PROCESS_TABLE.lock();
             if let Some(p) = pt.get_process_mut(self.current_pid) {
                 if p.state == ProcessState::Running {
                     p.state = ProcessState::Ready;
                     self.ready_queue.push_back(self.current_pid);
                 }
             }
        }

        // Get next process from queue
        if let Some(pid) = self.ready_queue.pop_front() {
            self.current_pid = pid;
            self.context_switches += 1;
            update_context_switch_stats();

            // Update process state
            let mut pt = PROCESS_TABLE.lock();
            if let Some(p) = pt.get_process_mut(pid) {
                p.state = ProcessState::Running;
            }

            pid
        } else {
            // Idle process
            self.current_pid = 0;
            0
        }
    }

    pub fn add_ready(&mut self, pid: Pid) {
        if !self.ready_queue.contains(&pid) {
            self.ready_queue.push_back(pid);
            self.total_processes += 1; // Simplistic counter

            let mut pt = PROCESS_TABLE.lock();
            if let Some(p) = pt.get_process_mut(pid) {
                p.state = ProcessState::Ready;
            }
        }
    }

    pub fn remove_ready(&mut self, pid: Pid) {
        if let Some(pos) = self.ready_queue.iter().position(|&x| x == pid) {
            self.ready_queue.remove(pos);
            // total_processes might need decrement if exiting, but here just removing from ready
        }
    }

    pub fn set_current(&mut self, pid: Pid) {
        self.current_pid = pid;
    }

    pub fn get_current(&self) -> Pid {
        self.current_pid
    }

    pub fn is_ready(&self, pid: Pid) -> bool {
        self.ready_queue.contains(&pid)
    }
}

pub static SCHEDULER: Mutex<Scheduler> = Mutex::new(Scheduler::new());
