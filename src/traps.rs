//! Mac OS Trap interface via 68000 A-line exceptions
//!
//! Toolbox traps: parameters pushed onto the stack (Pascal calling convention)
//!   - For functions returning a value, caller pushes space for result FIRST,
//!     then params, then trap. Result is on top of stack after trap returns.
//! OS traps: parameters passed in registers (typically A0/D0)

use core::arch::asm;

// --- Toolbox Manager Initialization ---

/// InitGraf - initialize QuickDraw
/// global_ptr: pointer to thePort (top of QD globals block, ~206 bytes)
pub fn init_graf(global_ptr: *mut u8) {
    unsafe {
        asm!(
            "move.l {ptr}, -(%sp)",
            ".short 0xA86E",
            ptr = in(reg_addr) global_ptr,
        );
    }
}

/// InitFonts - initialize Font Manager
pub fn init_fonts() {
    unsafe {
        asm!(".short 0xA8FE");
    }
}

/// InitWindows - initialize Window Manager
pub fn init_windows() {
    unsafe {
        asm!(".short 0xA912");
    }
}

/// InitMenus - initialize Menu Manager
pub fn init_menus() {
    unsafe {
        asm!(".short 0xA930");
    }
}

/// TEInit - initialize TextEdit
pub fn te_init() {
    unsafe {
        asm!(".short 0xA9CC");
    }
}

/// InitDialogs - initialize Dialog Manager
/// resumeProc: pointer to resume procedure (nil for normal apps)
pub fn init_dialogs() {
    unsafe {
        asm!(
            "move.l #0, -(%sp)",
            ".short 0xA97B",
        );
    }
}

// --- Dialog Manager ---

/// Alert - display an alert dialog
/// Returns the item number that was hit (1 = first item, typically OK)
pub fn alert(alert_id: i16) -> i16 {
    let result: i32;
    unsafe {
        asm!(
            "move.w #0, -(%sp)",           // space for result (Integer)
            "move.w {id}, -(%sp)",         // alertID
            "move.l #0, -(%sp)",           // filterProc = nil
            ".short 0xA985",           // _Alert
            "move.w (%sp)+, {out}",    // pop result
            id = in(reg_data) alert_id as i32,
            out = out(reg_data) result,
        );
    }
    result as i16
}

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
