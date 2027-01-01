# 9. Edizione gratuita e completa, separate alla compilazione

## Stato

Accettata; la divisione dei mondi si può cambiare. 1° gennaio 2027.

## Contesto

La versione gratuita fa conoscere il gioco, quella completa si paga una volta. Vale anche per Amiga e MSX.

## Decisione

- Una feature di Cargo, `full`. Senza, **i dati dei mondi a pagamento non sono nel binario**: niente da sbloccare, niente da estrarre.
- La gratuita è il default: chi dimentica la feature pubblica quella gratuita, non il contrario.
- Gratuita: Carta e Legno, tutti i modi. Completa: tutto.
- **La sfida del giorno usa solo i mondi gratuiti**, così è la stessa per tutti.
- Un test costruisce le due edizioni e controlla quali mondi ci sono. In CI, la build web con `full` è un errore, e nessun artefatto contiene l'edizione completa.
- I salvataggi hanno lo stesso formato: chi compra tiene i record.

## Conseguenze

- La partita di riferimento breve sta nei mondi gratuiti, così vale per le due edizioni; quella lunga chiede `full`.
- Come e dove si vende non è deciso qui.
