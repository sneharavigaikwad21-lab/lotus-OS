// kernel/src/arch/x86_32/mod.rs

pub mod boot;
pub mod cpu;
pub mod memory;
pub mod interrupts;
pub mod io;
pub mod context_switch;
pub mod timer;

pub use boot::kmain;
pub use cpu::*;
pub use memory::*;
pub use interrupts::*;
pub use io::*;
pub use context_switch::*;

/// Current CPU context (saved registers)
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct CpuContext {
    pub eax: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
    pub esi: u32,
    pub edi: u32,
    pub ebp: u32,
    pub esp: u32,
    pub eip: u32,
    pub eflags: u32,
    pub cs: u16,
    pub ds: u16,
    pub es: u16,
    pub ss: u16,
}

impl CpuContext {
    pub const fn new() -> Self {
        Self {
            eax: 0, ebx: 0, ecx: 0, edx: 0,
            esi: 0, edi: 0, ebp: 0, esp: 0,
            eip: 0, eflags: 0,
            cs: 0, ds: 0, es: 0, ss: 0,
        }
    }
}
