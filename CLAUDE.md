# Zakix

Arcade di tagli. Tagli un'arena con una lama; il pezzo libero cade, quello con il mostro torna a riempire lo schermo. Rust per macOS, browser, Amiga 1200 e MSX2++.

Leggi, in quest'ordine: `docs/gioco.md` (che cosa fa), `docs/architettura.md` (come si scrive), `docs/adr/README.md` (perché), e il piano che ti è stato dato, in `docs/plans/`.

## Regole che non si negoziano

- **Una regola di gioco nasce in `zakix_core`, con i suoi test.** Un adapter che prende una decisione di gioco è un difetto.
- **Niente virgola mobile, allocazioni, `std` o dipendenze** in `zakix_core` e `zakix_scene`.
- **Stessa partita, stessa impronta, ovunque.** Se l'impronta cambia, è cambiata una regola: si aggiorna nello stesso commit, con il motivo.
- **`unsafe` vietato nel workspace.** È ammesso solo nei crate di `amiga/` e `msx/`, che stanno fuori.
- **Copertura 100%** di righe, regioni e funzioni; **nessun mutante vivo** in core e scena; `clippy` pedantic senza avvisi.
- **Una decisione di architettura è un ADR**, nella stessa PR del codice. Gli ADR non si cancellano: si sostituiscono.
- **Una misura, non una stima.** Ogni affermazione sui tempi porta macchina, data e numero.
- **L'edizione gratuita non contiene i mondi a pagamento** (ADR 0009): non nascosti, assenti. E quella completa non si carica mai su GitHub, artefatti compresi.
- **Il repository è pubblico, la licenza no** (ADR 0008): niente segreti, percorsi personali o appunti privati nei file, nei commit e nelle PR.

## Come si lavora

- Un ramo e una PR per tappa. Titoli Conventional Commits in inglese (`feat(core): …`, `fix(msx): …`, `perf(amiga): …`); il corpo dice il perché, non il cosa. In fondo la riga `Assisted-by: Claude:<modello>`.
- Squash su `main`, solo con `ci-ok` verde.
- Documenti e commenti in italiano, nomi nel codice in inglese. Test in stile BDD: il nome dice la regola.
- Le Action sono fissate con lo SHA del commit, gli strumenti scaricati con lo SHA-256.
- `HiraHira` e `dinoshark-game` sono i modelli. Si possono leggere e se ne può copiare il codice, perché l'autore è lo stesso. **Non si modificano.**

## Comandi

Nel `Makefile`, da tenere aggiornati qui. Quelli segnati con ○ arrivano con la loro tappa:

| Comando | Che cosa fa |
| --- | --- |
| `make check` | tutto ciò che la CI controlla: fmt, clippy, test con copertura, test in WebAssembly, deny |
| `make mutants` | mutation testing di core e scena |
| `make pilot` | il pilota gioca 1 000 partite per carattere e ne fa la tabella |
| `make snapshot` | salva in `snapshots/` dei quadri di ogni mondo, da guardare |
| `make sounds` | salva tutti i suoni in `snapshots/suoni.wav`, da ascoltare |
| `uv run scripts/glyphs.py` | rigenera le lettere dal font |
| `make play` | il gioco sul Mac, edizione completa |
| `make web` | la versione web in `web/dist`; `make serve` la serve in locale |
| `make phone` | come `make serve`, ma aperta alla rete di casa: per provarla su un telefono |
| `make web-test` | la gioca in Chromium e WebKit, e salva le schermate |
| `make worker` | dopo `make web`, il Worker che lo pubblica sotto `/play/`; `make worker-test` lo prova in locale |
| `make -C amiga probe probe-stock` | la sonda su A1200 con 68030 e di serie |
| `make -C amiga draw draw-stock` | la sonda del disegno: lastra, taglio e zoom |
| `make -C msx core-check` | la sonda sullo Z80 |
| `make -C msx draw-check` | la sonda del disegno sul V9968 |
| `make -C msx profile` | dove va il tempo sullo Z80; `KIND` sceglie i passi |
