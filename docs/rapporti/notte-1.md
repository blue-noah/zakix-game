# Rapporto della prima notte

Chiuso il 2 gennaio 2027. **Tappe 0–11 fatte**: il gioco c'è, sul Mac e nel browser, con i suoni.

```sh
make play     # sul Mac, edizione completa
make serve    # nel browser, edizione gratuita: http://127.0.0.1:8080/play/
```

Si taglia trascinando, o con le frecce e lo spazio. `1` `2` `3` scelgono il modo sul Mac, i pulsanti nel browser; `P` ferma, `R` ricomincia, `M` toglie il suono, `F` passa a tutto schermo sul Mac.

| Telefono, WebKit | Scrivania, Chromium |
| --- | --- |
| ![Il gioco su un telefono](notte-1-telefono.png) | ![Il gioco su una scrivania](notte-1-scrivania.png) |

## Le misure

| Che cosa | Misura | Obiettivo |
| --- | --- | --- |
| Versione web, in brotli | 63 KB | 150 KB |
| Copertura; mutanti vivi in core e scena | 100%; 0 | 100%; 0 |
| A1200 di serie, core: medio; peggiore senza taglio; con il taglio | 0,32; 1,6; 11,2 ms | 2; 4; 20 ms |
| A1200 di serie, zoom: quadro peggiore | 17,5 ms | 20 ms |
| Z80, core: medio; peggiore senza taglio; con il taglio | **9,3; 56; 305 ms** | 4; 8; 50 ms |
| MSX, zoom: quadro intero; solo contorno | **35,6**; 7,0 ms | 16,7 ms |

Amiga e MSX sono emulati. Il dettaglio è nell'ADR 0011.

![Lo zoom a metà, su MSX e su Amiga](notte-1-sonde.png)

## Che cosa manca o non va

- **Il bilanciamento è sbagliato: conviene non rischiare.** Su 1 000 partite per carattere, edizione completa, il pilota temerario fa 1 246 punti, il prudente 3 475, il medio 3 584. E nessuna partita finisce per il tempo.
- **Lo Z80 è troppo lento**, pur partendo da 26 ms di media e 1,13 s per il taglio. Il disegno regge solo animando il contorno.
- **Nessuno ha giocato a mano e nessuno ha ascoltato i suoni.** Nel browser giocano le prove; la finestra del Mac è rimasta aperta pochi secondi. Dei suoni ho misurato picchi, durata e note: `make sounds` ne fa un file.
- Non provati: il gamepad nel browser, un telefono vero, Safari vero, Geo3D, un Amiga o un MSX veri.
- Sul Mac il gamepad manca: servirebbe una dipendenza fuori dagli ADR.
- Nella sfida del giorno si salvano cinque risultati per tabella, ma se ne vede solo il migliore.

## Le scelte fatte

- **Core.** La taglia dell'arena stima il cerchio inscritto in un altro modo: quello dell'ADR 0003 la rimpiccioliva troppo. Nel Vuoto l'inquilino rientra con almeno 15° dal bordo: prima, vicino a un angolo, usciva anche 9 volte di fila. Nell'Erba lo scatto non supera la velocità massima.
- **Edizioni.** Quella completa è la feature `full`; i controlli provano tutte e due. La versione web con `full` non si compila.
- **Disegno.** 16 colori per quadro con una tavolozza che cambia, uguale per tutte le macchine (ADR 0015). Rispetto al mockup manca la lastra vecchia sul fondo, e i ciuffi d'erba stanno sotto l'inquilino.
- **Browser e Mac** condividono `zakix_play`: tempo, comandi, pausa, record (ADR 0016). La stessa partita dà gli stessi quadri nativa e in WebAssembly.
- **Suoni.** Uno per passo, il più importante. La nota del taglio sale fino all'obiettivo del mondo.
- **Repository.** Il primo commit, con la sola licenza, è andato dritto su `main`. La scansione dei segreti l'ho accesa io.

## Chiesto durante la notte

- **Geo3D** (`docs/studi/geo3d.md`): sì, risolve il disegno su MSX, non la lentezza del core. È emulato in due fork di openMSX e in blueMSX+, non in quello che usiamo.
- **Il sito** è online: https://zakix.keepcalm.fun, con il gioco annunciato come in arrivo. Le regole di `main` sono attive.

## Domande

Risposte del 2 gennaio 2027: sì alle prime tre. Il bilanciamento è cambiato, l'MSX è deciso nell'ADR 0017, e il gioco va sul sito dopo una prova su un telefono (`make phone`).

1. **Il bilanciamento.** Proposta: in Tensione la lama spezzata costa 5 secondi invece di chiudere la partita, e un mondo ne dà 5 invece di 15. Su 300 partite: prudente 3 273, medio 6 248, temerario 6 251.
2. **L'MSX.** Il taglio dura 0,3 s sullo Z80. Proposta: coprirlo con un'animazione a gioco fermo, contorno animato nello zoom, e Geo3D quando la cartuccia ce l'ha.
3. **La versione web sul sito.** Il gioco è pronto per `/play/`. Proposta: prima provarlo a mano su un telefono, poi pubblicarlo.
4. **Due passi che non posso fare io.** Aggiungere `zakix-game` e `zakix-site` all'app dei safe settings, e creare il token per la pubblicazione automatica del sito. Proposta: l'app subito, il token quando si pubblica il gioco.
