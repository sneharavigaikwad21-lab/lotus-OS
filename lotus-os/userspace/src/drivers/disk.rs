// userspace/src/drivers/disk.rs

// Syscall wrappers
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

unsafe fn sys_get_ticks() -> u32 {
    let ret: u32;
    core::arch::asm!(
        "int $0x80",
        in("eax") 54, // SYSCALL_GET_TICKS
        lateout("eax") ret,
    );
    ret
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
    pub unsafe fn read_sector(lba: u32, buffer: &mut [u8; 512]) -> Result<(), &'static str> {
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

        // Poll for completion (BSY clear, DRQ set) with Timeout
        // Timeout = 1 second (1000 ticks if timer is 1ms/tick)
        // Note: Kernel timer is 1ms per tick in `TICKS_SINCE_SWITCH` logic?
        // Wait, timer.rs implementation increments TICK_COUNT_LOW on every interrupt.
        // PIT freq is usually 1000Hz (1ms). So 1000 ticks = 1s.

        let start_ticks = sys_get_ticks();
        let timeout_ticks = 1000;

        loop {
            let status = sys_inb(ATA_STATUS);
            if (status & 0x80) == 0 && (status & 0x08) != 0 {
                break;
            }

            let current_ticks = sys_get_ticks();
            if current_ticks.wrapping_sub(start_ticks) > timeout_ticks {
                return Err("Disk timeout");
            }
        }

        // Read data (256 words = 512 bytes)
        let ptr = buffer.as_mut_ptr() as *mut u16;
        for i in 0..256 {
            let word = sys_inw(ATA_DATA);
            *ptr.add(i) = word;
        }

        Ok(())
    }
}

pub fn main() {
    // Disk Driver Loop
    loop {
        // sys_yield();
    }
}
