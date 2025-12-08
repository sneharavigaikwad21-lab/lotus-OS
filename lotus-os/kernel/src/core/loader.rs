
use core::slice;
use crate::drivers::vga;

// Multiboot constants
const MULTIBOOT_TAG_TYPE_MODULE: u32 = 3;

#[repr(C, packed)]
struct MultibootTag {
    typ: u32,
    size: u32,
}

#[repr(C, packed)]
struct MultibootModuleTag {
    typ: u32,
    size: u32,
    mod_start: u32,
    mod_end: u32,
    string: [u8; 0], // Variable length string
}

pub unsafe fn load_userspace_module(mb_info_addr: usize) -> Result<u32, &'static str> {
    // The multiboot info structure provided by GRUB
    // First u32 is total size, second u32 is reserved
    let total_size = *(mb_info_addr as *const u32);

    let mut current_addr = mb_info_addr + 8;
    let end_addr = mb_info_addr + total_size as usize;

    while current_addr < end_addr {
        let tag = &*(current_addr as *const MultibootTag);
        if tag.typ == 0 { // End tag
            break;
        }

        if tag.typ == MULTIBOOT_TAG_TYPE_MODULE {
            let module_tag = &*(current_addr as *const MultibootModuleTag);

            // Check if this is the correct module (optional string check)
            // For now, we just take the first module found

            let start = module_tag.mod_start as usize;
            let end = module_tag.mod_end as usize;
            let size = end - start;

            vga::print_str("Found module at ");
            // In a real impl we'd print hex, but minimal for now
            vga::print_str("addr\n");

            // Verify ELF header
            let elf_header = slice::from_raw_parts(start as *const u8, 4);
            if elf_header != b"\x7fELF" {
                return Err("Invalid ELF magic");
            }

            // Parse ELF Entry point (offset 24 in 32-bit ELF)
            let entry_point_ptr = (start + 24) as *const u32;
            let entry_point = *entry_point_ptr;

            // In a real OS, we would map this memory to user space
            // For Phase 1, we just return the entry point
            return Ok(entry_point);
        }

        // Align to 8 bytes
        let mut next_addr = current_addr + tag.size as usize;
        if next_addr % 8 != 0 {
            next_addr += 8 - (next_addr % 8);
        }
        current_addr = next_addr;
    }

    Err("No userspace module found")
}
