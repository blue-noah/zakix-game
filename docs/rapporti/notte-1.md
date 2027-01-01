# Rapporto della prima notte

Aggiornato alla **tappa 5**, 1° gennaio 2027.

## Che cosa c'è

Il repository, i controlli, la CI e le regole nel core: geometria, lama, inquilino, punti, i tre modi, i quattro mondi, il cursore e le due edizioni. Non c'è ancora niente da giocare.

## Le misure

| Che cosa | Misura | Obiettivo |
| --- | --- | --- |
| A1200 di serie: passo medio | 0,32 ms | 2 ms |
| A1200 di serie: peggiore senza taglio | 1,6 ms | 4 ms |
| A1200 di serie: peggiore con il taglio | 11,2 ms | 20 ms |
| Z80: passo medio | **9,3 ms** | 4 ms |
| Z80: peggiore senza taglio | **56 ms** | 8 ms |
| Z80: peggiore con il taglio | **305 ms** | 50 ms |

**Lo Z80 non ci arriva**, pur partendo da 26 ms di media e 1,13 s per il taglio. L'impronta è quella giusta. Dove va il tempo è nell'ADR 0011.

## Geo3D sul V9968

Lo studio chiesto durante la notte è in `docs/studi/geo3d.md`. In breve: risolve il **disegno** su MSX, non la lentezza del core. È emulato in due fork di openMSX e in blueMSX+, non in quello che usiamo. Qui non l'ho ancora fatto girare.

## Le scelte fatte

- Il primo commit, con la sola licenza, è andato dritto su `main`: una PR ha bisogno di un ramo da cui partire.
- La taglia dell'arena usa una stima del cerchio inscritto diversa da quella dell'ADR 0003, che la rimpiccioliva troppo. L'ADR è aggiornato, con la misura.
- Legno è arrivato con la tappa 2 invece che con la 5: la partita di riferimento breve passa al secondo mondo, e aggiungerlo dopo ne avrebbe cambiato l'impronta.
- Il core in WebAssembly si prova con WASI e Node: le stesse prove del Mac, senza una riga di `unsafe`.
- La scansione dei segreti su GitHub l'ho accesa io: è gratuita sui repository pubblici.
- L'edizione completa è la feature `full` di `zakix_core`. I controlli provano tutte e due le edizioni.
- Nel Vuoto, vicino a un angolo, l'inquilino usciva e rientrava anche 9 volte di fila. Ora rientra sempre con almeno 15° dal bordo, e non succede più di due volte.
- Nell'Erba nemmeno lo scatto supera la velocità massima di 5 S al secondo.
- Il cursore ricontrolla il taglio a ogni passo mentre si inclina: sullo Z80 non è misurato, e con questi tempi sarà da alleggerire.

## Domande

1. Le regole di `main` (PR obbligatoria, `ci-ok` richiesto) su GitHub non ci sono ancora. Stanno in un repository di configurazione che il piano non nomina, quindi non l'ho toccato. Proposta: aggiungerci `zakix-game` copiando il file di HiraHira.
2. L'MSX: il taglio dura 0,3 s sullo Z80. Proposta: coprirlo con un'animazione di un terzo di secondo in cui il gioco è fermo, e accettare Geo3D per il disegno quando la cartuccia ce l'ha.
