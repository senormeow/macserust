# MacSeRust

Rust application targeting a real Macintosh SE (68000 CPU, System 6).

## Architecture

- `no_std`, `no_main` bare-metal Rust targeting `m68k-unknown-none-elf` (Tier 3, requires nightly)
- Mac OS Toolbox/OS calls via inline assembly A-line traps in `src/traps.rs`
- `tools/elf2mac.py` wraps flat binary in CODE 0 (jump table) + CODE 1 as MacBinary
- `Rez` (Retro68) compiles dialog resources (ALRT, DITL) from `res/macserust.r`
- Tested with Mini vMac emulator at `~/mac68k/minivmac`

## Build Pipeline

Requires nightly Rust with `rust-src` component. Building `core` from source (`-Zbuild-std=core`) is expensive — use `-j1` to avoid OOM on WSL. Core is cached after first build.

```
make build     # Rust -> ELF (fast after first build)
make convert   # ELF -> objcopy -> elf2mac.py (CODE) -> Rez (merge ALRT/DITL) -> MacBinary
make disk      # Copy MacBinary onto 1440K HFS floppy image via hcopy -m
make disasm    # Disassemble ELF to verify 68000 instructions
```

## Toolchain

- Retro68 built at `~/git/Retro68-build/toolchain/` — provides m68k linker, objcopy, objdump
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
- 68000 has no hardware multiply — avoid operations that trigger `__mulsi3` (e.g. zeroing large arrays). Use `MaybeUninit` for buffers.
- LLVM m68k assembler does not support `clr` with pre-decrement addressing (`clr.l -(sp)`). Use `move.l #0, -(sp)` instead.

## Trap Calling Convention

- Toolbox traps (e.g. SysBeep 0xA9C8): push params onto stack, emit `.short 0xANNN`
- For functions returning a value: push space for result FIRST, then params, then trap. Pop result after.
- OS traps (e.g. memory manager): load params into registers, emit `.short 0xANNN`
- Trap words are 68000 A-line exceptions — the trap dispatcher routes them
