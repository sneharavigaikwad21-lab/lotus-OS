// kernel/src/lib.rs - Kernel library root
#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]
#![feature(alloc_error_handler)]
#![allow(dead_code)]

extern crate alloc;

pub mod arch;           // Architecture-specific (x86-32)
pub mod core;           // Core kernel (scheduler, memory, IPC)
pub mod drivers;        // Kernel drivers (VGA, PIT)
pub mod sync;           // Synchronization primitives
pub mod memory;         // Memory management (New!)

use ::core::panic::PanicInfo;
use alloc::alloc::Layout;
use memory::allocator::{HeapAllocator, Locked};

/// Panic handler - called on kernel panic
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // Write to VGA: "KERNEL PANIC"
    loop {
        unsafe { ::core::arch::asm!("hlt") }
    }
}

#[alloc_error_handler]
fn alloc_error_handler(layout: Layout) -> ! {
    panic!("allocation error: {:?}", layout)
}

unsafe impl alloc::alloc::GlobalAlloc for Locked<HeapAllocator> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.lock().alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.lock().dealloc(ptr, layout)
    }
}

// 1MB Heap (Reduced for Phase 1 memory map compatibility)
static mut HEAP_MEMORY: [u8; 1 * 1024 * 1024] = [0; 1 * 1024 * 1024];

#[global_allocator]
static ALLOCATOR: Locked<HeapAllocator> = Locked::new(HeapAllocator::new());

// Initialize heap in kmain or before use
pub unsafe fn init_heap() {
    let heap_start = HEAP_MEMORY.as_ptr() as usize;
    ALLOCATOR.lock().init(heap_start, 1 * 1024 * 1024);
}
