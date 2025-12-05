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

use ::core::panic::PanicInfo;
use alloc::alloc::Layout;
use ::core::ptr::null_mut;
use spin::Mutex;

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

// Simple Bump Allocator
struct BumpAllocator {
    heap_start: usize,
    heap_end: usize,
    next: usize,
    allocations: usize,
}

impl BumpAllocator {
    pub const fn new() -> Self {
        BumpAllocator {
            heap_start: 0,
            heap_end: 0,
            next: 0,
            allocations: 0,
        }
    }

    pub unsafe fn init(&mut self, heap_start: usize, heap_size: usize) {
        self.heap_start = heap_start;
        self.heap_end = heap_start + heap_size;
        self.next = heap_start;
    }
}

// Global allocator wrapper with locking
struct Locked<A> {
    inner: Mutex<A>,
}

impl<A> Locked<A> {
    pub const fn new(inner: A) -> Self {
        Locked {
            inner: Mutex::new(inner),
        }
    }
}

unsafe impl alloc::alloc::GlobalAlloc for Locked<BumpAllocator> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let mut allocator = self.inner.lock();
        let alloc_start = allocator.next;
        let alloc_end = match alloc_start.checked_add(layout.size()) {
            Some(end) => end,
            None => return null_mut(),
        };

        if alloc_end > allocator.heap_end {
            return null_mut(); // Out of memory
        }

        // TODO: Handle alignment properly. For now assuming minimal alignment or lucky.
        // Bump next pointer
        allocator.next = alloc_end;
        allocator.allocations += 1;

        alloc_start as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        let mut allocator = self.inner.lock();
        allocator.allocations -= 1;
        if allocator.allocations == 0 {
            allocator.next = allocator.heap_start;
        }
    }
}

// 1MB Heap
static mut HEAP_MEMORY: [u8; 1024 * 1024] = [0; 1024 * 1024];

#[global_allocator]
static ALLOCATOR: Locked<BumpAllocator> = Locked::new(BumpAllocator::new());

// Initialize heap in kmain or before use
pub unsafe fn init_heap() {
    let heap_start = HEAP_MEMORY.as_ptr() as usize;
    ALLOCATOR.inner.lock().init(heap_start, 1024 * 1024);
}
