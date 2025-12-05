use core::mem::size_of;
use x86::segmentation::SegmentSelector;
use x86::dtables::{self, DescriptorTablePointer};
use x86::Ring;
use core::arch::{asm, global_asm};

// Assembly function to reload CS
global_asm!(
    r#"
    .section .text
    .global _reload_cs
    _reload_cs:
        ljmp $0x08, $1f
    1:
        ret
    "#,
    options(att_syntax)
);

extern "C" {
    fn _reload_cs();
}

/// Global Descriptor Table (GDT)
/// Contains entries for kernel code, kernel data, user code, user data, and TSS.
pub struct Gdt {
    entries: [u64; 5],
}

impl Gdt {
    pub const fn new() -> Self {
        Gdt {
            entries: [
                0, // 0: Null descriptor
                0x00cf9a000000ffff, // 1: Kernel Code (32-bit, base=0, limit=4GB, ring=0, exec/read)
                0x00cf92000000ffff, // 2: Kernel Data (32-bit, base=0, limit=4GB, ring=0, read/write)
                0x00cffa000000ffff, // 3: User Code (32-bit, base=0, limit=4GB, ring=3, exec/read)
                0x00cff2000000ffff, // 4: User Data (32-bit, base=0, limit=4GB, ring=3, read/write)
            ],
        }
    }

    pub fn load(&'static self) {
        let ptr = DescriptorTablePointer {
            limit: (size_of::<[u64; 5]>() - 1) as u16,
            base: self.entries.as_ptr() as *const _,
        };
        unsafe {
            dtables::lgdt(&ptr);
            self.load_segments();
        }
    }

    unsafe fn load_segments(&self) {
        use x86::segmentation::*;
        let kdata = SegmentSelector::new(2, Ring::Ring0);

        load_ds(kdata);
        load_es(kdata);
        load_fs(kdata);
        load_gs(kdata);
        load_ss(kdata);

        // Reload CS using external assembly function
        _reload_cs();
    }
}

pub static mut GDT: Gdt = Gdt::new();

pub unsafe fn init() {
    GDT.load();
}
