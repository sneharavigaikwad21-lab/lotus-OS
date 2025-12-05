// kernel/src/memory/allocator.rs

use alloc::alloc::{GlobalAlloc, Layout};
use core::ptr;
use spin::Mutex;
use crate::core::stats::{update_alloc_stats, update_dealloc_stats};

// Minimum alignment for allocations
const ALIGN: usize = 8;

// Metadata for a free block
struct FreeBlock {
    size: usize,
    next: Option<&'static mut FreeBlock>,
}

impl FreeBlock {
    const fn new(size: usize) -> Self {
        FreeBlock { size, next: None }
    }
}

// The Heap Allocator
pub struct HeapAllocator {
    head: Option<&'static mut FreeBlock>,
    total_allocated: usize,
    total_freed: usize,
}

impl HeapAllocator {
    pub const fn new() -> Self {
        HeapAllocator {
            head: None,
            total_allocated: 0,
            total_freed: 0,
        }
    }

    pub unsafe fn init(&mut self, heap_start: usize, heap_size: usize) {
        self.add_free_region(heap_start, heap_size);
    }

    pub unsafe fn add_free_region(&mut self, addr: usize, size: usize) {
        let start = align_up(addr, ALIGN);
        let end = align_down(addr + size, ALIGN);

        if start >= end {
            return;
        }

        let new_node_ptr = start as *mut FreeBlock;
        new_node_ptr.write(FreeBlock::new(end - start));
        let new_node = &mut *new_node_ptr;

        // Insert sorted
        let mut current = &mut self.head;

        while let Some(ref mut node) = current {
            if (node as *const _ as usize) > start {
                break;
            }
            // Move to next
            // Need to avoid multiple mutable borrows.
            // Using a temporary raw pointer cast to workaround lifetime limitation in simple loop.
            // But strict Rust makes this hard.
            // Let's restart loop logic.
            // We need to find the `Option` slot that points to a node with address > start.

            // This is a known difficulty with linked lists in safe Rust.
            // We can use unsafe raw pointers to traverse.

            break; // Placeholder break, logic below uses raw pointers
        }

        // Re-implement traversal using raw pointers to the Option slot
        let mut slot_ptr = &mut self.head as *mut Option<&'static mut FreeBlock>;

        loop {
            // Unsafe deference to check value
            if let Some(ref mut node) = *slot_ptr {
                if (node as *const _ as usize) > start {
                    break;
                }
                slot_ptr = &mut node.next as *mut Option<&'static mut FreeBlock>;
            } else {
                break;
            }
        }

        // Insert at slot_ptr
        new_node.next = (*slot_ptr).take();
        *slot_ptr = Some(new_node);

        self.coalesce();
    }

    unsafe fn coalesce(&mut self) {
        let mut current_ptr = &mut self.head as *mut Option<&'static mut FreeBlock>;

        while let Some(ref mut node) = *current_ptr {
            // Get raw pointer to current node to check its size and address
            let node_ptr: *mut FreeBlock = *node as *mut FreeBlock;
            let node_addr = node_ptr as usize;
            let node_size = (*node_ptr).size;
            let node_end = node_addr + node_size;

            // Peek at next
            let next_slot = &mut (*node_ptr).next;

            if let Some(ref mut next_node) = *next_slot {
                let next_addr = next_node as *const _ as usize;

                if node_end == next_addr {
                    // Merge
                    (*node_ptr).size += next_node.size;
                    (*node_ptr).next = next_node.next.take();
                    // Stay on current to see if we can merge again
                    continue;
                }
            }

            // Advance
            current_ptr = &mut (*node_ptr).next as *mut Option<&'static mut FreeBlock>;
        }
    }

    pub unsafe fn alloc(&mut self, layout: Layout) -> *mut u8 {
        let (size, align) = size_align(layout);

        let mut prev_ptr = &mut self.head as *mut Option<&'static mut FreeBlock>;

        while let Some(ref mut block) = *prev_ptr {
            // Cast to raw pointer to avoid `&mut &mut` complications
            let block_ptr: *mut FreeBlock = *block as *mut FreeBlock;
            let block_start = block_ptr as usize;
            let block_size = (*block_ptr).size;

            let alloc_start = align_up(block_start, align);
            let alloc_end = match alloc_start.checked_add(size) {
                Some(e) => e,
                None => return ptr::null_mut(),
            };
            let block_end = block_start + block_size;

            if alloc_end <= block_end {
                // Found fit

                // Unlink
                let next_node = (*block_ptr).next.take();
                *prev_ptr = next_node;

                self.total_allocated += size;
                update_alloc_stats(size);

                // Return unused parts
                let remainder_size = block_end - alloc_end;
                if remainder_size >= core::mem::size_of::<FreeBlock>() {
                    self.add_free_region(alloc_end, remainder_size);
                }

                let padding_size = alloc_start - block_start;
                if padding_size >= core::mem::size_of::<FreeBlock>() {
                    self.add_free_region(block_start, padding_size);
                }

                return alloc_start as *mut u8;
            }

            prev_ptr = &mut (*block_ptr).next as *mut Option<&'static mut FreeBlock>;
        }

        ptr::null_mut()
    }

    pub unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        let (size, _) = size_align(layout);
        self.add_free_region(ptr as usize, size);
        self.total_freed += size;
        update_dealloc_stats(size);
    }
}

// Helpers
fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

fn align_down(addr: usize, align: usize) -> usize {
    addr & !(align - 1)
}

fn size_align(layout: Layout) -> (usize, usize) {
    let layout = layout.align_to(ALIGN).expect("adjusting alignment failed")
        .pad_to_align();
    let size = layout.size().max(core::mem::size_of::<FreeBlock>());
    (size, layout.align())
}

// Thread-safe wrapper
pub struct Locked<A> {
    inner: Mutex<A>,
}

impl<A> Locked<A> {
    pub const fn new(inner: A) -> Self {
        Locked {
            inner: Mutex::new(inner),
        }
    }

    pub fn lock(&self) -> spin::MutexGuard<A> {
        self.inner.lock()
    }
}
