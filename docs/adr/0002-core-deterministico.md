# 2. Il core: deterministico, intero, senza allocazioni

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Le stesse partite devono dare lo stesso risultato ovunque. Dinoshark è partito in `f32` e ha dovuto riscrivere la fisica: sull'A1200 di serie è diventata 13 volte più veloce.

## Decisione

- `zakix_core` e `zakix_scene` sono `no_std`, senza allocazioni, dipendenze o virgola mobile, fin dal primo giorno.
- `Game::new(Rules, mondi, seed)` e `Game::step(Option<Cut>) -> Events`, 60 volte al secondo. I mondi sono una lista, perché finito uno si passa al successivo.
- Il core **dice** che la lama è stata toccata; è il modo di gioco (`Session`), anch'esso nel core, a decidere se la partita finisce.
- **Un rimbalzo ferma l'inquilino contro la parete:** se la parete è più vicina del passo, ci arriva, cambia direzione, e il resto del passo va perso. Così non esce mai, nemmeno da un angolo stretto. Dopo un rimbalzo radente si scosta di un trentaduesimo, o la velocità arrotondata lo terrebbe a strisciare.
- La **partita di riferimento**: seme 2027, 1 200 passi, un taglio pseudo-casuale ogni 40. L'impronta prende a ogni passo posizione, direzione ed eventi. Una seconda, di 20 000 passi e tutti i mondi, gira solo su Mac e wasm.
- L'impronta di quella breve è `83e13a66`, uguale su Mac e `wasm32`. In WebAssembly il core si prova con `make test-wasm`: le stesse prove, compilate per WASI e fatte girare da Node.

## Conseguenze

- Un port si controlla con un numero solo.
- Due scritture corrette possono arrotondare in modo diverso: vale l'impronta della prima che passa i test, e da lì non cambia senza motivo.
