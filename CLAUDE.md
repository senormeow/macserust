# MacSeRust

Rust application targeting a real Macintosh SE (68000 CPU, System 6).

## Architecture

- `no_std`, `no_main` bare-metal Rust targeting `m68k-unknown-none-elf` (Tier 3, requires nightly)
- **Hybrid C/Rust**: GCC (Retro68) compiles Mac Toolbox wrappers, event loops, and the simple `NewWindow` helper in `csrc/helpers.c`. Rust owns program structure and Ferris drawing in `src/main.rs`. This avoids LLVM m68k codegen bugs in known-problem areas while keeping drawing logic in Rust.
- `tools/elf2mac.py` wraps flat binary in CODE 0 (jump table) + CODE 1 as MacBinary
- `Rez` (Retro68) compiles dialog resources (ALRT, DITL) from `res/macserust.r`
- Tested with Mini vMac emulator at `~/mac68k/minivmac`

## Build Pipeline

Requires nightly Rust with `rust-src` component. Building `core` from source (`-Zbuild-std=core`) is expensive — use `-j1` to avoid OOM on WSL. Core is cached after first build.

```
make build     # C helpers (GCC) + Rust -> ELF (fast after first build)
make convert   # ELF -> objcopy -> elf2mac.py (CODE) -> Rez (merge ALRT/DITL) -> MacBinary
make disk      # Copy MacBinary onto 1440K HFS floppy image via hcopy -m
make disasm    # Disassemble ELF to verify 68000 instructions
```

**IMPORTANT**: cargo does NOT track `csrc/helpers.o` as a dependency. After modifying `csrc/helpers.c`, you must `touch src/main.rs` to force cargo to re-link. Otherwise the old helpers.o stays in the ELF.

## Toolchain

- Retro68 built at `~/git/Retro68-build/toolchain/` — provides m68k GCC, linker, objcopy, objdump
- Rez at `~/git/Retro68-build/build-host/Rez/Rez` — resource compiler
- Rez includes at `~/git/Retro68-build/toolchain/RIncludes/`
- Retro68 source at `~/git/Retro68/` — reference for resource fork format, Elf2Mac internals
- Blank disk images at `~/mac68k/blanks-1.1/`
- hfsutils (hmount, hcopy, humount) for disk image manipulation

## Key Constraints

- Target CPU is pure 68000 (not 68020/030) — use `-C target-cpu=M68000`
- Do NOT use Elf2Mac as cargo's linker — it changes rustflags which invalidates the core cache and triggers a full rebuild that can crash WSL
- Keep the multi-step pipeline: cargo builds ELF (for debugging), elf2mac.py creates CODE resources, Rez compiles dialog resources and merges
- No static mut data — all data must be stack-allocated. The flat binary has no relocation support, so absolute addresses break when the Segment Loader places CODE 1 at its chosen address.
- `link.ld` linker script forces `_start` to be the first symbol in the flat binary. This is critical because `elf2mac.py` hardcodes CODE 1 entry offset as 0 — without this, the Segment Loader may jump into a random function instead of `_start`.
- Stack-allocated buffers for QuickDraw globals must be 4-byte aligned (`#[repr(C, align(4))]`). `MaybeUninit<[u8; N]>` has alignment 1 and the compiler may place it at an odd stack offset, causing 68000 Address Error.
- Never call `assume_init()` on `MaybeUninit` buffers filled by C — LLVM generates massive byte-shuffling codegen (endian reassembly). Just pass raw pointers to C functions and keep buffers as `MaybeUninit`.

## LLVM m68k Backend Bugs

- **Condition code bug**: MOVE.L to data registers sets condition codes on real 68000, but LLVM doesn't model this. The register allocator inserts MOVE between CMP and Bcc, corrupting flags. Breaks loops at opt-level > 0. Workaround: move all loops to GCC-compiled C code.
- **Illegal instruction at opt-level=0**: LLVM SIGSEGV when compiling compiler_builtins; unidentified crashes in the resulting binary.
- **Loop idiom recognition**: LLVM converts subtraction-based digit loops into `__udivsi3`/`__mulsi3` calls at opt-level=3.

## ABI Mismatch: LLVM vs GCC on m68k

**CRITICAL**: LLVM's m68k `extern "C"` uses the SysV ABI which promotes all arguments to 32 bits. GCC's `m68k-apple-macos` target uses the classic Mac ABI which passes `int16_t` as 16 bits on the stack.

- All C helper functions called from Rust with 16-bit parameters MUST declare those parameters as `int` (32-bit) in both the C signature and the Rust `extern "C"` declaration.
- Example: `int mac_alert(int alert_id)` in C, `fn mac_alert(alert_id: i32) -> i32` in Rust.
- If you use `int16_t`/`i16`, the callee reads the wrong stack offset and gets garbage (typically 0 for small values due to big-endian layout).
- 32-bit arguments and pointer arguments are unaffected (both ABIs agree on their size).
- **Pointer return values are NOT safe across the Rust/GCC boundary.** GCC returns `void *` in `%d0` (data register), but LLVM's SysV ABI reads pointer return types from `%a0` (address register). Rust gets garbage and crashes. Fix: return `uint32_t`/`u32` instead of `void *`/`*mut u8`, and cast on the Rust side. The current code does this in `mac_new_window_simple`.
- For complex Toolbox calls with many narrow-type parameters (Boolean, short), prefer "simplified" C wrappers that hardcode the narrow values and only expose pointer/32-bit params to Rust. See `mac_new_window_simple` which hardcodes visible, procID, goAway, refCon inside C.

## Position-Independent Code (PIC) Requirements

The flat binary is loaded at a runtime address by the Segment Loader. All code must be position-independent.

- Rust is compiled with `-C relocation-model=pic` — LLVM generates PC-relative calls (`jsr %pc@(offset)`).
- C helpers are compiled with `-fPIC` — GCC generates PC-relative calls.
- Do not build large C helpers by calling your own exported helper wrappers. GCC may route those calls through a GOT (`lea _GLOBAL_OFFSET_TABLE_, %a5` then `jsr %a0@`), which relies on linked absolute addresses that are not safe in this flat-binary loader model. For complex helpers, call Toolbox/QuickDraw APIs directly so the compiler emits inline trap words instead of GOT indirections.
- Avoid manual stack-building wrappers for complex Toolbox calls when a direct GCC-compiled helper is sufficient. The earlier handwritten `mac_new_window` trap wrapper was removed because its inline asm adjusted `%sp`, which let GCC materialize later operands from the wrong stack slots.
- **libgcc trap**: libgcc's math functions (`__udivsi3`, `__mulsi3`) are leaf functions (no calls) and work fine. But `__umodsi3` calls `__udivsi3` and `__mulsi3` with **absolute JSR** (opcode `4eb9`). The 68000's 24-bit address bus wraps the link address `0x80000xxx` into low memory globals, causing crashes. Fix: provide a self-contained PIC `__umodsi3` in `csrc/helpers.c` that overrides libgcc's version.
- **Verify with**: `make disasm | grep '4eb9'` — there should be ZERO absolute JSR instructions in the final binary.
- Rust's `compiler_builtins` also provides weak (`W`) `__umodsi3` — our strong definition in helpers.o overrides it.

## Trap Calling Convention

- Toolbox traps (e.g. SysBeep 0xA9C8): push params onto stack, emit `.short 0xANNN`
- For functions returning a value: push space for result FIRST, then params, then trap. Pop result after.
- OS traps (e.g. memory manager): load params into registers, emit `.short 0xANNN`
- Trap words are 68000 A-line exceptions — the trap dispatcher routes them
- Active trap wrappers are in `csrc/helpers.c` using Retro68's Universal Interface headers (ONEWORDINLINE/TWOWORDINLINE macros). `src/traps.rs` exists for reference but is not imported.
