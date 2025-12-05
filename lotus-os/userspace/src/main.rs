// userspace/src/main.rs
#![no_std]
#![no_main]

mod drivers;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // This is where userspace starts

    // Initialize Display Driver
    let mut display = drivers::display::DisplayDriver::new();
    unsafe {
        display.print_char(b'D');
        display.print_char(b'r');
        display.print_char(b'i');
        display.print_char(b'v');
        display.print_char(b'e');
        display.print_char(b'r');
        display.print_char(b's');
        display.print_char(b' ');
        display.print_char(b'U');
        display.print_char(b'p');
        display.print_char(b'\n');
    }

    // Run Filesystem Driver (Mock)
    drivers::fs::main();

    loop {}
}
