//! Mac OS Trap interface via 68000 A-line exceptions
//!
//! Toolbox traps: parameters pushed onto the stack (Pascal calling convention)
//!   - For functions returning a value, caller pushes space for result FIRST,
//!     then params, then trap. Result is on top of stack after trap returns.
//! OS traps: parameters passed in registers (typically A0/D0)
//!
//! IMPORTANT: All traps may clobber d0-d2 and a0-a1 (caller-saved registers).
//! Without clobber declarations, the compiler may place live values in these
//! registers across trap calls, leading to corruption.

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
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// InitFonts - initialize Font Manager
pub fn init_fonts() {
    unsafe {
        asm!(
            ".short 0xA8FE",
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// InitWindows - initialize Window Manager
pub fn init_windows() {
    unsafe {
        asm!(
            ".short 0xA912",
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// InitMenus - initialize Menu Manager
pub fn init_menus() {
    unsafe {
        asm!(
            ".short 0xA930",
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// TEInit - initialize TextEdit
pub fn te_init() {
    unsafe {
        asm!(
            ".short 0xA9CC",
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// InitDialogs - initialize Dialog Manager
/// resumeProc: pointer to resume procedure (nil for normal apps)
pub fn init_dialogs() {
    unsafe {
        asm!(
            "move.l #0, -(%sp)",
            ".short 0xA97B",
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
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
            ".short 0xA985",               // _Alert
            "move.w (%sp)+, {out}",        // pop result
            id = in(reg_data) alert_id as i32,
            out = lateout(reg_data) result,
            lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
    result as i16
}

// --- Dialog Manager ---

/// ParamText - set substitution strings for ^0, ^1, ^2, ^3 in dialog text
/// Pascal calling convention: push params left-to-right (s0 first, s3 last)
pub fn param_text(s0: *const u8, s1: *const u8, s2: *const u8, s3: *const u8) {
    unsafe {
        asm!(
            "move.l {s0}, -(%sp)",
            "move.l {s1}, -(%sp)",
            "move.l {s2}, -(%sp)",
            "move.l {s3}, -(%sp)",
            ".short 0xA98B",
            s0 = in(reg_addr) s0,
            s1 = in(reg_addr) s1,
            s2 = in(reg_addr) s2,
            s3 = in(reg_addr) s3,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

// --- System Utilities ---

/// TickCount - return ticks (1/60s) since boot
pub fn tick_count() -> u32 {
    let result: u32;
    unsafe {
        asm!(
            "move.l #0, -(%sp)",
            ".short 0xA975",
            "move.l (%sp)+, {out}",
            out = lateout(reg_data) result,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
    result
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
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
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
