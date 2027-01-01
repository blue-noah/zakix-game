# 13. Un agente può giocare

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Dinoshark (0008) ha mostrato quanto serve: un agente prova le regole a migliaia di passi al secondo, senza schermo.

## Decisione

- `zakix_agent` parla JSON Lines su stdin e stdout: `reset`, `step`, `cut`, `observe`. Ogni risposta riporta `protocol`.
- L'osservazione è simbolica: vertici, inquilino, velocità, lama, tempo, punti, eventi.
- Un **pilota** incluso gioca da solo con tre caratteri: prudente, medio, temerario. Serve a bilanciare.

## Conseguenze

- Il bilanciamento si discute con numeri: durata, tagli, ZAKUN! per partita.
- Se il prudente fa più punti del temerario, il punteggio è sbagliato.
- Il pilota prova ogni taglio su una copia della partita, poi sbaglia come una persona: ritardo fino a 0,15 secondi, mira storta di circa 2 gradi. Confronta i caratteri fra loro, non predice una persona.
- Il JSON è scritto a mano, un oggetto piatto per riga: non serve una dipendenza.
