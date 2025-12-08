# Week 3 Specifications: Userspace Drivers

## 1. Overview
The goal of Week 3 is to implement the first set of userspace drivers for Lotus OS, moving towards a microkernel architecture. Drivers run as separate processes and communicate via IPC.

## 2. Kernel Requirements
To support userspace drivers, the kernel must provide the following additional capabilities:
- **Port I/O**: Drivers need access to hardware ports (e.g., ATA command ports).
  - *Mechanism*: New syscall `SYSCALL_PORT_IO` (privileged).
- **Interrupt Handling**: Drivers need to know when hardware finishes an operation.
  - *Mechanism*: New syscall `SYSCALL_WAIT_IRQ` (privileged).
- **Memory Mapping**: Display driver needs access to Video Memory (0xB8000).
  - *Mechanism*: New syscall `SYSCALL_MMAP_PHYS` (privileged).

## 3. Driver Components

### 3.1 Disk Driver (ATA PIO)
- **Role**: Provide block-level access to the hard drive.
- **Architecture**:
  - Runs as a standalone process (PID X).
  - Listens for IPC messages (READ_BLOCK, WRITE_BLOCK).
  - Interacts with ATA ports (0x1F0-0x1F7).
  - Uses polling or IRQ 14 (Polling recommended for v0.1 simplicity).
- **Interface**:
  - Message Type 100: READ(sector) -> Returns block data.
  - Message Type 101: WRITE(sector, data) -> Returns status.

### 3.2 FAT32 Filesystem Server
- **Role**: Manage files and directories.
- **Architecture**:
  - Runs as a standalone process (PID Y).
  - Communicates with Disk Driver via IPC to read/write blocks.
  - Uses `rust-fatfs` crate (no_std compatible) to parse FAT32 structures.
- **Interface**:
  - Message Type 200: OPEN(filename) -> Returns file handle.
  - Message Type 201: READ(handle) -> Returns data.
  - Message Type 202: LIST(path) -> Returns directory entries.

### 3.3 Display Driver (VGA Text)
- **Role**: Manage screen output.
- **Architecture**:
  - Runs as a standalone process (PID Z).
  - Maps physical memory `0xB8000` to its virtual address space.
  - Provides a console abstraction (scrolling, colors).
- **Interface**:
  - Message Type 300: PRINT(string) -> Updates screen.
  - Message Type 301: CLEAR() -> Clears screen.

## 4. Implementation Plan
1.  **Kernel Update**: Implement new syscalls (`port_io`, `mmap_phys`).
2.  **Userspace Setup**: Configure `userspace/Cargo.toml` with dependencies.
3.  **Disk Driver**: Implement ATA logic.
4.  **Filesystem**: Implement FAT32 logic using crate.
5.  **Integration**: Spawn drivers in `init` order.

## 5. Success Metrics
- Kernel compiles with new syscalls.
- Userspace binary compiles with drivers.
- Drivers can perform IO operations (simulated or real).
- System remains stable.
