# I comandi di Zakix. L'elenco con le spiegazioni è in CLAUDE.md.

.PHONY: check fmt clippy test test-wasm deny mutants pilot

# L'edizione completa (ADR 0009). Senza, è quella gratuita: i controlli provano tutte e due.
FULL := zakix_core/full

check: fmt clippy test test-wasm deny

fmt:
	cargo fmt --all --check

clippy:
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo clippy --workspace --all-targets --locked --features $(FULL) -- -D warnings

# Copertura 100% di righe, regioni e funzioni. Fuori solo ciò che dice docs/architettura.md, punto 5.
COVERED := --ignore-filename-regex '(/main\.rs|/examples/)'
test:
	cargo llvm-cov clean --workspace
	cargo llvm-cov --no-report --workspace --locked
	cargo llvm-cov --no-report --workspace --locked --features $(FULL)
	cargo llvm-cov report $(COVERED) --fail-under-lines 100 --fail-under-regions 100 --fail-under-functions 100

# Le stesse prove del core compilate per WebAssembly, fatte girare da Node: la partita di riferimento deve
# lasciare la stessa impronta.
test-wasm:
	CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $(CURDIR)/scripts/wasi.mjs" \
		cargo test --quiet --package zakix_core --target wasm32-wasip1 --locked --features $(FULL) --test reference --test geometry

deny:
	cargo deny --locked check

# Nessun mutante vivo. SHARD=0/4 ne prova un quarto, come in CI.
SHARD ?= 0/1
mutants:
	cargo mutants --package zakix_core --features $(FULL) --no-shuffle --jobs $(or $(JOBS),2) --shard $(SHARD)

# Il pilota gioca da solo e stampa la tabella del bilanciamento (ADR 0013), nell'edizione completa.
GAMES ?= 1000
pilot:
	cargo run --quiet --release --locked --package zakix_agent --features full pilot $(GAMES)
