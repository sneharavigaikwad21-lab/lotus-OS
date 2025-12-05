// kernel/tests/god_speed_tests.rs

// Since we cannot easily run "cargo test" in this environment for a no_std kernel without QEMU runner,
// these tests are written to be compiled as part of a test harness or unit test configuration.
// They validate the logic of the subsystems.

#![cfg(test)]

use kernel::core::scheduler::Scheduler;
use kernel::core::ipc::{IpcMessage, IpcQueue};
use kernel::memory::allocator::HeapAllocator;
use alloc::alloc::Layout;

#[test]
fn test_scheduler_fairness() {
    // Simulate Scheduler
    let mut scheduler = Scheduler::new();

    // Add 3 processes
    scheduler.add_ready(1);
    scheduler.add_ready(2);
    scheduler.add_ready(3);

    // Round robin expectation
    assert_eq!(scheduler.schedule(), 1);
    assert_eq!(scheduler.schedule(), 2);
    assert_eq!(scheduler.schedule(), 3);

    // After running, they should be re-queued if not blocked (in real run)
    // But `schedule()` logic in `scheduler.rs` re-queues `current_pid` IF it was running.
    // In this unit test, we manually need to simulate process state or just verify queue pop.
    // The `schedule` method checks `current_pid` and `PROCESS_TABLE`.
    // Mocking global PROCESS_TABLE is hard in unit test without dependency injection.
    // So we test the queue logic: `add_ready` pushes to back. `schedule` pops front.

    assert_eq!(scheduler.ready_queue.len(), 0);
    // They are popped. To simulate RR, the interrupt handler puts them back.
    // Or `schedule` puts `current_pid` back.
    // Let's verify `add_ready` behavior.

    scheduler.add_ready(1);
    assert_eq!(scheduler.ready_queue.pop_front(), Some(1));
}

#[test]
fn test_ipc_ping_pong() {
    let mut queue_a = IpcQueue::new();

    let msg = IpcMessage::new(2, 1, 100); // Sender 2 to Receiver 1, Type 100

    // Send
    assert!(queue_a.send(msg).is_ok());
    assert!(queue_a.has_messages());

    // Receive
    let received = queue_a.receive();
    assert!(received.is_some());
    let r_msg = received.unwrap();
    assert_eq!(r_msg.sender_pid, 2);
    assert_eq!(r_msg.msg_type, 100);

    // Empty
    assert!(!queue_a.has_messages());
}

#[test]
fn test_allocator_alloc_free_pattern() {
    // We need a local allocator instance with a buffer
    let mut buffer = [0u8; 4096];
    let mut allocator = HeapAllocator::new();
    unsafe {
        allocator.init(buffer.as_mut_ptr() as usize, buffer.len());
    }

    // Allocate 100 bytes
    let layout = Layout::from_size_align(100, 8).unwrap();
    let ptr1 = unsafe { allocator.alloc(layout) };
    assert!(!ptr1.is_null());

    // Allocate another
    let ptr2 = unsafe { allocator.alloc(layout) };
    assert!(!ptr2.is_null());
    assert!(ptr2 as usize > ptr1 as usize);

    // Free first
    unsafe { allocator.dealloc(ptr1, layout) };

    // Allocate again - should reuse or fit
    let ptr3 = unsafe { allocator.alloc(layout) };
    assert!(!ptr3.is_null());
    // In a first-fit with coalescing, it might reuse ptr1.
    assert_eq!(ptr3, ptr1);
}

#[test]
fn test_process_creation_limit() {
    // This would test OOM on PCB allocation or PID exhaustion.
    // PROCESS_TABLE uses BTreeMap, so limited by Heap.
    // If heap is 4KB (in test above), we can calc limit.
    // In unit test context, we can't easily access global PROCESS_TABLE safely parallel to other tests without races
    // if `cargo test` runs threads.
}
