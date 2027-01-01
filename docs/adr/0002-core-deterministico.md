# 2. Il core: deterministico, intero, senza allocazioni

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Le stesse partite devono dare lo stesso risultato ovunque. Dinoshark è partito in `f32` e ha dovuto riscrivere la fisica: sull'A1200 di serie è diventata 13 volte più veloce.

## Decisione

- `zakix_core` e `zakix_scene` sono `no_std`, senza allocazioni, dipendenze o virgola mobile, fin dal primo giorno.
- `Game::new(Rules, World, seed)` e `Game::step(Option<Cut>) -> Events`, 60 volte al secondo.
- Il core **dice** che la lama è stata toccata; è il modo di gioco, anch'esso nel core, a decidere se la partita finisce.
- La **partita di riferimento**: seme 2027, 1 200 passi, un taglio pseudo-casuale ogni 40. L'impronta prende a ogni passo posizione, direzione ed eventi. Una seconda, di 20 000 passi e tutti i mondi, gira solo su Mac e wasm.

## Conseguenze

- Un port si controlla con un numero solo.
- Due scritture corrette possono arrotondare in modo diverso: vale l'impronta della prima che passa i test, e da lì non cambia senza motivo.
