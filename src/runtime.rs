//! Software runtime support for 68000
//!
//! The 68000 only has 16-bit multiply (MULU/MULS). 32-bit multiply/divide
//! functions (__mulsi3, __udivsi3, etc.) are provided by Retro68's libgcc,
//! which is compiled with GCC's correct m68k backend.
//!
//! LLVM's m68k backend has a codegen bug where MOVE.L to a data register
//! (which sets condition codes on real 68000) is inserted between comparisons
//! and branches, corrupting the CC. This makes compiler-generated division
//! loops produce wrong results. Using GCC's libgcc sidesteps this entirely.
