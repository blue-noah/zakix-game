# Piano: la prima notte

**Traguardo.** Al mattino: il core completo con quattro mondi, la versione web e quella per Mac giocabili, e le misure del core su A1200 e Z80. Se il tempo non basta, l'ordine delle tappe è l'ordine di importanza.

## Prima di cominciare

1. Leggi `CLAUDE.md`, `docs/gioco.md`, `docs/architettura.md` e tutti gli ADR.
2. Trova le copie locali di `HiraHira` e `dinoshark-game`; se non ci sono, clonale accanto. **Sola lettura.**
3. Apri `docs/riferimento/mockup.html` e giocaci, anche con il cursore A: è il riferimento della sensazione.
4. Controlla gli strumenti: `cargo`, `cargo-llvm-cov`, `cargo-mutants`, `cargo-deny`, `podman` o `docker`, `copperline`, e in `~/.cache/hirahira` `llvm-m68k`, `rust-z80` e `openmsx-v9968`.

## Che cosa puoi fare da solo

- Creare `blue-noah/zakix-game`, **pubblico, con tutti i diritti riservati** (ADR 0008), e lavorarci. `LICENSE` c'è dal primo commit: rami, PR, squash su `main` con `ci-ok` verde.
- Scegliere tutto ciò che questi documenti non dicono, se si può cambiare dopo. Scrivilo nel rapporto.
- Correggere questi documenti se il codice dimostra che sbagliano, nella stessa PR e con il motivo.

## Che cosa non devi fare

- Pubblicare: nessun deploy, DNS, Worker, token, release, tag o pagina pubblica.
- Creare `zakix-site`, o toccare `HiraHira`, `dinoshark-game`, `dinoshark-site` e le cartelle in `~/.cache/hirahira`.
- Caricare l'edizione completa da qualche parte, artefatti della CI compresi.
- Comprare qualcosa, aprire account.
- Aggiungere dipendenze oltre quelle degli ADR.
- Abbassare una soglia di qualità, escludere un file dalla copertura o saltare un test per far passare la CI.

**Se ti blocchi:** dopo 45 minuti sullo stesso ostacolo, scrivi nel rapporto che cosa hai provato e passa alla tappa successiva che non ne dipende.

## Tappe

Ogni tappa è una PR. È finita quando i suoi controlli passano.

### 0. Il repository
Workspace, `rust-toolchain.toml` (1.101.0), `rustfmt`, `clippy`, `deny`, `LICENSE`, `CREDITS.md`, `README.md`, `Makefile`, CI con `ci-ok`, questi documenti.
- [ ] `make check` passa in locale e in CI.
- [ ] La CI sceglie i lavori secondo i file cambiati; su macOS compila soltanto.

### 1. La geometria
Punti, direzioni, poligono convesso, taglio, rimbalzo, riscalatura (ADR 0003).
- [ ] Le proprietà e i casi limite dell'ADR 0007, in debug, su almeno 2 000 tagli con seme.
- [ ] 10 000 rimbalzi: la direzione resta lunga 1 entro 3 parti su 16 384.
- [ ] Nessun `i64` in un passo. Mutanti: zero vivi.

### 2. La partita
Lama, inquilino, eventi, zoom, `Rules`, Carta, punti e coraggio, i tre modi, impronta.
- [ ] 10 semi per 20 000 passi: l'inquilino non esce, le somme coincidono.
- [ ] L'impronta della partita di riferimento è fissata in un test.
- [ ] Lo stesso test passa su `wasm32`.

### 3. La sonda sull'Amiga
Da `dinoshark-game/amiga/probe` e `rt`.
- [ ] Stessa impronta su 68030 e A1200 di serie.
- [ ] Passo medio, peggiore senza taglio, peggiore con il taglio: nell'ADR 0011.

### 4. La sonda sullo Z80
Da `dinoshark-game/msx`, `core-check`.
- [ ] Stessa impronta in openMSX.
- [ ] Gli stessi tre tempi. Se il passo medio supera 4 ms, ottimizza **senza cambiare l'impronta**; al più due ore, poi scrivi dove va il tempo.

### 5. Cursore e mondi
Il cursore A nel core; Legno, Erba, Vuoto; la sfida del giorno; le due edizioni.
- [ ] Il cursore produce sempre un taglio valido o nessuno, su ogni arena incontrata in 20 000 passi.
- [ ] Il verso non cambia girando un angolo.
- [ ] L'edizione gratuita non contiene Erba e Vuoto (test).
- [ ] L'impronta breve non è cambiata; quella lunga è fissata. Le sonde si rilanciano.

### 6. L'agente e il bilanciamento
`zakix_agent` e il pilota (ADR 0013).
- [ ] 1 000 partite di Tensione per carattere: durata, tagli, punti, ZAKUN! per partita, in una tabella nel rapporto.
- [ ] Il temerario batte il prudente in punti medi. Se no, **proponi** i numeri nuovi, non applicarli.

### 7. La scena
`zakix_scene`: lista di disegno, zoom, pezzi che cadono, inquilino con le sue espressioni, ZAKUN!, testi.
- [ ] Nessuna primitiva fuori dall'ADR 0005, e un limite noto di primitive per quadro.
- [ ] ZAKUN! sta sotto lama e inquilino (test sull'ordine).
- [ ] `snapshot` salva in PNG una partita per mondo. Guardale: l'inquilino si legge? il bordo è netto?

### 8. Il browser
`zakix_web` con Canvas 2D, pagina minima, tocco, mouse, tastiera, gamepad, record in `localStorage`.
- [ ] Playwright come nell'ADR 0007, con schermate.
- [ ] Peso in brotli misurato; sotto 150 KB, o il motivo.
- [ ] Solo edizione gratuita. Va in pausa quando la pagina si nasconde.

### 9. Il Mac
`zakix_native` con `winit`, `wgpu` e `cpal`.
- [ ] `make play` apre il gioco, edizione completa.
- [ ] Stessa lista di disegno del browser, a parità di partita.

### 10. Il suono
- [ ] Gli eventi di `docs/gioco.md`, su web e Mac, con un timbro per mondo. Un esempio li salva in WAV.
- [ ] Il tasto del suono funziona e si ricorda.

### 11. La sonda del disegno (solo se resta tempo)
La seconda sonda dell'ADR 0011, prima su MSX2++ e poi su Amiga.
- [ ] Tempi di linea, riempimento e quadro più lento dello zoom, con una schermata.

## Il rapporto

`docs/rapporti/notte-1.md`, aggiornato a ogni tappa, non solo alla fine. Una pagina:

1. **Che cosa c'è**, e come si prova in un minuto: due comandi.
2. **Le misure**, in una tabella, accanto agli obiettivi.
3. **Che cosa manca o non funziona**, senza abbellire. Che cosa non hai provato.
4. **Le scelte che hai fatto** da solo, una riga ciascuna.
5. **Le domande**, al più cinque, ognuna con la tua proposta.

Con due schermate del browser, una da telefono e una da desktop.
