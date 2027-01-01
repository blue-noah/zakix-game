# Zakix per MSX2++ con il V9968 (docs/architettura.md, punto 8, e ADR 0011).
#
#   make core         compila la sonda, build/core.rom, 32 KB: gioca la partita di riferimento
#   make core-check   la gioca in openMSX: l'impronta deve essere quella del Mac. I tempi sono in build/core.txt
#   make profile      dove va il tempo di un passo, in build/core-profile.txt
#
# Servono:
# - SDCC 4.6, per l'assemblatore e il collegatore;
# - il Rust per lo Z80: tools/rust-z80.sh lo scarica e lo controlla;
# - un openMSX con il C-BIOS, che è libero: nessuna ROM di un MSX vero serve o sta nel repository. La prima
#   sonda non disegna, e le basta qualunque MSX; di suo usa quello che emula il V9968.

BUILD := build
TOOLS ?= $(HOME)/.cache/hirahira
RUST_Z80 ?= $(TOOLS)/rust-z80
OPENMSX_V9968 ?= $(TOOLS)/openmsx-v9968
OPENMSX ?= $(OPENMSX_V9968)/openMSX.app/Contents/MacOS/openmsx
export OPENMSX_HOME ?= $(OPENMSX_V9968)/home
MACHINE ?= C-BIOS_MSX2+_V9968
# Le prove non hanno suono: con lo schermo bloccato openMSX aspetterebbe l'audio per sempre.
SILENT := SDL_AUDIODRIVER=dummy

SDCC := sdcc
SDAS := sdasz80
PYTHON ?= python3
TARGET := z80-unknown-none-elf
ROM := $(BUILD)/core.rom

# Le variabili partono da RAM; la pila scende da STACK_TOP (start.s) e nulla la ferma: STACK è il minimo da
# lasciarle.
RAM := 0xC000
STACK_TOP := 0xF380
STACK := 4096

.PHONY: core core-check profile clean
.DEFAULT_GOAL := core

# Si collega solo l'oggetto della sonda, con dentro il core dopo l'LTO: l'aritmetica è quella in assembly di
# z80_rt.lib, e non i compiler_builtins di Rust.
core:
	@test -x "$(RUST_Z80)/bin/rustc" || { echo "manca il Rust per lo Z80 in $(RUST_Z80): tools/rust-z80.sh"; exit 1; }
	@mkdir -p $(BUILD)/core
	RUSTC="$(RUST_Z80)/bin/rustc" CARGO_TARGET_DIR="$(CURDIR)/$(BUILD)/rust" RUSTFLAGS="$(Z80_FLAGS)" \
		cargo build -q --release --locked --offline --target $(TARGET) --manifest-path probe/Cargo.toml
	cd $(BUILD)/core && archive="$(CURDIR)/$(BUILD)/rust/$(TARGET)/release/libzakix_msx_probe.a" && \
		"$(RUST_Z80)/bin/llvm-ar" p $$archive $$("$(RUST_Z80)/bin/llvm-ar" t $$archive | grep '^zakix_msx') > rust.o
	"$(RUST_Z80)/bin/elf2rel" $(BUILD)/core/rust.o $(BUILD)/core/rust.rel
	for file in start multiply; do $(SDAS) -o $(BUILD)/core/$$file.rel probe/src/$$file.s || exit 1; done
	$(SDCC) -mz80 --no-std-crt0 --nostdlib --code-loc 0x4018 --data-loc $(RAM) -o $(BUILD)/core.ihx \
		$(BUILD)/core/start.rel $(BUILD)/core/multiply.rel $(BUILD)/core/rust.rel -L "$(RUST_Z80)/lib/z80" -l z80_rt.lib
	@end=$$(awk '$$2 == "s__HEAP" {print $$1}' $(BUILD)/core.map); stack=$$(($(STACK_TOP) - 0x$$end)); \
		code=$$(awk '/^(_CODE|_HOME|_INITIALIZER|_GSINIT|_GSFINAL) /{n = $$5; sub(/\..*/, "", n); if (n > size[$$1]) size[$$1] = n + 0} END{for (area in size) t += size[area]; print t}' $(BUILD)/core.map); \
		echo "$$code byte di codice su 32744, $$stack per la pila"; \
		[ $$code -le 32744 ] || { echo "il codice non sta in 32 KB" >&2; exit 1; }; \
		[ $$stack -ge $(STACK) ] || { echo "alla pila restano meno di $(STACK) byte" >&2; exit 1; }
	makebin -s 0xC000 $(BUILD)/core.ihx $(BUILD)/core.bin
	@tail -c +16385 $(BUILD)/core.bin > $(ROM)

# L'impronta si legge dal core: sta scritta in un posto solo.
core-check: core
	@rm -f $(BUILD)/core.txt
	@$(SILENT) $(OPENMSX) -machine $(MACHINE) -carta $(ROM) -romtype Mirrored -script tools/core.tcl
	@cat $(BUILD)/core.txt
	@expected=$$(sed -n 's/^pub const SHORT: u32 = 0x\(.*\);/\1/p' ../crates/zakix_core/src/reference.rs | tr -d _ | tr A-F a-f); \
		grep -q "impronta $$expected, 1200 passi, giocati" $(BUILD)/core.txt || { echo "attesa $$expected" >&2; exit 1; }

# KIND conta solo i passi di un tipo: 4 senza eventi, 5 con un rimbalzo, 6 con la lama che parte, 7 con il taglio.
KIND ?=
profile: core
	$(PYTHON) tools/symbols.py $(BUILD)/core/rust.o $(BUILD)/core.map > $(BUILD)/core.sym
	@$(SILENT) KIND=$(KIND) $(OPENMSX) -machine $(MACHINE) -carta $(ROM) -romtype Mirrored -script tools/profile.tcl
	@head -n 25 $(BUILD)/core-profile$(KIND).txt

clean:
	rm -rf $(BUILD)
