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
    // Ideally, we would fork() and exec() drivers here

    // drivers::disk::main();
    // drivers::fs::main();
    // drivers::display::main();

    loop {}
}
