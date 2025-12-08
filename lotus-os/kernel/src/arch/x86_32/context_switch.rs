// kernel/src/arch/x86_32/context_switch.rs

use core::arch::asm;
use super::CpuContext;

/// Perform a context switch.
///
/// This function saves the current CPU registers into `old_ctx` and restores them from `new_ctx`.
///
/// # Safety
/// This function performs a raw context switch.
#[no_mangle]
pub unsafe extern "C" fn context_switch(old_ctx: *mut CpuContext, new_ctx: *const CpuContext) {
    asm!(
        // Save current state
        "push ebp",
        "push edi",
        "push esi",
        "push edx",
        "push ecx",
        "push ebx",
        "push eax",
        "pushfd",

        // Save ESP to old_ctx.esp (offset 28 in CpuContext)
        // old_ctx is at [esp + 36] because we pushed 8 * 4 bytes + return address = 36 bytes?
        // Wait, standard C decl: arguments are on stack above ret addr.
        // [ESP] = EFLAGS
        // [ESP+4] = EAX
        // ...
        // [ESP+28] = EBP
        // [ESP+32] = Return Address
        // [ESP+36] = old_ctx pointer
        // [ESP+40] = new_ctx pointer

        "mov eax, [esp + 36]", // Get old_ctx pointer
        "mov [eax + 28], esp", // Save current ESP to old_ctx.esp

        // Load ESP from new_ctx.esp
        "mov eax, [esp + 40]", // Get new_ctx pointer
        "mov esp, [eax + 28]", // Load new ESP

        // Restore state from new stack
        "popfd",
        "pop eax",
        "pop ebx",
        "pop ecx",
        "pop edx",
        "pop esi",
        "pop edi",
        "pop ebp",

        "ret",
        options(noreturn)
    );
}
