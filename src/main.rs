#![no_std]
#![no_main]

use core::mem::MaybeUninit;
use core::panic::PanicInfo;

/// Mac Rect struct: top, left, bottom, right (all int16).
/// Passed by pointer across FFI — layout matches regardless of ABI.
#[repr(C)]
struct MacRect {
    top: i16,
    left: i16,
    bottom: i16,
    right: i16,
}

impl MacRect {
    fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        MacRect {
            top: top as i16,
            left: left as i16,
            bottom: bottom as i16,
            right: right as i16,
        }
    }
}

unsafe extern "C" {
    fn mac_init_toolbox(qd_port_ptr: *mut u8);
    fn mac_exit_to_shell() -> !;

    fn mac_init_cursor();
    fn mac_new_window_simple(bounds: *const MacRect, title: *const u8) -> u32;
    fn mac_set_port(port: *mut u8);

    fn mac_move_to(h: i32, v: i32);
    fn mac_line_to(h: i32, v: i32);
    fn mac_pen_size(w: i32, h: i32);
    fn mac_pen_normal();
    fn mac_paint_oval(r: *const MacRect);
    fn mac_erase_oval(r: *const MacRect);
    fn mac_frame_arc(r: *const MacRect, start: i32, arc: i32);

    fn mac_text_font(font: i32);
    fn mac_text_size(size: i32);
    fn mac_draw_string(s: *const u8);

    fn mac_wait_click_or_key();
}

/// 4-byte aligned buffer for QuickDraw globals.
/// 68000 requires even-aligned word/long accesses.
#[repr(C, align(4))]
struct QdGlobals([u8; 212]);

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn abort() -> ! {
    loop {}
}

#[inline(never)]
fn paint_oval(left: i32, top: i32, right: i32, bottom: i32) {
    let rect = MacRect::new(left, top, right, bottom);
    unsafe { mac_paint_oval(&rect) };
}

#[inline(never)]
fn erase_oval(left: i32, top: i32, right: i32, bottom: i32) {
    let rect = MacRect::new(left, top, right, bottom);
    unsafe { mac_erase_oval(&rect) };
}

#[inline(never)]
fn frame_arc(left: i32, top: i32, right: i32, bottom: i32, start: i32, arc: i32) {
    let rect = MacRect::new(left, top, right, bottom);
    unsafe { mac_frame_arc(&rect, start, arc) };
}

#[inline(never)]
fn draw_eye_stalks(cx: i32, cy: i32) {
    unsafe {
        mac_pen_size(3, 3);
        mac_move_to(cx - 25, cy - 35);
        mac_line_to(cx - 30, cy - 65);
        mac_move_to(cx + 25, cy - 35);
        mac_line_to(cx + 30, cy - 65);
    }
}

#[inline(never)]
fn draw_left_eye(cx: i32, cy: i32) {
    paint_oval(cx - 44, cy - 82, cx - 16, cy - 54);
    erase_oval(cx - 42, cy - 80, cx - 18, cy - 56);
    paint_oval(cx - 35, cy - 74, cx - 25, cy - 62);
}

#[inline(never)]
fn draw_right_eye(cx: i32, cy: i32) {
    paint_oval(cx + 16, cy - 82, cx + 44, cy - 54);
    erase_oval(cx + 18, cy - 80, cx + 42, cy - 56);
    paint_oval(cx + 25, cy - 74, cx + 35, cy - 62);
}

#[inline(never)]
fn draw_claws(cx: i32, cy: i32) {
    unsafe {
        mac_pen_size(3, 3);
        mac_move_to(cx - 80, cy - 10);
        mac_line_to(cx - 110, cy - 30);
    }
    frame_arc(cx - 140, cy - 52, cx - 105, cy - 22, 300, 120);
    frame_arc(cx - 140, cy - 52, cx - 105, cy - 22, 120, 120);

    unsafe {
        mac_move_to(cx + 80, cy - 10);
        mac_line_to(cx + 110, cy - 30);
    }
    frame_arc(cx + 105, cy - 52, cx + 140, cy - 22, 300, 120);
    frame_arc(cx + 105, cy - 52, cx + 140, cy - 22, 120, 120);
}

#[inline(never)]
fn draw_legs(cx: i32, cy: i32) {
    unsafe {
        mac_pen_size(2, 2);
        mac_move_to(cx - 65, cy + 20);
        mac_line_to(cx - 100, cy + 40);
        mac_line_to(cx - 110, cy + 55);
        mac_move_to(cx - 72, cy + 30);
        mac_line_to(cx - 105, cy + 55);
        mac_line_to(cx - 112, cy + 70);
        mac_move_to(cx - 65, cy + 38);
        mac_line_to(cx - 95, cy + 65);
        mac_line_to(cx - 100, cy + 80);

        mac_move_to(cx + 65, cy + 20);
        mac_line_to(cx + 100, cy + 40);
        mac_line_to(cx + 110, cy + 55);
        mac_move_to(cx + 72, cy + 30);
        mac_line_to(cx + 105, cy + 55);
        mac_line_to(cx + 112, cy + 70);
        mac_move_to(cx + 65, cy + 38);
        mac_line_to(cx + 95, cy + 65);
        mac_line_to(cx + 100, cy + 80);
    }
}

#[inline(never)]
fn draw_caption(cx: i32, cy: i32) {
    let mut msg = [0u8; 29];
    msg[0] = 28;
    msg[1] = b'F';
    msg[2] = b'e';
    msg[3] = b'r';
    msg[4] = b'r';
    msg[5] = b'i';
    msg[6] = b's';
    msg[7] = b' ';
    msg[8] = b's';
    msg[9] = b'a';
    msg[10] = b'y';
    msg[11] = b's';
    msg[12] = b' ';
    msg[13] = b'h';
    msg[14] = b'e';
    msg[15] = b'l';
    msg[16] = b'l';
    msg[17] = b'o';
    msg[18] = b' ';
    msg[19] = b'f';
    msg[20] = b'r';
    msg[21] = b'o';
    msg[22] = b'm';
    msg[23] = b' ';
    msg[24] = b'R';
    msg[25] = b'u';
    msg[26] = b's';
    msg[27] = b't';
    msg[28] = b'!';

    unsafe {
        mac_text_font(0);
        mac_text_size(12);
        mac_move_to(cx - 95, cy + 115);
        mac_draw_string(msg.as_ptr());
    }
}

#[inline(never)]
fn draw_ferris() {
    let bounds = MacRect::new(60, 30, 452, 310);

    let mut title = [0u8; 16];
    title[0] = 15;
    title[1] = b'F';
    title[2] = b'e';
    title[3] = b'r';
    title[4] = b'r';
    title[5] = b'i';
    title[6] = b's';
    title[7] = b' ';
    title[8] = b't';
    title[9] = b'h';
    title[10] = b'e';
    title[11] = b' ';
    title[12] = b'C';
    title[13] = b'r';
    title[14] = b'a';
    title[15] = b'b';

    unsafe { mac_init_cursor() };

    let w = unsafe { mac_new_window_simple(&bounds, title.as_ptr()) } as *mut u8;
    unsafe { mac_set_port(w) };

    let cx: i32 = 196;
    let cy: i32 = 120;

    paint_oval(cx - 80, cy - 35, cx + 80, cy + 45);
    erase_oval(cx - 70, cy - 25, cx + 70, cy + 38);

    draw_eye_stalks(cx, cy);
    draw_left_eye(cx, cy);
    draw_right_eye(cx, cy);

    draw_claws(cx, cy);

    draw_legs(cx, cy);

    frame_arc(cx - 25, cy - 5, cx + 25, cy + 30, 200, 140);

    unsafe { mac_pen_normal() };
    draw_caption(cx, cy);

    unsafe { mac_wait_click_or_key() };
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut qd_globals: MaybeUninit<QdGlobals> = MaybeUninit::uninit();
    let the_port = unsafe { (qd_globals.as_mut_ptr() as *mut u8).add(206) };

    unsafe { mac_init_toolbox(the_port) };

    draw_ferris();

    unsafe { mac_exit_to_shell() }
}
