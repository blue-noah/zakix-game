# Geo3D sul V9968: serve a Zakix?

1° gennaio 2027. Studio, non una decisione: quella sarà un ADR, con la seconda sonda (ADR 0011).

## Risposta

**Sì, per il disegno.** Geo3D riempie poligoni convessi senza lo Z80, che è quello che manca all'MSX. Basta la versione 1.0. **Non aiuta il core**, che resta il punto lento sullo Z80.

**È emulato**, ma non nell'openMSX che usiamo. L'emulazione non è ancora stata provata qui.

## Che cos'è

Un coprocessore nell'FPGA della cartuccia V9968, scritto da Alex Moncks (MIT) e incluso nel repository ufficiale di HRA!. Riceve vertici, facce e una matrice, e manda da solo i comandi al motore del VDP: un `LINE` per ogni riga da riempire. Porte 9Dh e 9Fh con il V9968 interno, 8Dh e 8Fh su cartuccia.

## Come ci sta Zakix

| Serve | Con Geo3D |
| --- | --- |
| Lastra fino a 24 lati | al più 11 quadrilateri convessi, con i vertici in comune: niente fessure |
| Zoom dopo il taglio | una matrice: 24 byte a quadro, i vertici restano nella sua memoria |
| Pezzi che cadono girando | una matrice e un'esecuzione per pezzo |
| Vista piatta | `F` = 256 e `TZ` = 4096: un'unità vale 1/16 di pixel, come nel core |
| Tinta piatta | normale a zero: il colore è quello di base, senza ombra |
| Lama e bordi | un quadrilatero sottile, oppure le linee |
| Inquilino | resta uno sprite di modo 3 (ADR 0005) |

Limiti: le coordinate sullo schermo sono pixel interi, troncati verso il centro; mentre lavora, lo Z80 non può usare i comandi del VDP; solo facce convesse di quattro lati.

## Quanto costa un quadro

Lastra di 24 lati, raggio 100: 199 righe, 31 255 pixel, SCREEN 5, V9968 in modo veloce (`HS`).

| Lavoro | Tempo | Da dove viene |
| --- | --- | --- |
| Pulire la pagina, `HMMV` 256×212 | 1,3 ms | misurato, openMSX di buppu3 |
| Lastra dallo Z80, `LINE` per riga | 19,0 ms | misurato, con gli estremi delle righe **già calcolati** |
| Lastra dallo Z80, `HMMV` per riga | 17,5 ms | misurato, come sopra |
| Lastra con Geo3D | circa 3 ms | **calcolato**: 7 cicli a 85,9 MHz per pixel (simulazione del circuito, dell'autore) fanno 2,5 ms, più l'avvio delle righe |

Un quadro dura 16,7 ms. Dallo Z80 la lastra da sola non ci sta, e manca ancora il calcolo dei bordi; con Geo3D restano più di 10 ms.

## Dove è emulato

| Emulatore | Geo3D | Note |
| --- | --- | --- |
| openMSX di buppu3, quello che usiamo | no | |
| openMSX di alexmoncks, ramo `geo3d-v2.0` | 2.0 | derivato da quello di buppu3; estensioni `geo3d` e `geo3d88` |
| `manymids/msx_-future` | 2.0 | openMSX più recente, con Windows |
| blueMSX+ | sì | per Windows; conta anche i cicli di Geo3D |

Nei due openMSX **il calcolo di Geo3D dura zero**: si vede solo il tempo del VDP. Le misure saranno quindi un po' ottimiste.

## Rischi

- L'autore scrive che la 2.0 non è mai girata su una cartuccia. Per noi la 1.0 basta: 255 vertici e 255 facce.
- Chi ha un V9968 con un firmware vecchio non ha Geo3D. Il registro di versione risponde FFh sia sulla 1.0 sia quando manca: per riconoscerlo si scrive `NVERT` e lo si rilegge.
- Né noi né i nostri giochi abbiamo mai toccato un V9968 vero.

## Proposta

1. Usare Geo3D 1.0 quando c'è. Se manca, le strisce dell'ADR 0005, con il contorno animato e il riempimento alla fine.
2. Nella seconda sonda compilare l'openMSX di alexmoncks, fissato al commit `67811936`, e misurare le due strade sulla stessa lastra.
3. Se i numeri reggono, un ADR che aggiorna la riga MSX2++ dello 0005.

## Fonti

- [Manuale del V9968](https://github.com/hra1129/V9968_Cartridge), capitolo 9.
- [Geo3D 2.0, note dell'autore](https://github.com/alexmoncks/V9968_Cartridge/blob/main/geo3d/docs/geo3d_v2.md)
- [openMSX con Geo3D](https://github.com/alexmoncks/openMSX/tree/geo3d-v2.0)
- [msx_-future](https://github.com/manymids/msx_-future)
