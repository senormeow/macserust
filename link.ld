/* Linker script for MacSeRust
 * Ensures _start is placed at the very beginning of the flat binary,
 * so the CODE 1 entry point (offset 0) jumps to _start, not some
 * other function the linker happened to place first.
 */

ENTRY(_start)

SECTIONS
{
    . = 0x80000000;

    .text : {
        /* _start MUST be first — CODE 1 header offset 0 jumps here */
        *(.text._start)
        *(.text._start.*)
        *(.text)
        *(.text.*)
    }

    .rodata : {
        *(.rodata)
        *(.rodata.*)
    }

    .data : {
        *(.data)
        *(.data.*)
    }

    .bss : {
        *(.bss)
        *(.bss.*)
    }

    /DISCARD/ : {
        *(.comment)
        *(.eh_frame)
        *(.eh_frame_hdr)
        *(.ARM.*)
        *(.note.*)
    }
}
