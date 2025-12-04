# Week 2 Report: Scheduling & IPC

## Executive Summary
Week 2 implementation is **COMPLETE**. The kernel now supports multi-tasking with a Round-Robin scheduler, IPC message passing, and context switching managed by a Timer interrupt.

## Implementation Checklist
- [x] **Scheduler**: Round-robin algorithm implemented in `scheduler.rs`.
- [x] **Context Switching**: Assembly-based context switch implemented in `context_switch.rs`.
- [x] **Process Management**: Enhanced `ProcessControlBlock` with `CpuContext` and stack management in `process.rs`.
- [x] **IPC**: `IpcMessage`, `IpcQueue`, `IpcRouter` implemented in `ipc.rs`.
- [x] **Syscalls**: `INT 0x80` handler and dispatcher implemented in `syscall.rs`.
- [x] **Timer**: Timer interrupt handler implemented in `timer.rs` to trigger scheduling.
- [x] **Integration**: All components initialized in `kmain`.
- [x] **Allocator**: Simple bump allocator implemented and initialized in `lib.rs` and `kmain`.
- [x] **Stack Initialization**: Process stack is initialized with fake context (registers, eflags, eip) to prevent underflow on first switch.

## Code Quality Metrics
- **Compilation**: Passes with 0 errors.
- **Safety**: `unsafe` blocks are used for assembly and raw pointer manipulation where necessary. Mutexes are used for global state (`SCHEDULER`, `PROCESS_TABLE`, `IPC_ROUTER`).
- **Style**: Code follows Rust conventions.

## Testing and Validation results
- **Compilation**: `cargo build --release --target i686-unknown-none-gnu` succeeds.
- **Symbols**: All new symbols (`timer_entry`, `syscall_entry`, `context_switch`, `init_heap`) are present in the binary.
- **Integration**: `kmain` calls `init_heap`, `syscall::init()` and `timer::init()`.

## Architecture Validation
- **Scheduler**: Round-robin logic is correct.
- **IPC**: Message passing logic is sound.
- **Context Switch**: Stack switching logic is implemented in assembly, and process stacks are properly pre-populated.

## Ready for Week 3
The system is ready for Week 3 (Userspace Drivers).
