# Rust for the Mac SE

A working Rust application that runs on a real Apple Macintosh SE (68000 CPU, System 6). Uses `no_std` bare-metal Rust with inline assembly to call Mac OS Toolbox traps directly.

Currently displays an alert dialog: **"Hello from Rust on Mac SE!"**

## How It Works

1. Rust compiles to m68k ELF via the `m68k-unknown-none-elf` Tier 3 target (nightly)
2. `objcopy` extracts a flat binary from the ELF
3. `elf2mac.py` wraps the code in CODE 0 (jump table) + CODE 1 resources as MacBinary
4. `Rez` (from Retro68) compiles ALRT/DITL dialog resources and merges with CODE
5. `hcopy` places the final MacBinary onto an HFS floppy disk image

Mac OS Toolbox calls (InitGraf, InitWindows, Alert, ExitToShell, etc.) are made via 68000 A-line trap inline assembly in `src/traps.rs`.

## Build

Requires:
- Rust nightly with `rust-src` component (`rustup component add rust-src --toolchain nightly`)
- Retro68 toolchain built at `~/git/Retro68-build/toolchain/`
- hfsutils (`hmount`, `hcopy`, `humount`)

```
make build     # Rust -> m68k ELF (fast after first core build)
make convert   # ELF -> flat binary -> MacBinary with Rez resources
make disk      # Create 1440K HFS floppy image with the application
make disasm    # Disassemble ELF to verify 68000 instructions
```

## Run

```
~/mac68k/minivmac ~/mac68k/System6_0_1.dsk ./MacSeRust.dsk
```

## Project Structure

- `src/main.rs` — Entry point: initializes Toolbox managers, shows alert dialog
- `src/traps.rs` — Mac OS Trap wrappers via inline assembly
- `res/macserust.r` — Rez resource definitions (ALRT, DITL)
- `tools/elf2mac.py` — Converts flat m68k binary to MacBinary with CODE resources
- `.cargo/config.toml` — Cross-compilation config for m68k-unknown-none-elf

## Goals

- [x] Get m68k-unknown-none-elf target with no_std
- [x] Use inline assembly to call Mac Toolbox traps
- [x] Use Rez resource compiler to create proper Mac application
- [x] Display a dialog on a real (emulated) Mac SE
- [ ] Eventually link with Coco or other libraries
