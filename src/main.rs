#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

use core::mem::MaybeUninit;
use core::panic::PanicInfo;

mod traps;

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
    // QuickDraw globals on the stack (no static data = no absolute addresses).
    // InitGraf stores ~206 bytes of globals below the pointer we give it.
    // thePort (4 bytes) sits at the top of this block.
    // Uninitialized is fine — InitGraf fills it in.
    let mut qd_globals: MaybeUninit<[u8; 210]> = MaybeUninit::uninit();
    let the_port = unsafe { (qd_globals.as_mut_ptr() as *mut u8).add(206) };

    // Initialize the Toolbox managers
    traps::init_graf(the_port);
    traps::init_fonts();
    traps::init_windows();
    traps::init_menus();
    traps::te_init();
    traps::init_dialogs();

    // Show alert dialog (ALRT resource ID 128)
    traps::alert(128);

    traps::exit_to_shell();
}
