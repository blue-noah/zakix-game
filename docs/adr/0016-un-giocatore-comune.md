# 16. Un solo giocatore per browser e Mac

## Stato

Accettata. 2 gennaio 2027.

## Contesto

Browser e Mac hanno gli stessi comandi, la stessa pausa e gli stessi record. Scritti due volte, finiscono per essere diversi.

## Decisione

- `zakix_play` riceve dita, pulsanti e microsecondi, e scrive la lista di disegno. Dentro ci sono l'orologio a 60 passi, il mirino, la pausa, i modi e i record (ADR 0014).
- I due programmi portano solo gli eventi del sistema, uno schermo e un posto dove salvare.
- Un quadro lungo quasi un passo ne vale uno: a 60 Hz ogni quadro ne mostra uno, senza scatti.
- Un comando a partita ferma la fa solo riprendere; con il cursore, il primo tocco lo fa solo vedere. Nessuno taglia senza aver visto dove.

## Conseguenze

- Si prova tutto senza finestre, con la copertura del 100%.
- I programmi del browser e del Mac restano fuori dalla copertura: il primo lo provano Chromium e WebKit.
