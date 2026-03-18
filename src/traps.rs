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

// --- QuickDraw Drawing ---

/// MoveTo(h, v) - move pen to absolute position (0xA893)
pub fn move_to(h: i16, v: i16) {
    unsafe {
        asm!(
            "move.w {h}, -(%sp)",
            "move.w {v}, -(%sp)",
            ".short 0xA893",
            h = in(reg_data) h as i32,
            v = in(reg_data) v as i32,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// LineTo(h, v) - draw line from current pen to absolute position (0xA891)
pub fn line_to(h: i16, v: i16) {
    unsafe {
        asm!(
            "move.w {h}, -(%sp)",
            "move.w {v}, -(%sp)",
            ".short 0xA891",
            h = in(reg_data) h as i32,
            v = in(reg_data) v as i32,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// Line(dh, dv) - draw line relative to current pen position (0xA892)
pub fn line(dh: i16, dv: i16) {
    unsafe {
        asm!(
            "move.w {dh}, -(%sp)",
            "move.w {dv}, -(%sp)",
            ".short 0xA892",
            dh = in(reg_data) dh as i32,
            dv = in(reg_data) dv as i32,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// PenSize(width, height) - set pen dimensions (0xA89B)
pub fn pen_size(width: i16, height: i16) {
    unsafe {
        asm!(
            "move.w {w}, -(%sp)",
            "move.w {h}, -(%sp)",
            ".short 0xA89B",
            w = in(reg_data) width as i32,
            h = in(reg_data) height as i32,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// PenNormal - reset pen to default size(1,1) and pattern(black) (0xA89E)
pub fn pen_normal() {
    unsafe {
        asm!(
            ".short 0xA89E",
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// FrameRect(r) - draw rectangle outline (0xA8A1)
/// r points to a Rect struct: top(i16), left(i16), bottom(i16), right(i16)
pub fn frame_rect(r: *const [i16; 4]) {
    unsafe {
        asm!(
            "move.l {r}, -(%sp)",
            ".short 0xA8A1",
            r = in(reg_addr) r,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// PaintRect(r) - fill rectangle with current pen pattern (0xA8A2)
pub fn paint_rect(r: *const [i16; 4]) {
    unsafe {
        asm!(
            "move.l {r}, -(%sp)",
            ".short 0xA8A2",
            r = in(reg_addr) r,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// EraseRect(r) - fill rectangle with background pattern (0xA8A3)
pub fn erase_rect(r: *const [i16; 4]) {
    unsafe {
        asm!(
            "move.l {r}, -(%sp)",
            ".short 0xA8A3",
            r = in(reg_addr) r,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// FrameOval(r) - draw oval outline inscribed in rect (0xA8B7)
pub fn frame_oval(r: *const [i16; 4]) {
    unsafe {
        asm!(
            "move.l {r}, -(%sp)",
            ".short 0xA8B7",
            r = in(reg_addr) r,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// PaintOval(r) - fill oval inscribed in rect (0xA8B8)
pub fn paint_oval(r: *const [i16; 4]) {
    unsafe {
        asm!(
            "move.l {r}, -(%sp)",
            ".short 0xA8B8",
            r = in(reg_addr) r,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// FrameRoundRect(r, ovalWidth, ovalHeight) - draw rounded rect outline (0xA8B0)
pub fn frame_round_rect(r: *const [i16; 4], oval_width: i16, oval_height: i16) {
    unsafe {
        asm!(
            "move.l {r}, -(%sp)",
            "move.w {ow}, -(%sp)",
            "move.w {oh}, -(%sp)",
            ".short 0xA8B0",
            r = in(reg_addr) r,
            ow = in(reg_data) oval_width as i32,
            oh = in(reg_data) oval_height as i32,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// PaintRoundRect(r, ovalWidth, ovalHeight) - fill rounded rect (0xA8B1)
pub fn paint_round_rect(r: *const [i16; 4], oval_width: i16, oval_height: i16) {
    unsafe {
        asm!(
            "move.l {r}, -(%sp)",
            "move.w {ow}, -(%sp)",
            "move.w {oh}, -(%sp)",
            ".short 0xA8B1",
            r = in(reg_addr) r,
            ow = in(reg_data) oval_width as i32,
            oh = in(reg_data) oval_height as i32,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// ForeColor(color) - set foreground color (0xA862)
/// Colors: 33=black, 30=white, 205=red, 341=green, 409=blue, etc.
pub fn fore_color(color: i32) {
    unsafe {
        asm!(
            "move.l {c}, -(%sp)",
            ".short 0xA862",
            c = in(reg_data) color,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

/// BackColor(color) - set background color (0xA863)
pub fn back_color(color: i32) {
    unsafe {
        asm!(
            "move.l {c}, -(%sp)",
            ".short 0xA863",
            c = in(reg_data) color,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
}

// --- Date/Time ---

/// GetDateTime - read Mac epoch seconds into *secs
/// This is NOT a trap — it's two inline instructions that read low-memory global Time (0x020C)
/// TWOWORDINLINE(0x20B8, 0x020C) = MOVE.L (0x020C).W, (A0)
/// The instruction reads the longword at abs address 0x020C and stores it at (A0).
/// We load A0 with our destination pointer first.
pub fn get_date_time(secs: *mut u32) {
    unsafe {
        asm!(
            ".short 0x20B8",   // MOVE.L (abs.W), (A0)
            ".short 0x020C",   // address of low-memory global Time
            in("a0") secs,
        );
    }
}

/// SecondsToDate(secs, &dateTimeRec) - convert seconds to date/time record (0xA9C6)
/// DateTimeRec is 7 shorts: year, month, day, hour, minute, second, dayOfWeek
pub fn seconds_to_date(secs: u32, d: *mut [i16; 7]) {
    unsafe {
        asm!(
            "move.l {secs}, -(%sp)",
            "move.l {d}, -(%sp)",
            ".short 0xA9C6",
            secs = in(reg_data) secs,
            d = in(reg_addr) d,
            lateout("d0") _, lateout("d1") _, lateout("d2") _,
            lateout("a0") _, lateout("a1") _,
        );
    }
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
