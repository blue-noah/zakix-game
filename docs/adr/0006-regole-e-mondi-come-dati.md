# 6. Regole e mondi come dati

## Stato

Accettata. 1° gennaio 2027.

## Contesto

I numeri cambieranno spesso, e i mondi cresceranno.

## Decisione

- `Rules` contiene ogni numero di `docs/gioco.md`; `Rules::default()` è il gioco, e `Game::new` rifiuta quelle incoerenti.
- Un `World` è una riga di dati: lati, tavolozza, velocità della lama secondo l'angolo, ciclo di attesa e scatto, pareti o no, deviazione al rientro, timbro.
- Il core non conosce nomi, colori o suoni: sono nella scena e nell'audio, con lo stesso indice.

## Conseguenze

- Un mondo che si esprime con i parametri esistenti è una riga. Uno che chiede un meccanismo nuovo passa da un ADR.
- Cambiare un valore di default cambia l'impronta di riferimento.
