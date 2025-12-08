use core::arch::asm;
use core::ptr::write_volatile;

// Page directory entry flags
const PAGE_PRESENT: u32 = 0x1;
const PAGE_RW: u32 = 0x2;

// Page table constants
const NUM_ENTRIES: usize = 1024;

#[repr(C, align(4096))]
pub struct PageDirectory {
    pub entries: [u32; NUM_ENTRIES],
}

#[repr(C, align(4096))]
pub struct PageTable {
    pub entries: [u32; NUM_ENTRIES],
}

// Statically allocate page directory and one page table for identity mapping first 4MB (or 16MB)
#[no_mangle]
pub static mut PAGE_DIRECTORY: PageDirectory = PageDirectory {
    entries: [0; NUM_ENTRIES],
};

#[no_mangle]
pub static mut PAGE_TABLE_0: PageTable = PageTable {
    entries: [0; NUM_ENTRIES],
};

pub unsafe fn init() {
    // Identity map the first 4MB
    for i in 0..NUM_ENTRIES {
        let addr = (i as u32) * 0x1000;
        PAGE_TABLE_0.entries[i] = addr | PAGE_RW | PAGE_PRESENT;
    }

    // Set first PDE to point to page table
    PAGE_DIRECTORY.entries[0] = ((&PAGE_TABLE_0 as *const _) as u32) | PAGE_RW | PAGE_PRESENT;

    // Enable Paging
    // 1. Load PDBR (CR3)
    let pd_addr = (&PAGE_DIRECTORY as *const _) as u32;
    asm!("mov cr3, {0}", in(reg) pd_addr, options(nostack));

    // 2. Enable paging in CR0 (bit 31)
    asm!(
        "mov eax, cr0",
        "or eax, 0x80000000",
        "mov cr0, eax",
        out("eax") _,
        options(nostack)
    );
}
