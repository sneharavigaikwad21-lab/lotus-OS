
use core::sync::atomic::{AtomicUsize, Ordering};

pub struct KernelStats {
    pub uptime: u64,
    pub context_switches: u64,
    pub free_memory: usize,
    pub allocated_bytes: AtomicUsize,
    pub deallocated_bytes: AtomicUsize,
}

pub static mut STATS: KernelStats = KernelStats {
    uptime: 0,
    context_switches: 0,
    free_memory: 0,
    allocated_bytes: AtomicUsize::new(0),
    deallocated_bytes: AtomicUsize::new(0),
};

pub fn update_alloc_stats(size: usize) {
    unsafe {
        STATS.allocated_bytes.fetch_add(size, Ordering::Relaxed);
    }
}

pub fn update_dealloc_stats(size: usize) {
    unsafe {
        STATS.deallocated_bytes.fetch_add(size, Ordering::Relaxed);
    }
}
