# 15. Sedici colori per quadro, e lettere già tagliate

## Stato

Accettata. 2 gennaio 2027.

## Contesto

La lista di disegno (0005) ha un indice di colore, ma non dice quanti colori né chi li sceglie. Le scritte servono uguali su ogni macchina, e ZAKUN! si taglia in due: una maschera non è fra le primitive.

## Decisione

- **Sedici colori, con un ruolo fisso** (lastra, bordo, pezzo che cade, inquilino…). Che colore sia ogni ruolo lo dice la tavolozza del quadro, calcolata dalla scena. Il pezzo che si perde nel buio e la lastra che cambia tinta sono colori che cambiano, non trasparenze.
- **Cade un pezzo alla volta:** quello nuovo prende il posto del vecchio.
- **Coordinate dello schermo in sedicesimi di punto**, in 16 bit: fino a 2 000 punti per lato. Oltre, chi disegna ingrandisce.
- **Le lettere sono dati generati** da Lilita One con `scripts/glyphs.py`: contorni già ridotti a segmenti, per chi riempie un tracciato, e triangoli, per la GPU. I bordi e le due metà di ZAKUN! sono lettere come le altre.
- **La scena ha un'impronta**, come la partita: se cambia, si guardano le istantanee di `make snapshot` e la si aggiorna nello stesso commit.

## Conseguenze

- Su Amiga e MSX la tavolozza va così com'è nei registri dei colori.
- Le tabelle delle lettere occupano circa 27 KB: su MSX ne servirà una scelta, o lettere a bitmap.
- Una lista ha posto per 400 forme e 384 vertici. In tutte le partite di prova resta sotto i tre quarti.
