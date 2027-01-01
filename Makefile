# I comandi di Zakix. L'elenco con le spiegazioni è in CLAUDE.md.

.PHONY: check fmt clippy test test-wasm deny mutants

check: fmt clippy test test-wasm deny

fmt:
	cargo fmt --all --check

clippy:
	cargo clippy --workspace --all-targets --locked -- -D warnings

# Copertura 100% di righe, regioni e funzioni. Fuori solo ciò che dice docs/architettura.md, punto 5.
COVERED := --ignore-filename-regex '(/main\.rs|/examples/)'
test:
	cargo llvm-cov clean --workspace
	cargo llvm-cov --no-report --workspace --locked
	cargo llvm-cov report $(COVERED) --fail-under-lines 100 --fail-under-regions 100 --fail-under-functions 100

# Le stesse prove del core compilate per WebAssembly, fatte girare da Node: la partita di riferimento deve
# lasciare la stessa impronta.
test-wasm:
	CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $(CURDIR)/scripts/wasi.mjs" \
		cargo test --quiet --package zakix_core --target wasm32-wasip1 --locked --test reference --test geometry

deny:
	cargo deny --locked check

# Nessun mutante vivo. SHARD=0/4 ne prova un quarto, come in CI.
SHARD ?= 0/1
mutants:
	cargo mutants --package zakix_core --no-shuffle --jobs $(or $(JOBS),2) --shard $(SHARD)
