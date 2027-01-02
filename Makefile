# I comandi di Zakix. L'elenco con le spiegazioni è in CLAUDE.md.

.PHONY: check fmt clippy test test-wasm deny mutants pilot snapshot web web-test serve phone worker worker-test play sounds

# L'edizione completa (ADR 0009). Senza, è quella gratuita: i controlli provano tutte e due.
FULL := zakix_core/full,zakix_scene/full,zakix_play/full,zakix_audio/full
WEB := wasm32-unknown-unknown

check: fmt clippy test test-wasm deny

fmt:
	cargo fmt --all --check

clippy:
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo clippy --workspace --all-targets --locked --features $(FULL) -- -D warnings
	cargo clippy --package zakix_web --target $(WEB) --locked -- -D warnings

# Copertura 100% di righe, regioni e funzioni. Fuori solo ciò che dice docs/architettura.md, punto 5.
COVERED := --ignore-filename-regex '(/main\.rs|/gpu\.rs|/examples/)'
test:
	cargo llvm-cov clean --workspace
	cargo llvm-cov --no-report --workspace --locked
	cargo llvm-cov --no-report --workspace --locked --features $(FULL)
	cargo llvm-cov report $(COVERED) --fail-under-lines 100 --fail-under-regions 100 --fail-under-functions 100

# Le stesse prove del core compilate per WebAssembly, fatte girare da Node: la partita di riferimento deve
# lasciare la stessa impronta.
test-wasm:
	CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $(CURDIR)/scripts/wasi.mjs" \
		cargo test --quiet --package zakix_core --target wasm32-wasip1 --locked --features zakix_core/full --test reference --test geometry
	CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $(CURDIR)/scripts/wasi.mjs" \
		cargo test --quiet --package zakix_play --target wasm32-wasip1 --locked --test picture

deny:
	cargo deny --locked check

# Nessun mutante vivo. SHARD=0/6 ne prova un sesto, come in CI.
SHARD ?= 0/1
mutants:
	cargo mutants --package zakix_core --package zakix_scene --features full --no-shuffle --jobs $(or $(JOBS),2) --shard $(SHARD)

# Il pilota gioca da solo e stampa la tabella del bilanciamento (ADR 0013), nell'edizione completa.
GAMES ?= 1000
pilot:
	cargo run --quiet --release --locked --package zakix_agent --features full pilot $(GAMES)

# Dei quadri di ogni mondo in snapshots/, da guardare prima di aggiornare le impronte della scena.
snapshot:
	cargo run --quiet --release --locked --package zakix_scene --features full --example snapshot

# Tutti i suoni in snapshots/suoni.wav, da ascoltare.
sounds:
	cargo run --quiet --release --locked --package zakix_audio --features full --example wav

# Il Worker che pubblica web/dist sotto /play/ (ADR 0012), pronto per `cf deploy --prebuilt`. Non pubblica
# niente. Non ricostruisce il gioco: si pubblica proprio quello provato.
worker:
	rm -rf web/cloudflare/site
	mkdir -p web/cloudflare/site
	cp -R web/dist web/cloudflare/site/play
	cp web/cloudflare/_headers web/cloudflare/site/
	npm ci --prefix web/cloudflare --ignore-scripts --no-audit --no-fund
	cd web/cloudflare && CF_SEND_TELEMETRY=false npx --no-install cf build

# Lo stesso Worker, in locale: le intestazioni, i 404 e una partita.
worker-test: worker
	node web/smoke/worker.mjs

# Il gioco sul Mac, edizione completa.
play:
	cargo run --quiet --release --locked --package zakix_native --features full

# La versione web in web/dist. Con l'edizione completa non si deve compilare (ADR 0009).
web:
	./scripts/build-web.sh
	@cargo check --quiet --package zakix_web --target $(WEB) --locked --features $(FULL) 2>&1 \
		| grep -q 'la versione web è solo quella gratuita' \
		|| { echo "errore: la versione web si compila con l'edizione completa"; exit 1; }

# La stessa, giocata in Chromium e in WebKit. Le schermate vanno in web/smoke/shots.
web-test: web
	npm ci --prefix web/smoke --no-audit --no-fund
	node web/smoke/smoke.mjs

serve: web
	node web/smoke/serve.mjs

# Aperta a tutta la rete locale, finché non si ferma con Ctrl+C.
phone: web
	HOST=0.0.0.0 node web/smoke/serve.mjs
