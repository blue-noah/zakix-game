# 12. Il gioco e il sito in due repository

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Come per Dinoshark (0025, 0081).

## Decisione

- `zakix-game` costruisce il gioco. La versione web, gratuita, va su un Worker che serve `zakix.keepcalm.fun/play/`.
- `zakix-site`, open source (ADR 0008), tiene la radice: pagine, statistiche, e i giocatori di Amiga e MSX con le edizioni gratuite.
- Il contratto fra i due: l'indirizzo `/play/`, e file con nome e SHA-256.
- Il Worker del gioco si chiama `zakix` e ha solo le route di `/play/`: dominio, record DNS e certificato sono del sito. La CI pubblica i file che ha appena provato, e solo se il repository ha il token.
- I percorsi della versione web sono relativi: la stessa build funziona ovunque.

## Conseguenze

- Una versione nuova per Amiga o MSX arriva sul sito in due passi.
- Dominio, Worker, token e prima pubblicazione li fa il proprietario.
