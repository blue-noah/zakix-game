# Il gioco

I numeri vengono dal mockup giocabile, `docs/riferimento/mockup.html`. È un prototipo usa e getta, in virgola mobile: vale per la sensazione e per le regole, **non è codice da tradurre**. Dove questo documento e il mockup non vanno d'accordo, vale questo documento.

## In una frase

Taglia l'arena senza farti toccare la lama: quello che resta si ingrandisce, e si ricomincia, sempre più in fondo.

## Il giro di gioco

1. L'arena è un poligono convesso. Dentro rimbalza **l'inquilino**.
2. Il giocatore dà un **taglio**: un punto e una direzione. La lama parte dal bordo e attraversa l'arena.
3. Se l'inquilino tocca la lama mentre corre, la lama si spezza.
4. Se la lama arriva in fondo, il pezzo **senza** l'inquilino cade nel vuoto. L'altro si ingrandisce fino a riempire lo schermo.
5. A zoom ×10 il mondo è finito: arriva una lastra nuova, di un altro materiale.

## Misure

*Taglia* (S) dell'arena: il minore fra √area e 2,6 volte il raggio del cerchio inscritto. *Zoom* (z): la taglia all'inizio del mondo divisa per quella di adesso.

| Che cosa | Valore |
| --- | --- |
| Velocità dell'inquilino | 0,62 S al secondo × z^0,25 × 1,1 per ogni mondo finito; al più 5 S |
| Raggio dell'inquilino | 0,062 S × z^0,1; mai più di 0,45 volte il raggio del cerchio inscritto |
| Velocità della lama | 2,4 S al secondo |
| Taglio più corto ammesso | 0,13 S |
| Fine del mondo | z ≥ 10 |

L'esponente 0,25 è il cuore del bilanciamento. Con 1, dopo dieci tagli a metà, l'inquilino andrebbe 32 volte più veloce; con 0,25 va 2,4 volte.

## Punti

`punti = parte tagliata in percentuale × coraggio`, arrotondati. `coraggio = 1 + 2 × max(0, 1 − (distanza minima − raggio) / 0,3 S)`, fra 1 e 3; la distanza è quella fra la lama e l'inquilino durante tutta la corsa.

**ZAKUN!** Quando il coraggio supera 2,2 la parola esplode sullo schermo, tagliata in due come una lastra, con un colpo sordo. Sta **sotto** l'inquilino e la lama: nessun effetto può nascondere ciò che fa perdere.

## Modi

| Modo | Regola |
| --- | --- |
| **Tensione** | 60 secondi, +5 a ogni mondo. Lama toccata: taglio perso e 5 secondi in meno. Il tempo parte al primo taglio |
| **Sfida del giorno** | Tensione con il seme della data UTC. Uguale per tutti e per tutte le edizioni: usa solo Carta e Legno |
| **Flusso** | Senza tempo. Lama toccata: si perde solo il taglio |

Il tempo è una risorsa da spendere: rischiare deve rendere più di quanto costa. Con il pilota (`make pilot`, 1 000 partite per carattere, edizione completa, 2 gennaio 2027) il prudente fa 3 284 punti, il medio 6 248, il temerario 6 215; durano 93, 97 e 56 secondi.

Record sul dispositivo, per modo. Nella sfida del giorno la tabella è doppia: **puntatore** (dito o mouse) e **cursore** (joystick, tastiera, gamepad), perché con il puntatore si mira meglio. Chi usa entrambi nella stessa partita finisce in "puntatore".

## Mondi

Ogni mondo fa una domanda diversa. La regola sta nel materiale, perché la forma sparisce dopo due o tre tagli.

| # | Mondo | Forma | Regola | Domanda | Edizione |
| --- | --- | --- | --- | --- | --- |
| 1 | **Carta** | esagono | nessuna | impari | gratuita |
| 2 | **Legno** | quadrato | la lama va da 0,5 a 1,7 volte, secondo \|cos\| dell'angolo con le venature | in che direzione? | gratuita |
| 3 | **Erba** | pentagono | ciclo di 1,9 s: 1,1 s quasi fermo (×0,18), poi 0,8 s di scatto (×2). Trema negli ultimi 0,35 s di attesa | quando? | completa |
| 4 | **Vuoto** | cerchio di 16 lati | niente pareti: esce e rientra dal capo opposto della sua traiettoria, deviando di un angolo fra 15° e 40°, da una parte a caso; dall'altra, se resterebbe lungo il bordo. Due anelli dicono dove | dove? | completa |

Dopo l'ultimo si ricomincia dal primo, più in fretta. Metallo (la lama attira l'inquilino) e Acqua (la corrente lo trascina) vengono dopo: il mockup li ha già, il gioco no.

Nel Vuoto il mockup curva di continuo. Qui **devia solo quando rientra**: costa molto meno sullo Z80 e si legge meglio.

## Comandi

Tutti i dispositivi producono lo stesso comando: **punto e direzione**.

- **Dito o mouse:** si trascina e si lascia; la retta passa per i due punti. Meno di 22 punti di schermo: non è un taglio.
- **Cursore** (schema A): sta sul bordo. Sinistra e destra lo spostano, su e giù inclinano la mira, il pulsante taglia. Un pulsante solo.
  - La mira parte verso il centro: premere subito è sempre un taglio sensato. Inclinazione fino a 80° per parte; se uscirebbe dall'arena si ferma prima.
  - Il verso si decide quando si preme e **non cambia girando un angolo**.
  - Da 0,1 a 0,52 giri al secondo in 0,3 s; la mira ruota di 110° al secondo.
  - Dopo un taglio va nel punto del nuovo bordo più vicino a dov'era, e la mira torna al centro.
- **Amiga:** mouse e joystick, vale l'ultimo che si muove. **MSX:** joystick e tastiera; il mouse è un extra.

## L'inquilino

Ci abita, e tu gli stai tagliando casa. È il carattere del gioco: si ride, con un filo di colpa. **Non si fa mai male.**

- Palla scura, due occhi grandi, **un ciuffo solo**. Deve leggersi a 16 × 16 e su un'icona da 60 punti.
- Tranquillo: guarda dove va. Lama in corsa: la guarda, a bocca aperta. Lama vicina: si stringe. Taglio riuscito: si offende. Lama spezzata: se la ride.
- Un solo disegno in tutti i mondi; cambiano solo i colori dove serve contrasto (nel Vuoto è chiaro).

## Aspetto

- **Carta ritagliata:** tinte piatte, bordo chiaro, un'ombra netta. Niente neon, niente sfumature.
- **Vista dall'alto.** La profondità sta sotto: il pezzo tagliato gira, rimpicciolisce verso il centro dello schermo e si perde nel buio. Mai inclinare l'arena: una prova è stata scartata.
- Ogni taglio cambia il colore della lastra, dentro la tavolozza del materiale. I colori sono nel mockup, in `WORLDS`.
- Chi chiede meno movimento al sistema non vede scosse, rotazioni o rimbalzi della scritta.

## Suono

Sintetizzato, senza file: la lama che corre, il taglio (una nota che sale con la profondità), la lama spezzata, ZAKUN!, il mondo nuovo. Un timbro per materiale. Si spegne con un tasto, e la scelta resta.

## Edizioni

| | Gratuita | Completa |
| --- | --- | --- |
| Mondi | Carta, Legno | tutti |
| Modi | tutti | tutti |
| Dove | browser; disco Amiga e cartuccia MSX dimostrativi | macOS, poi iOS, Android e Steam; disco Amiga e cartuccia MSX |
| Prezzo | niente | una volta sola; irrisorio per Amiga e MSX |

Niente pubblicità, niente acquisti durante la partita. L'edizione gratuita nomina quella completa **solo nella scheda di fine partita**, in una riga.

## Parole

- Il gioco è **Zakix**. Mai "simile a Qix" nei testi pubblici.
- Nell'icona, nel logo e nei testi **niente coltelli**.
- Testi del gioco in inglese e in italiano, pochi e corti.
