# Rapporto della prima notte

Aggiornato alla **tappa 2**, 1° gennaio 2027.

## Che cosa c'è

Il repository, i controlli, la CI e le regole nel core: geometria, lama, inquilino, punti, i tre modi, Carta e Legno. Non c'è ancora niente da giocare.

## Le scelte fatte

- Il primo commit, con la sola licenza, è andato dritto su `main`: una PR ha bisogno di un ramo da cui partire.
- La taglia dell'arena usa una stima del cerchio inscritto diversa da quella dell'ADR 0003, che la rimpiccioliva troppo. L'ADR è aggiornato, con la misura.
- Legno è arrivato con la tappa 2 invece che con la 5: la partita di riferimento breve passa al secondo mondo, e aggiungerlo dopo ne avrebbe cambiato l'impronta.
- Il core in WebAssembly si prova con WASI e Node: le stesse prove del Mac, senza una riga di `unsafe`.

## Domande

1. Le regole di `main` (PR obbligatoria, `ci-ok` richiesto) su GitHub non ci sono ancora. Stanno in un repository di configurazione che il piano non nomina, quindi non l'ho toccato. Proposta: aggiungerci `zakix-game` copiando il file di HiraHira.
