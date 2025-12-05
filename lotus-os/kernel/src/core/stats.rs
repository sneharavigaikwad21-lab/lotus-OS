// kernel/src/core/stats.rs

use spin::Mutex;

#[derive(Debug, Clone, Copy, Default)]
pub struct MemoryStats {
    pub total_allocated: u64,
    pub total_freed: u64,
    pub current_usage: u64,
    pub alloc_count: u32,
    pub free_count: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SchedulerStats {
    pub context_switches: u64,
    pub processes_created: u32,
    pub processes_exited: u32,
}

pub struct SystemStats {
    pub memory: MemoryStats,
    pub scheduler: SchedulerStats,
}

impl SystemStats {
    pub const fn new() -> Self {
        SystemStats {
            memory: MemoryStats {
                total_allocated: 0,
                total_freed: 0,
                current_usage: 0,
                alloc_count: 0,
                free_count: 0,
            },
            scheduler: SchedulerStats {
                context_switches: 0,
                processes_created: 0,
                processes_exited: 0,
            },
        }
    }
}

pub static STATS: Mutex<SystemStats> = Mutex::new(SystemStats::new());

pub fn update_alloc_stats(size: usize) {
    let mut stats = STATS.lock();
    stats.memory.total_allocated += size as u64;
    stats.memory.current_usage += size as u64;
    stats.memory.alloc_count += 1;
}

pub fn update_dealloc_stats(size: usize) {
    let mut stats = STATS.lock();
    stats.memory.total_freed += size as u64;
    stats.memory.current_usage -= size as u64;
    stats.memory.free_count += 1;
}

pub fn update_context_switch_stats() {
    let mut stats = STATS.lock();
    stats.scheduler.context_switches += 1;
}

pub fn update_process_created_stats() {
    let mut stats = STATS.lock();
    stats.scheduler.processes_created += 1;
}
