//! Mac OS Trap interface via 68000 A-line exceptions
//!
//! Toolbox traps: parameters pushed onto the stack (Pascal calling convention)
//! OS traps: parameters passed in registers (typically A0/D0)

use core::arch::asm;

// --- Toolbox Traps ---

/// SysBeep - play the system alert sound
/// duration: length in ticks (1/60th second)
pub fn sys_beep(duration: i16) {
    unsafe {
        asm!(
            "move.w {dur}, -(%sp)",
            ".short 0xA9C8",
            dur = in(reg_data) duration as i32,
        );
    }
}

/// ExitToShell - return to Finder
pub fn exit_to_shell() -> ! {
    unsafe {
        asm!(
            ".short 0xA9F4",
            options(noreturn),
        );
    }
}
