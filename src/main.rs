#![no_std]
#![no_main]

use core::mem::MaybeUninit;
use core::panic::PanicInfo;

// C helper functions compiled with Retro68's GCC (correct m68k codegen).
// Mac Toolbox calls use inline trap words from Universal Interface headers.
// Arithmetic functions use GCC's battle-tested m68k register allocator.
unsafe extern "C" {
    fn mac_init_toolbox(qd_port_ptr: *mut u8);
    fn mac_tick_count() -> u32;
    fn mac_get_time_pstr(buf: *mut u8);
    fn mac_param_text(s0: *const u8, s1: *const u8, s2: *const u8, s3: *const u8);
    fn mac_alert(alert_id: i32) -> i32;
    fn mac_exit_to_shell() -> !;
    fn fibonacci(n: u32) -> u32;
    fn u32_to_pstr(n: u32, buf: *mut u8);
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

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // QuickDraw globals on the stack — InitGraf fills them in
    let mut qd_globals: MaybeUninit<QdGlobals> = MaybeUninit::uninit();
    let the_port = unsafe { (qd_globals.as_mut_ptr() as *mut u8).add(206) };

    // Stack buffers — C functions fill them, we only pass pointers.
    // Never call assume_init() — it triggers massive LLVM byte-shuffling codegen.
    let mut str0: MaybeUninit<[u8; 12]> = MaybeUninit::uninit();
    let mut str1: MaybeUninit<[u8; 12]> = MaybeUninit::uninit();
    let mut str2: MaybeUninit<[u8; 12]> = MaybeUninit::uninit();
    let empty: [u8; 1] = [0];

    unsafe {
        mac_init_toolbox(the_port);

        let ticks = mac_tick_count();
        let n = 10 + (ticks & 3);
        let fib = fibonacci(n);

        u32_to_pstr(fib, str0.as_mut_ptr() as *mut u8);
        u32_to_pstr(n, str1.as_mut_ptr() as *mut u8);
        mac_get_time_pstr(str2.as_mut_ptr() as *mut u8);

        mac_param_text(
            str0.as_ptr() as *const u8,
            str1.as_ptr() as *const u8,
            str2.as_ptr() as *const u8,
            empty.as_ptr(),
        );
        mac_alert(128);

        mac_exit_to_shell();
    }
}
