# 4. Un solo comando: punto e direzione

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Dito, mouse, joystick, tastiera e gamepad devono giocare allo stesso gioco. Su MSX quasi nessuno ha il mouse.

## Decisione

- Il core riceve `Cut { from, dir }` e basta.
- **Il cursore è un modulo del core:** riceve i pulsanti tenuti premuti e produce un `Cut`. Così si comporta allo stesso modo ovunque, e si prova senza schermo. Lo schema è quello A di `docs/gioco.md`.
- Una partita registrata contiene i tagli e il passo in cui avvengono, non i dispositivi.
- Chi gioca, puntatore o cursore, si annota per la tabella della sfida del giorno.

## Conseguenze

- Il gioco deve essere bello con una leva e un pulsante: se non lo è, si cambia il gioco, non il comando.
- Ruotare la mira non richiede tabelle di seni: si compone la direzione con una rotazione fissa per passo.
