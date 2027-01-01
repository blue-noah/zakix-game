# Zakix

Un arcade di tagli. Tagli un'arena con una lama, senza farla toccare all'inquilino che ci rimbalza dentro: il pezzo libero cade, quello che resta si ingrandisce, e si ricomincia, sempre più in fondo.

Rust, per macOS, browser, Amiga 1200 e MSX2++. In costruzione: non è ancora pubblicato da nessuna parte.

## Sviluppo

- `make check` — formato, clippy, test con copertura, licenze
- `make mutants` — mutation testing delle regole

Che cosa fa il gioco è in [docs/gioco.md](docs/gioco.md), come si scrive in [docs/architettura.md](docs/architettura.md), perché in [docs/adr](docs/adr/README.md).

## Licenza

Il codice si può leggere, non riusare: tutti i diritti riservati, vedi [`LICENSE`](LICENSE). Ciò che viene da altri tiene la sua licenza, in [`CREDITS.md`](CREDITS.md).
