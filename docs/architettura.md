# Le regole di architettura

Vengono da HiraHira (**H**) e Dinoshark (**D**), lette dai loro ADR e dal codice il 1° gennaio 2027. Fra parentesi la decisione d'origine. Le differenze di Zakix sono in fondo.

## 1. Strati

- Le dipendenze puntano verso il core (H2, D2). Il core non sa che esistono schermi, orologi o file.
- Una regola nuova nasce nel core con i suoi test; gli adapter restano sottili (H2, D2).
- Tipi dedicati invece di numeri nudi, funzioni piccole, nessuno stato globale, nessun `panic` nel core (H2).
- Un trait esiste solo dove le implementazioni sono più di una (D2).
- Un crate nasce quando serve (H2).

## 2. Determinismo

- 60 passi al secondo. `step(comando) -> eventi`; lo stato si legge, non si tocca (H3, D3).
- Il caso viene da uno xorshift a 32 bit con seme, scritto da noi (H3).
- Una partita registrata è un test, la riproduzione di un difetto e la prova di un port (H3, D3).
- L'impronta è FNV-1a a 32 bit, valori in little-endian (H25, D26). Un'impronta diversa è sempre un errore finché non si dimostra il contrario (D27).
- A 50 Hz: 6 passi ogni 5 quadri. Si disegna il momento esatto del quadro, interpolando (D68).

## 3. Codice portabile

- `no_std`, senza allocazioni, senza virgola mobile, imposto con `#![deny(clippy::float_arithmetic)]` (H3, H25).
- Niente `i128` e `f16`; `i64` solo dove serve davvero, mai nelle divisioni di un passo (H25).
- **Il core non rifà ciò che non può cambiare** (D76): si ricorda, si tabella, si divide una volta sola.
- I movimenti e le fasi delle animazioni stanno in un crate condiviso, interi (H25). HiraHira li ha scritti due volte: qui no.
- Cicli semplici dove si passa per decine di elementi: il compilatore per il 68020 traduce male gli iteratori concatenati (D83).
- Un ciclo che un mutante potrebbe rendere infinito ha un limite esplicito (H5).

## 4. Regole come dati

- Ogni numero di gioco sta in `Rules`, validata da `Game::new` (H4). La difficoltà e le prove sono valori diversi, non codice diverso.
- I contenuti sono dati, e un test li carica tutti (D5).

## 5. Qualità

- `rustfmt`, `clippy` pedantic, zero avvisi; `unsafe` vietato nel workspace (H5).
- Copertura 100% di righe, regioni e funzioni, misurata con `cargo-llvm-cov` (H5, D6). Esclusi solo `main.rs` e il file che parla con la GPU, tenuto sottile.
- `cargo-mutants`: nessun mutante vivo nel core a ogni PR, in quattro parti; gli adapter una volta a settimana (H5, D6).
- Un test di architettura legge il `Cargo.toml` del core e ammette solo dipendenze note (D6). Qui: nessuna.
- `cargo deny` per licenze, avvisi e provenienza (H6, D6).
- Il disegno si controlla con un esempio `snapshot` che gioca da solo e salva PNG, senza finestra (H5).
- La CI fa girare solo ciò che è cambiato; `main` chiede un solo controllo, `ci-ok` (H5).

## 6. Dipendenze e licenza

- Tutti i diritti riservati, crate non pubblicati (H6, D58).
- Il gioco nativo usa solo `wgpu`, `winit` e `cpal` (H6). Il resto lo scriviamo noi.
- Solo licenze permissive. Un font OFL entra come dati generati nel codice, con la licenza accanto (H6, H21).
- Ciò che viene da altri sta in `CREDITS.md` (D7).

## 7. Amiga

- Crate fuori dal workspace, nightly fissata, il nostro `llc` corretto, GNU ld e vlink in container, Copperline (H24, D26).
- Riferimento: A1200 con 68030 e almeno 4 MB di Fast. Minimo: A1200 di serie. **Si degrada solo l'abbellimento**, mai regole, urti e velocità; decide il programma all'avvio (D45).
- Ogni quadro si prepara tutto e si mostra tutto insieme (D72). I lavori pesanti vanno a turno (D83).
- Ogni PR che tocca la grafica si misura su tutte e due le macchine (D45).

## 8. MSX2++

- Solo V9968, interno (98h) o su cartuccia (88h); altrimenti un messaggio e ci si ferma (H38, D76).
- rust-z80 fissato a una release: se ne accetta una nuova solo se ritrova l'impronta (H38, D76).
- Assembly solo nei punti caldi, chiamato in linea, non con `extern "C"` (D76).
- openMSX nel fork di buppu3, con C-BIOS: nessuna ROM di un MSX vero nel repository (H38).

## 9. Web e pubblicazione

- Gioco e sito in due repository. Il gioco pubblica sotto `/play/`, il sito tiene la radice (D25).
- Worker di Cloudflare pubblicati con `cf`; il Worker del gioco serve solo file (D25, H54).
- Impronta nei nomi dei file, pagina ricontrollata a ogni avvio, Content-Security-Policy (D59, H55).
- Emulatori e dischi arrivano al sito già pronti, controllati con lo SHA-256 (D81).
- Statistiche anonime: pochi campi, niente cookie, niente con Do Not Track o Global Privacy Control (D67, H34).

## 10. Documenti

- Un ADR per decisione: stato, contesto, decisione, conseguenze, misure se ci sono.
- Si scrive anche ciò che **non** è stato provato.

## In che cosa Zakix è diverso

| | HiraHira e Dinoshark | Zakix | ADR |
| --- | --- | --- | --- |
| Disegno | immagini già pronte, o petali tassellati | poche primitive: poligoni convessi, linee, dischi | 0005 |
| Browser | wgpu con WebGPU, o Bevy | Canvas 2D, senza wgpu né winit | 0005 |
| Coordinate | celle, o virgola fissa a 32 bit | `i16`, arena riscalata a ogni taglio | 0003 |
| Licenze | tutto riservato | gioco riservato, sito open source | 0008 |
| Edizioni | una | gratuita e completa, separate alla compilazione | 0009 |
