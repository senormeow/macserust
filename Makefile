RETRO68  := $(HOME)/git/Retro68-build/toolchain
TARGET   := m68k-unknown-none-elf
OUT_DIR  := target/$(TARGET)/release
ELF      := $(OUT_DIR)/macserust
FLAT_BIN := $(OUT_DIR)/macserust.flat
CODE_BIN := $(OUT_DIR)/code.bin
MAC_BIN  := $(OUT_DIR)/macserust.bin
APP_NAME := MacSeRust
DSK      := $(APP_NAME).dsk
BLANK    := $(HOME)/mac68k/blanks-1.1/1440K.dsk

OBJCOPY  := $(RETRO68)/bin/m68k-apple-macos-objcopy
OBJDUMP  := $(RETRO68)/bin/m68k-apple-macos-objdump
REZ      := $(HOME)/git/Retro68-build/build-host/Rez/Rez
RINC     := $(RETRO68)/RIncludes

# -j1 keeps memory usage low when building core from source
CARGO_FLAGS := -Zbuild-std=core --release -j1

.PHONY: build convert disk disasm clean

# Step 1: Compile Rust to m68k ELF
build:
	cargo build $(CARGO_FLAGS)

# Step 2: Extract flat binary from ELF
$(FLAT_BIN): build
	$(OBJCOPY) -O binary $(ELF) $(FLAT_BIN)

# Step 3: Wrap flat binary into MacBinary with CODE 0 + CODE 1
$(CODE_BIN): $(FLAT_BIN)
	python3 tools/elf2mac.py $(FLAT_BIN) $(CODE_BIN) $(APP_NAME)

# Step 4: Use Rez to compile resources (ALRT, DITL) and merge CODE from code.bin
convert: $(CODE_BIN)
	$(REZ) -I $(RINC) res/macserust.r --copy $(CODE_BIN) \
		-o $(MAC_BIN) -t APPL -c "????"

# Step 5: Create disk image for emulator
disk: convert
	cp $(BLANK) $(DSK)
	hmount $(DSK)
	hcopy -m $(MAC_BIN) ':$(APP_NAME)'
	humount

disasm: build
	$(OBJDUMP) -d $(ELF)

clean:
	cargo clean
	rm -f $(DSK)
