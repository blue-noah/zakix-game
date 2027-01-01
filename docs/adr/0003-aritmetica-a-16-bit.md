# 3. Coordinate a 16 bit e arena riscalata

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Lo Z80 non moltiplica. E ogni taglio rimpicciolisce l'arena: con coordinate fisse, dopo trenta tagli non resterebbe precisione.

## Decisione

- **Coordinate `i16` in sedicesimi, fino a ±1 023.** La differenza di due coordinate sta in un `i16`; la somma di due prodotti di differenze è al più 2 × 32 736² = 2 143 291 392 e sta in un `i32`, per poco.
- **Direzioni `i16` con 14 bit dopo la virgola.** Ogni rimbalzo arrotonda: dopo, la direzione si normalizza. Senza, la lunghezza deriva già dopo pochi rimbalzi.
- **Dopo ogni taglio l'arena si riscala** per riempire di nuovo l'intervallo. Lo zoom accumulato si tiene a parte, come log₂ in 1/256; le potenze z^0,25 e z^0,1 vengono da una tabella.
- **L'incontro di un lato con la lama** è `a + (b − a)·u/(u − v)`. Il prodotto non sta in un `i32`: di `u` e `v` conta solo il rapporto, quindi si riducono entrambi a 15 bit. Niente `i64`.
- **Fra un rimbalzo e l'altro non si guardano le pareti.** La velocità di un passo è intera, quindi la distanza da ogni lato cambia sempre della stessa quantità: dopo un rimbalzo, un taglio o un cambio di velocità si conta per quanti passi nessuna parete è raggiungibile, e fino ad allora basta spostarsi. Un test confronta a ogni passo il risultato con chi le guarda sempre. Prima si sommava la variazione di ogni distanza a ogni passo: sullo Z80 il passo senza eventi costava il doppio (7,2 ms contro 3,6, 1° gennaio 2027).
- **Il raggio del cerchio inscritto** non si cerca: `area / perimetro` non lo supera mai, e basta per non far incastrare l'inquilino.
- **Per la taglia** quel valore è troppo basso: in un quadrato è la metà del raggio vero, e la taglia sarebbe sempre più piccola di quella del mockup. Si usa il minore fra metà della larghezza minima e `2 · area / perimetro`, che in triangoli, rettangoli e poligoni regolari è il raggio esatto. Costa un giro intorno al poligono.
- Al massimo 24 lati: il Vuoto parte da 16, e un taglio ne aggiunge al più uno. Un taglio che supererebbe il limite si rifiuta.

## Conseguenze

- Su 4 000 arene nate da tagli a caso, la taglia è al più 1,13 volte quella esatta e mai più piccola (test `geometry.rs`).
- I test girano in debug, dove un overflow si ferma: in release passerebbe in silenzio.
- I vertici nuovi si arrotondano a 1/16: i due pezzi rifanno l'intero a meno di quell'errore, e i test lo ammettono.
