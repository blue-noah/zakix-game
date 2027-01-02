# Rapporto della prima notte

Aggiornato alla **tappa 10**, 2 gennaio 2027.

## Che cosa c'è

Il repository, i controlli, la CI e le regole nel core: geometria, lama, inquilino, punti, i tre modi, i quattro mondi, il cursore, le due edizioni, l'agente, il pilota, la scena e **il gioco nel browser**, edizione gratuita. Si prova con `make serve`, poi http://127.0.0.1:8080/play/. Sul Mac `make play` apre l'edizione completa.

## Le misure

| Che cosa | Misura | Obiettivo |
| --- | --- | --- |
| A1200 di serie: passo medio | 0,32 ms | 2 ms |
| A1200 di serie: peggiore senza taglio | 1,6 ms | 4 ms |
| A1200 di serie: peggiore con il taglio | 11,2 ms | 20 ms |
| Z80: passo medio | **9,3 ms** | 4 ms |
| Z80: peggiore senza taglio | **56 ms** | 8 ms |
| Z80: peggiore con il taglio | **305 ms** | 50 ms |
| Versione web, in brotli, con i suoni | 63 KB | 150 KB |

**Lo Z80 non ci arriva**, pur partendo da 26 ms di media e 1,13 s per il taglio. L'impronta è quella giusta. Dove va il tempo è nell'ADR 0011.

## Il bilanciamento

1 000 partite di Tensione per carattere, edizione completa, `make pilot`, 1° gennaio 2027.

| Carattere | Durata | Tagli | Punti | Punti, mediana | ZAKUN! | Mondi | Lama spezzata |
| --- | --- | --- | --- | --- | --- | --- | --- |
| prudente | 99 s | 105 | 3 475 | 3 227 | 2,4 | 7,5 | 100% |
| medio | 53 s | 55 | 3 584 | 3 668 | 5,2 | 6,0 | 100% |
| temerario | 10 s | 10 | 1 246 | 1 005 | 5,8 | 1,3 | 100% |

**Il temerario non vince: fa un terzo dei punti del prudente.** E nessuna partita finisce per il tempo, perché 15 secondi a mondo bastano sempre.

Alzare il premio del coraggio non basta: con ×6 il temerario arriva a 2 158 contro 4 017. Il problema è che la lama spezzata chiude la partita. Prove su una copia, 300 partite per carattere:

| Lama spezzata | Secondi per mondo | Prudente | Medio | Temerario |
| --- | --- | --- | --- | --- |
| fine partita | 15 (oggi) | 3 421 | 3 668 | 1 248 |
| −10 secondi | 5 | 3 157 | 5 580 | 4 312 |
| **−5 secondi** | **5** | **3 273** | **6 248** | **6 251** |
| −3 secondi | 5 | 3 329 | 6 686 | 7 660 |

## Geo3D sul V9968

Lo studio chiesto durante la notte è in `docs/studi/geo3d.md`. In breve: risolve il **disegno** su MSX, non la lentezza del core. È emulato in due fork di openMSX e in blueMSX+, non in quello che usiamo. Qui non l'ho ancora fatto girare.

## Le scelte fatte

- Il primo commit, con la sola licenza, è andato dritto su `main`: una PR ha bisogno di un ramo da cui partire.
- La taglia dell'arena usa una stima del cerchio inscritto diversa da quella dell'ADR 0003, che la rimpiccioliva troppo. L'ADR è aggiornato, con la misura.
- Legno è arrivato con la tappa 2 invece che con la 5: la partita di riferimento breve passa al secondo mondo, e aggiungerlo dopo ne avrebbe cambiato l'impronta.
- Il core in WebAssembly si prova con WASI e Node: le stesse prove del Mac, senza una riga di `unsafe`.
- La scansione dei segreti su GitHub l'ho accesa io: è gratuita sui repository pubblici.
- L'edizione completa è la feature `full` di `zakix_core`. I controlli provano tutte e due le edizioni.
- Nel Vuoto, vicino a un angolo, l'inquilino usciva e rientrava anche 9 volte di fila. Ora rientra sempre con almeno 15° dal bordo, e non succede più di due volte.
- Nell'Erba nemmeno lo scatto supera la velocità massima di 5 S al secondo.
- Il cursore ricontrolla il taglio a ogni passo mentre si inclina: sullo Z80 non è misurato, e con questi tempi sarà da alleggerire.
- La scena ha 16 colori per quadro, con una tavolozza che cambia: la stessa regola vale per il Mac e per l'MSX (ADR 0015).
- Non c'è la lastra vecchia sul fondo, che nel mockup c'era: restano il buio e il pezzo che cade.
- I ciuffi d'erba stanno tutti sotto l'inquilino: nel mockup alcuni lo coprivano.
- Nella sfida del giorno i cinque risultati per tabella si salvano, ma nella scheda si vede solo il migliore.
- Sul Mac il gamepad non c'è: servirebbe una dipendenza fuori dagli ADR. `F` passa a tutto schermo.
- La finestra del Mac si è aperta e ha disegnato per 5 secondi (11% di una CPU, 92 MB, MacBook, 2 gennaio 2027), e un quadro della GPU è stato guardato. Nessuno ci ha ancora giocato a mano.
- La stessa partita dà gli stessi quadri nativa e in WebAssembly: `crates/zakix_play/tests/picture.rs`.
- I suoni nascono in `zakix_scene::Cue`, uno per passo: il più importante. La nota di un taglio sale con lo zoom del mondo, su una scala pentatonica. `M` o il pulsante li spegne.
- **I suoni non li ha ascoltati nessuno**: ne ho misurato picchi, durata, attacchi e altezza delle note. `make sounds` ne fa un file da sentire.
- Il gamepad nel browser è scritto ma non provato: qui non ce n'è uno.

## Domande

1. Nessuna sulle regole di `main`: sono attive, chieste durante la notte. Resta da aggiungere l'app dei safe settings ai due repository nuovi, `zakix-game` e `zakix-site`.
2. L'MSX: il taglio dura 0,3 s sullo Z80. Proposta: coprirlo con un'animazione di un terzo di secondo in cui il gioco è fermo, e accettare Geo3D per il disegno quando la cartuccia ce l'ha.
3. Il bilanciamento: oggi conviene non rischiare. Proposta: in Tensione la lama spezzata costa 5 secondi invece di chiudere la partita, e un mondo ne dà 5 invece di 15. Non l'ho applicata.
