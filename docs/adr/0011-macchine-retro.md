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

## Conseguenze

- Sono obiettivi, non soglie: se non si raggiungono si scrive la misura e si propone, non si cambia una regola di gioco da soli.
- Il V9968 è raro e nessuno dei due giochi è mai stato provato su uno vero: prima di vendere la cartuccia va fatto.
