//! Software runtime support for 68000
//!
//! The 68000 only has 16-bit multiply (MULU/MULS).
//! The compiler needs 32-bit multiply (__mulsi3) for general code.

/// 32-bit unsigned multiply via shift-and-add.
/// Required by compiler_builtins on m68k when targeting pure 68000.
#[unsafe(no_mangle)]
pub extern "C" fn __mulsi3(mut a: u32, mut b: u32) -> u32 {
    let mut result: u32 = 0;
    while b != 0 {
        if b & 1 != 0 {
            result = result.wrapping_add(a);
        }
        a <<= 1;
        b >>= 1;
    }
    result
}
