// userspace/src/drivers/display.rs

// VGA Text Mode Driver (Userspace)
// Needs access to 0xB8000
// Since we don't have mmap syscall fully integrated yet,
// we will assume we can write to it if identity mapped (which it is in kernel for now).
// In a real protected mode OS, we would crash here without mmap.
// But for Week 3 Proof of Concept, we try.

const VGA_BUFFER: *mut u8 = 0xB8000 as *mut u8;
const BUFFER_WIDTH: usize = 80;
const BUFFER_HEIGHT: usize = 25;

pub struct DisplayDriver {
    row: usize,
    col: usize,
    color: u8,
}

impl DisplayDriver {
    pub fn new() -> Self {
        DisplayDriver {
            row: 0,
            col: 0,
            color: 0x0F, // White on Black
        }
    }

    pub unsafe fn print_char(&mut self, c: u8) {
        if c == b'\n' {
            self.new_line();
            return;
        }

        let offset = (self.row * BUFFER_WIDTH + self.col) * 2;
        *VGA_BUFFER.add(offset) = c;
        *VGA_BUFFER.add(offset + 1) = self.color;

        self.col += 1;
        if self.col >= BUFFER_WIDTH {
            self.new_line();
        }
    }

    unsafe fn new_line(&mut self) {
        self.col = 0;
        self.row += 1;
        if self.row >= BUFFER_HEIGHT {
            self.row = 0; // Wrap for now (or implement scroll)
        }
    }
}

pub fn main() {
    // Listen for IPC (PRINT)
}
