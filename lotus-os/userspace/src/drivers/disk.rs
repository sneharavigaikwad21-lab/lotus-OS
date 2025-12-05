// userspace/src/drivers/disk.rs

// Syscall wrappers
// LLVM reserves EBX in some modes (like PIC), so we must preserve it manually
// or use a different register constraint if possible. But INT 0x80 usually expects EBX.
// We can use `push ebx; mov ebx, val; int 0x80; pop ebx` inside the asm block to be safe.

unsafe fn sys_outb(port: u16, val: u8) {
    core::arch::asm!(
        "push ebx",
        "mov ebx, {port}",
        "int $0x80",
        "pop ebx",
        port = in(reg) port as u32,
        in("eax") 61,
        in("ecx") val as u32,
    );
}

unsafe fn sys_inb(port: u16) -> u8 {
    let ret: u32;
    core::arch::asm!(
        "push ebx",
        "mov ebx, {port}",
        "int $0x80",
        "pop ebx",
        port = in(reg) port as u32,
        in("eax") 60,
        lateout("eax") ret,
    );
    ret as u8
}

unsafe fn sys_inw(port: u16) -> u16 {
    let ret: u32;
    core::arch::asm!(
        "push ebx",
        "mov ebx, {port}",
        "int $0x80",
        "pop ebx",
        port = in(reg) port as u32,
        in("eax") 62,
        lateout("eax") ret,
    );
    ret as u16
}

// ATA Constants
const ATA_DATA: u16 = 0x1F0;
const ATA_FEATURES: u16 = 0x1F1;
const ATA_SECTOR_COUNT: u16 = 0x1F2;
const ATA_LBA_LOW: u16 = 0x1F3;
const ATA_LBA_MID: u16 = 0x1F4;
const ATA_LBA_HIGH: u16 = 0x1F5;
const ATA_DRIVE_HEAD: u16 = 0x1F6;
const ATA_COMMAND: u16 = 0x1F7;
const ATA_STATUS: u16 = 0x1F7;

const CMD_READ_SECTORS: u8 = 0x20;
const CMD_WRITE_SECTORS: u8 = 0x30;

pub struct AtaDriver;

impl AtaDriver {
    pub unsafe fn read_sector(lba: u32, buffer: &mut [u8; 512]) {
        // Select drive (Master) + LBA High 4 bits
        sys_outb(ATA_DRIVE_HEAD, 0xE0 | ((lba >> 24) & 0x0F) as u8);

        // Sector count = 1
        sys_outb(ATA_SECTOR_COUNT, 1);

        // LBA Address
        sys_outb(ATA_LBA_LOW, lba as u8);
        sys_outb(ATA_LBA_MID, (lba >> 8) as u8);
        sys_outb(ATA_LBA_HIGH, (lba >> 16) as u8);

        // Send Read Command
        sys_outb(ATA_COMMAND, CMD_READ_SECTORS);

        // Poll for completion (BSY clear, DRQ set)
        loop {
            let status = sys_inb(ATA_STATUS);
            if (status & 0x80) == 0 && (status & 0x08) != 0 {
                break;
            }
        }

        // Read data (256 words = 512 bytes)
        let ptr = buffer.as_mut_ptr() as *mut u16;
        for i in 0..256 {
            let word = sys_inw(ATA_DATA);
            *ptr.add(i) = word;
        }
    }
}

pub fn main() {
    // Disk Driver Loop
    // Listen for IPC messages
    // Perform Read/Write
    // Reply
    loop {
        // sys_yield();
    }
}
