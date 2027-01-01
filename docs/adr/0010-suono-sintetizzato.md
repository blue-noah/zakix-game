# 10. Suono sintetizzato

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Come HiraHira (0008) e Dinoshark (0022): nessun file, poco peso, tutto nostro.

## Decisione

- `zakix_audio` calcola i campioni; `cpal` li suona sul nativo, WebAudio nel browser.
- Gli eventi vengono dalla scena, non dagli adapter.
- Nel browser il suono parte al primo gesto.
- Niente musica nella prima versione.

## Conseguenze

- Su Amiga e MSX gli stessi eventi andranno a Paula e al PSG, con i loro mezzi.
