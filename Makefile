RETRO68  := $(HOME)/git/Retro68-build/toolchain
TARGET   := m68k-unknown-none-elf
BIN      := target/$(TARGET)/release/macserust
APP_NAME := MacSeRust
DSK      := $(APP_NAME).dsk
BLANK    := $(HOME)/mac68k/blanks-1.1/1440K.dsk

OBJDUMP  := $(RETRO68)/bin/m68k-apple-macos-objdump

export RUST_MIN_STACK    := 33554432
export RETRO68_REAL_LD   := $(RETRO68)/bin/m68k-apple-macos-ld

.PHONY: build disk disasm clean run

build: $(BIN)

$(BIN): src/*.rs Cargo.toml .cargo/config.toml
	cargo build --release

disasm: $(BIN)
	$(OBJDUMP) -d $(BIN)

disk: $(DSK)

$(DSK): $(BIN)
	cp $(BLANK) $(DSK)
	hmount $(DSK)
	hcopy -m $(BIN) ':$(APP_NAME)'
	humount

clean:
	cargo clean
	rm -f $(DSK)
