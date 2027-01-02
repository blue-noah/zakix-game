# 11. Le macchine retro: prima le sonde, poi i port

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Né HiraHira né Dinoshark disegnano poligoni: copiano immagini pronte. Per Zakix linee, riempimenti e zoom sono tutto da misurare.

## Decisione

- Macchine, strumenti e degrado: `docs/architettura.md`, punti 7 e 8.
- **Prima sonda, il core:** la partita di riferimento, con impronta e tempi.
- **Seconda sonda, il disegno:** una lastra di sei lati, un taglio e lo zoom, con i tempi di linea, riempimento e quadro più lento.
- I port cominciano dopo aver letto le misure.

| Obiettivo | Z80 a 3,58 MHz | A1200 di serie |
| --- | --- | --- |
| Passo medio | 4 ms | 2 ms |
| Passo senza taglio, il peggiore | 8 ms | 4 ms |
| Passo con il taglio | 50 ms, coperto dall'animazione | 20 ms |

## Misure

Partita di riferimento, 1 200 passi, 1° gennaio 2027. Il passo «con il taglio» è il peggiore fra quello in cui la lama parte e quello in cui arriva.

| Macchina | Impronta | Medio | Peggiore senza taglio | Peggiore con il taglio |
| --- | --- | --- | --- | --- |
| A1200 di serie, 68EC020 a 14 MHz, 2 MB Chip, Copperline 1.5.0 | uguale | 0,32 ms | 1,6 ms | 11,2 ms |
| A1200 con 68030 a 50 MHz e 4 MB Fast, Copperline 1.5.0 | uguale | 0,06 ms | 0,29 ms | 2,0 ms |
| Z80 a 3,58 MHz, openMSX di buppu3 | uguale | **9,3 ms** | **56 ms** | **305 ms** |

Sull'Amiga i tempi vengono dal timer B del CIA-B, con gli interrupt spenti. Su un Amiga vero non è stato provato niente.

**Lo Z80 non arriva agli obiettivi.** La prima misura era 26,3 ms di media e 1 129 ms per il taglio peggiore. Con l'impronta invariata sono serviti: una moltiplicazione in assembly (`msx/probe/src/multiply.s`), radice e divisione a 16 bit, e il conto dei passi liberi (ADR 0003). La radice e la divisione bit per bit costano qualcosa all'Amiga, che resta dentro i suoi obiettivi.

Dove va il tempo che resta, con `make -C msx profile`:

- **Il taglio:** un quinto nelle moltiplicazioni, il 13% nelle divisioni, il 9% nelle radici, l'8% nella larghezza minima. Il resto è sparso.
- **Il rimbalzo:** metà nelle distanze dalle pareti, che si rifanno due volte.
- **Nella media** pesano il lancio e il taglio: la partita di riferimento ne fa uno ogni 40 passi.

Strade non provate: le tabelle dei quadrati per le moltiplicazioni, e dividere il taglio su più passi, che però cambierebbe una regola.

### Il disegno

2 gennaio 2027, `make -C msx draw-check` e `make -C amiga draw draw-stock`. La stessa lastra di sei lati, alta 192 righe; lo zoom dura 16 quadri su due pagine, e ogni quadro ricomincia da una pagina pulita. Tempi con il motore grafico fermo alla fine.

| Lavoro | V9968, Z80 a 3,58 MHz | A1200 di serie | A1200 con 68030 |
| --- | --- | --- | --- |
| Pagina pulita | 1,5 ms | 9,2 ms, due bitplane | 8,8 ms |
| Bordi della lastra, dalla CPU | 11,6 ms | 2,1 ms | 0,7 ms |
| Riempimento | 18,1 ms | 5,5 ms | 5,8 ms |
| Contorno, sei linee | 3,6 ms | 0,9 ms | 1,1 ms |
| Lama, una linea | 0,6 ms | 0,3 ms | 0,4 ms |
| Zoom, quadro intero, il peggiore | **35,6 ms** | **17,5 ms** | 16,3 ms |
| Zoom, solo contorno, il peggiore | 7,0 ms | 10,5 ms | 10,3 ms |

- **MSX:** lo zoom intero va a 20 quadri al secondo; con il solo contorno, a 60. Vale quindi ciò che dice l'ADR 0005: si anima il contorno e si riempie alla fine. Il V9968 è emulato, nel suo modo veloce.
- **Le pendenze dei lati non cambiano nello zoom**, che ingrandisce senza deformare. Calcolarle una volta per taglio costa 13,5 ms, e porta il quadro peggiore da 46,6 a 35,6 ms.
- **Amiga di serie:** il quadro intero sta nei 20 ms del PAL, ma ne avanzano 2,5 per il core, l'inquilino e tutto il resto. Metà del tempo va a pulire la pagina: pulire solo la parte sporca è la prima cosa da provare.
- Non misurati: l'ombra, le scritte, il pezzo che cade e lo sprite dell'inquilino. Geo3D nemmeno (`docs/studi/geo3d.md`).

## Conseguenze

- Sono obiettivi, non soglie: se non si raggiungono si scrive la misura e si propone, non si cambia una regola di gioco da soli.
- Il V9968 è raro e nessuno dei due giochi è mai stato provato su uno vero: prima di vendere la cartuccia va fatto.
