#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

use core::mem::MaybeUninit;
use core::panic::PanicInfo;

mod runtime;
mod traps;

/// 4-byte aligned buffer for QuickDraw globals.
/// 68000 requires even-aligned word/long accesses — MaybeUninit<[u8; N]>
/// has alignment 1 and the compiler may place it at an odd stack offset.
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

/// Compute the nth Fibonacci number (addition only, no multiply needed).
/// Must be #[inline(never)] — the m68k backend has a codegen bug where inlining
/// causes MOVE to overwrite condition codes needed for loop termination.
#[inline(never)]
fn fibonacci(n: u32) -> u32 {
    let mut a: u32 = 0;
    let mut b: u32 = 1;
    let mut i: u32 = 0;
    while i < n {
        let tmp = a.wrapping_add(b);
        a = b;
        b = tmp;
        i += 1;
    }
    a
}

/// Write a u32 as a Pascal string into buf (first byte = length, then ASCII digits).
/// Uses only subtraction — no multiply or divide needed on 68000.
/// Must be #[inline(never)] to prevent the compiler from optimizing subtraction
/// loops into division (which pulls in the large __udivsi3 runtime).
#[inline(never)]
fn u32_to_pstr(mut n: u32, buf: *mut u8) {
    let mut pos: usize = 1;
    let mut started = false;

    // Hundred-thousands
    let mut d = 0u8;
    while n >= 100000 { n -= 100000; d += 1; }
    if d > 0 { unsafe { *buf.add(pos) = b'0' + d; } pos += 1; started = true; }

    // Ten-thousands
    d = 0;
    while n >= 10000 { n -= 10000; d += 1; }
    if d > 0 || started { unsafe { *buf.add(pos) = b'0' + d; } pos += 1; started = true; }

    // Thousands
    d = 0;
    while n >= 1000 { n -= 1000; d += 1; }
    if d > 0 || started { unsafe { *buf.add(pos) = b'0' + d; } pos += 1; started = true; }

    // Hundreds
    d = 0;
    while n >= 100 { n -= 100; d += 1; }
    if d > 0 || started { unsafe { *buf.add(pos) = b'0' + d; } pos += 1; started = true; }

    // Tens
    d = 0;
    while n >= 10 { n -= 10; d += 1; }
    if d > 0 || started { unsafe { *buf.add(pos) = b'0' + d; } pos += 1; }

    // Ones
    unsafe { *buf.add(pos) = b'0' + n as u8; }
    pos += 1;

    // Set Pascal string length
    unsafe { *buf = (pos - 1) as u8; }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // QuickDraw globals on the stack — InitGraf fills them in
    // Must be 4-byte aligned (68000 Address Error on odd word/long access)
    let mut qd_globals: MaybeUninit<QdGlobals> = MaybeUninit::uninit();
    let the_port = unsafe { (qd_globals.as_mut_ptr() as *mut u8).add(206) };

    // Initialize the Toolbox managers
    traps::init_graf(the_port);
    traps::init_fonts();
    traps::init_windows();
    traps::init_menus();
    traps::te_init();
    traps::init_dialogs();

    // === TEST: fibonacci with runtime n from TickCount ===
    let ticks = traps::tick_count();
    let n = 10 + (ticks & 3);  // 10-13
    let fib = fibonacci(n);

    // Convert fib result to Pascal string (^0)
    let mut val = fib as u8;
    let mut d2 = b'0';
    while val >= 100 { val -= 100; d2 += 1; }
    let mut d1 = b'0';
    while val >= 10 { val -= 10; d1 += 1; }
    let d0 = b'0' + val;
    let str0: [u8; 4] = [3, d2, d1, d0];

    // Convert n to Pascal string (^1)
    let mut nval = n as u8;
    let mut nd1 = b'0';
    while nval >= 10 { nval -= 10; nd1 += 1; }
    let nd0 = b'0' + nval;
    let str1: [u8; 3] = [2, nd1, nd0];

    let empty: [u8; 1] = [0];

    traps::param_text(
        str0.as_ptr(),
        str1.as_ptr(),
        empty.as_ptr(),
        empty.as_ptr(),
    );
    traps::alert(128);

    traps::exit_to_shell();
}
