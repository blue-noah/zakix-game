# 17. MSX2++: il taglio a gioco fermo, e Geo3D quando c'è

## Stato

Accettata. 2 gennaio 2027. Precisa l'ADR 0005 per l'MSX2++.

## Contesto

Sullo Z80 il taglio dura fino a 305 ms e un quadro dello zoom con la lastra piena 35,6 ms; con il solo contorno, 7,0 ms (ADR 0011). Geo3D riempie i poligoni senza lo Z80, ma non tutte le cartucce V9968 ce l'hanno (`docs/studi/geo3d.md`).

## Decisione

- **Durante il conto di un taglio il gioco è fermo, e si vede un'animazione.** La disegna l'interruzione dello schermo, con sprite e tavolozza: non tocca la partita e non usa il motore dei comandi.
- Il tempo della partita si conta in passi: mentre è ferma non scorre. Dopo, si riprende dal passo seguente, senza recuperare quelli persi.
- **Lo zoom anima il contorno** e riempie la lastra alla fine.
- **Con Geo3D lo zoom è pieno.** Si usa la versione 1.0, e si riconosce all'avvio scrivendo un registro e rileggendolo.
- Cambia solo ciò che si vede: stesse regole e stessa impronta, con e senza Geo3D.

## Conseguenze

- Il taglio dura uguale per il giocatore, che non perde secondi; la partita vera dura qualche istante in più.
- Due strade per lo zoom da provare a ogni modifica della grafica.
- L'animazione non copre il rimbalzo, che arriva a 56 ms: è il prossimo tempo da abbassare.
- Non ancora provati: l'animazione durante il conto, e Geo3D, che chiede un altro openMSX. Si misurano all'inizio del port; se i numeri non reggono, questa decisione si sostituisce.
