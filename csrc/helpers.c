/*
 * C helper functions for MacSeRust
 *
 * Compiled with Retro68's GCC which has a correct m68k backend.
 * LLVM's m68k backend has a codegen bug where MOVE clobbers condition
 * codes between CMP and Bcc, breaking loops. GCC handles this correctly.
 *
 * All Mac Toolbox calls go through Retro68's Universal Interface headers,
 * which emit inline trap words via ONEWORDINLINE/TWOWORDINLINE macros.
 */

#include <Quickdraw.h>
#include <Fonts.h>
#include <MacWindows.h>
#include <Menus.h>
#include <TextEdit.h>
#include <Dialogs.h>
#include <DateTimeUtils.h>
#include <OSUtils.h>
#include <SegLoad.h>

#include <stdint.h>

/* Minimal memcpy — no libc in bare-metal. GCC emits memcpy for
 * struct/string copies with -fPIC (copies .rodata to stack). */
void *memcpy(void *dst, const void *src, unsigned long n)
{
    uint8_t *d = dst;
    const uint8_t *s = src;
    while (n--)
        *d++ = *s++;
    return dst;
}

/* --- Toolbox initialization --- */

void mac_init_toolbox(void *qd_port_ptr)
{
    InitGraf(qd_port_ptr);
    InitFonts();
    InitWindows();
    InitMenus();
    TEInit();
    InitDialogs(NULL);
}

/* --- System utilities --- */

uint32_t mac_tick_count(void)
{
    return (uint32_t)TickCount();
}

void mac_exit_to_shell(void)
{
    ExitToShell();
}

/* --- Date/Time --- */

void mac_get_time_pstr(uint8_t *buf)
{
    unsigned long secs;
    DateTimeRec dt;
    GetDateTime(&secs);
    SecondsToDate(secs, &dt);
    buf[0] = 8;
    buf[1] = '0' + dt.hour / 10;
    buf[2] = '0' + dt.hour % 10;
    buf[3] = ':';
    buf[4] = '0' + dt.minute / 10;
    buf[5] = '0' + dt.minute % 10;
    buf[6] = ':';
    buf[7] = '0' + dt.second / 10;
    buf[8] = '0' + dt.second % 10;
}

/* --- Dialog Manager --- */

void mac_param_text(const uint8_t *s0, const uint8_t *s1,
                    const uint8_t *s2, const uint8_t *s3)
{
    ParamText((ConstStr255Param)s0, (ConstStr255Param)s1,
              (ConstStr255Param)s2, (ConstStr255Param)s3);
}

/*
 * All int16_t parameters are declared as int (32-bit) to match LLVM's m68k
 * calling convention which promotes all arguments to 32 bits (SysV ABI).
 * GCC's m68k-apple-macos target passes int16_t as 16 bits (classic Mac ABI).
 * Using int avoids the ABI mismatch at the Rust→C boundary.
 */

int mac_alert(int alert_id)
{
    return Alert((int16_t)alert_id, NULL);
}

/* --- QuickDraw drawing --- */

void mac_move_to(int h, int v) { MoveTo(h, v); }
void mac_line_to(int h, int v) { LineTo(h, v); }
void mac_line(int dh, int dv) { Line(dh, dv); }
void mac_pen_size(int w, int h) { PenSize(w, h); }
void mac_pen_normal(void) { PenNormal(); }
void mac_frame_rect(const Rect *r) { FrameRect(r); }
void mac_paint_rect(const Rect *r) { PaintRect(r); }
void mac_erase_rect(const Rect *r) { EraseRect(r); }
void mac_frame_oval(const Rect *r) { FrameOval(r); }
void mac_paint_oval(const Rect *r) { PaintOval(r); }
void mac_erase_oval(const Rect *r) { EraseOval(r); }
void mac_frame_round_rect(const Rect *r, int ow, int oh)
{
    FrameRoundRect(r, ow, oh);
}
void mac_frame_arc(const Rect *r, int start, int arc)
{
    FrameArc(r, start, arc);
}
void mac_fore_color(int32_t color) { ForeColor(color); }
void mac_back_color(int32_t color) { BackColor(color); }

/* --- Window management --- */

#include <Events.h>

void mac_init_cursor(void) { InitCursor(); }

uint32_t mac_new_window_simple(const Rect *bounds, const uint8_t *title)
{
    WindowPtr result = NewWindow(NULL, bounds, (ConstStr255Param)title,
                                 1, 4, (WindowPtr)-1, 1, 0);
    return (uint32_t)result;
}

void mac_set_port(void *port) { SetPort((GrafPtr)port); }

/* --- Text drawing --- */

void mac_text_font(int font) { TextFont((short)font); }
void mac_text_size(int size) { TextSize((short)size); }
void mac_draw_string(const uint8_t *s) { DrawString((ConstStr255Param)s); }

/* --- Event loop (kept in C — LLVM m68k loop bug) --- */

void mac_wait_click_or_key(void)
{
    EventRecord evt;
    while (1)
    {
        if (GetNextEvent(mDownMask | keyDownMask, &evt))
            break;
    }
}

/* --- Pure computation (loops that LLVM m68k can't compile correctly) --- */

uint32_t fibonacci(uint32_t n)
{
    uint32_t a = 0, b = 1;
    for (uint32_t i = 0; i < n; i++)
    {
        uint32_t tmp = a + b;
        a = b;
        b = tmp;
    }
    return a;
}

/* Convert uint32 to Pascal string using only subtraction.
 * Avoids __udivsi3/__umodsi3 which have PIC issues with libgcc. */
void u32_to_pstr(uint32_t n, uint8_t *buf)
{
    if (n == 0)
    {
        buf[0] = 1;
        buf[1] = '0';
        return;
    }
    int pos = 1;
    int started = 0;
    uint8_t d;
#define DIGIT(pow)            \
    d = 0;                    \
    while (n >= (pow))        \
    {                         \
        n -= (pow);           \
        d++;                  \
    }                         \
    if (d || started)         \
    {                         \
        buf[pos++] = '0' + d; \
        started = 1;          \
    }
    DIGIT(1000000000u)
    DIGIT(100000000u)
    DIGIT(10000000u)
    DIGIT(1000000u)
    DIGIT(100000u)
    DIGIT(10000u)
    DIGIT(1000u)
    DIGIT(100u)
    DIGIT(10u)
#undef DIGIT
    buf[pos++] = '0' + (uint8_t)n;
    buf[0] = (uint8_t)(pos - 1);
}
