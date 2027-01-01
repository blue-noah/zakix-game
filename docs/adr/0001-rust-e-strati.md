# 1. Rust, quattro piattaforme, un solo core

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Zakix deve girare su macOS, nel browser, su Amiga 1200 e su MSX2++; poi su iOS, Android e Steam. HiraHira e Dinoshark hanno già dimostrato che lo stesso core in Rust gira sul 68020 e sullo Z80.

## Decisione

| Crate | Ruolo |
| --- | --- |
| `zakix_core` | le regole: geometria, lama, inquilino, mondi, punti, tempo, cursore |
| `zakix_scene` | che cosa si vede: posizioni, zoom, pezzi che cadono, espressioni, scritta; produce la lista di disegno |
| `zakix_audio` | i suoni sintetizzati, e l'uscita con `cpal` sul nativo |
| `zakix_web` | adapter per il browser |
| `zakix_native` | adapter per macOS, con `winit` e `wgpu`; binario `zakix` |
| `zakix_agent` | l'interfaccia per agenti (ADR 0013) |

`amiga/` e `msx/` stanno fuori dal workspace, come negli altri due progetti. Le dipendenze puntano verso `zakix_core`.

## Conseguenze

- Una piattaforma nuova non tocca le regole.
- I crate nascono quando serve il primo codice che ci va.
