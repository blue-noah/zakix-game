# Zakix sull'Amiga 1200 AGA (docs/architettura.md, punto 7, e ADR 0011).
#
#   make probe          compila la sonda e gioca la partita di riferimento in Copperline, su un A1200 con il 68030
#   make probe-stock    la stessa partita sull'A1200 di serie, 68EC020 a 14 MHz
#
#   make draw           la seconda sonda: una lastra, un taglio e lo zoom; make draw-stock sull'A1200 di serie
#
# La sonda esce con 0 solo se l'impronta è quella del Mac. I tempi restano in build/probe-*.txt.
#
# Servono:
# - la nightly fissata in rust-toolchain.toml, con rust-src;
# - il nostro llc corretto per il 68020: tools/llc.sh lo scarica;
# - podman o docker, per il collegatore GNU m68k e per vlink;
# - Copperline. Una Kickstart propria si passa con KICKSTART=...; altrimenti parte la ROM AROS.

BUILD := build
TARGET := m68k-unknown-none-elf
CPU := M68020

LLC ?= $(HOME)/.cache/hirahira/llvm-m68k/bin/llc
LLC_FLAGS := -O3 -mcpu=$(CPU) -code-model=large -filetype=obj -relocation-model=static \
	-function-sections -data-sections -trap-unreachable -no-trap-after-noreturn

CONTAINER ?= $(shell command -v podman 2>/dev/null || command -v docker 2>/dev/null)
CONTAINER_USER := $(if $(findstring docker,$(notdir $(CONTAINER))),--user $(shell id -u):$(shell id -g))
LINKER_IMAGE := zakix-amiga-binutils
# vlink, da ELF al formato Hunk: l'immagine amiga-gcc fissata per impronta.
VLINK_IMAGE := docker.io/stefanreinauer/amiga-gcc:gcc-v16.2-20261201@sha256:865f6c777afee2047d99f5b590034ff36c350c54bf4db1318add1aad452344b6

COPPERLINE ?= $(shell command -v copperline 2>/dev/null || echo /Applications/Copperline.app/Contents/MacOS/copperline)
KICKSTART ?=
# Oltre questo tempo emulato la sonda è bloccata: Copperline salva lo schermo ed esce.
PROBE_SECONDS ?= 300

# Quale sonda: probe gioca la partita di riferimento, draw disegna una lastra.
NAME ?= probe
OUT = $(BUILD)/$(NAME)
RELEASE = $(OUT)/target/$(TARGET)/release

.PHONY: probe probe-stock draw draw-stock build clean
.DEFAULT_GOAL := probe

# $(1) il nome della macchina, e del suo file.
define PLAY
	@"$(COPPERLINE)" $(KICKSTART) --factory --config $(1).toml --noaudio --run-stack 16384 --run $(OUT)/zakix-probe \
		--screenshot-after $(PROBE_SECONDS) $(BUILD)/timeout.png --exit-on-return > $(BUILD)/probe-$(1).log 2>&1; \
		status=$$?; grep -o 'zakix: .*' $(BUILD)/probe-$(1).log | tee $(BUILD)/probe-$(1).txt; \
		[ $$status -eq 0 ] || { tail -n 20 $(BUILD)/probe-$(1).log; echo "la sonda esce con $$status" >&2; exit 1; }
endef

probe: build
	$(call PLAY,a1200)

probe-stock: build
	$(call PLAY,a1200-stock)

# La sonda del disegno non torna mai: a DRAW_SECONDS Copperline ne salva lo schermo ed esce.
DRAW_SECONDS ?= 40
define DRAW
	@"$(COPPERLINE)" $(KICKSTART) --factory --config $(1).toml --noaudio --run-stack 16384 --run $(OUT)/zakix-draw \
		--screenshot-after $(DRAW_SECONDS) $(BUILD)/draw-$(1).png > $(BUILD)/draw-$(1).log 2>&1; \
		grep -o 'zakix: .*' $(BUILD)/draw-$(1).log | tee $(BUILD)/draw-$(1).txt; \
		grep -q finito $(BUILD)/draw-$(1).txt || { tail -n 20 $(BUILD)/draw-$(1).log; exit 1; }
endef

draw draw-stock: NAME = draw
draw: build
	$(call DRAW,a1200)

draw-stock: build
	$(call DRAW,a1200-stock)

build:
	@test -x "$(LLC)" || { echo "manca il nostro llc in $(LLC): tools/llc.sh lo scarica"; exit 1; }
	@mkdir -p $(OUT)
	cd $(NAME) && CARGO_TARGET_DIR="$(CURDIR)/$(OUT)/target" \
		RUSTFLAGS="-C target-cpu=$(CPU) -C save-temps" \
		cargo rustc --quiet --locked --lib --crate-type staticlib --release --target $(TARGET) \
			-Z build-std=core,compiler_builtins -Z build-std-features=compiler-builtins-mem
	"$(LLC)" $(LLC_FLAGS) -o $(OUT)/program.o \
		$$(ls -t $(RELEASE)/build/zakix_amiga_$(NAME)/*/out/*.rcgu.o.rcgu.bc | head -n 1)
	"$(LLC)" $(LLC_FLAGS) -o $(OUT)/builtins.o \
		$$(ls $(RELEASE)/build/compiler_builtins/*/out/*.rcgu.bc | grep -v no-opt)
	$(CONTAINER) build -q -t $(LINKER_IMAGE) .
	$(CONTAINER) run --rm $(CONTAINER_USER) -v "$(CURDIR):/work" -w /work $(LINKER_IMAGE) \
		sh -c 'for file in $(NAME)/src/*.s; do [ -e $$file ] && m68k-linux-gnu-as -m68020 -o $(OUT)/asm.o $$file; done; true'
	$(CONTAINER) run --rm $(CONTAINER_USER) -v "$(CURDIR):/work" -w /work $(LINKER_IMAGE) \
		m68k-linux-gnu-ld -r -T one-hunk.ld --gc-sections -e _start -o $(OUT)/program.elf \
			$(OUT)/program.o $(OUT)/builtins.o $(if $(wildcard $(NAME)/src/*.s),$(OUT)/asm.o)
	$(CONTAINER) run --rm --platform linux/amd64 $(CONTAINER_USER) -v "$(CURDIR):/work" -w /work \
		$(VLINK_IMAGE) vlink -bamigahunk -Bstatic -s -o $(OUT)/zakix-$(NAME) $(OUT)/program.elf

clean:
	rm -rf $(BUILD)
