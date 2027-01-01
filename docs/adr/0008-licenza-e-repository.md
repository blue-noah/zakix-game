# 8. Gioco pubblico ma non libero, sito open source

## Stato

Accettata, per il momento. 1° gennaio 2027.

## Contesto

Gli altri giochi hanno repository pubblici e tutti i diritti riservati. Zakix in più si vende, anche su Amiga e MSX.

## Decisione

- **`blue-noah/zakix-game` è pubblico, con tutti i diritti riservati**, come HiraHira e Dinoshark: il codice si legge, non si riusa. Il testo è in `LICENSE`, e il `README.md` lo dice in una riga.
- **`blue-noah/zakix-site` è pubblico e open source.** La licenza si sceglie quando nasce; la proposta è MIT. Vale per il codice del sito: nome, logo, disegni e copie del gioco restano riservati, e il suo `LICENSE` lo scrive.
- **L'edizione completa non si distribuisce mai da GitHub:** né release, né artefatti della CI, né cache scaricabili, né il sito. La CI può compilarla per controllarla, poi la butta.
- Dipendenze e licenze: `docs/architettura.md`, punto 6. Font: Lilita One, OFL, come lettere vettoriali generate.

## Conseguenze

- Chi sa compilare può farsi l'edizione completa dal codice. La licenza non gli permette di distribuirla, ma niente glielo impedisce: si accetta, perché chi compra paga la comodità di un disco o di un'app pronti.
- Nel repository non entra niente che non possa essere letto da tutti: segreti, percorsi personali, appunti sui prezzi.
- Passare a un repository privato resta possibile, ma non richiama indietro ciò che è già stato copiato.
