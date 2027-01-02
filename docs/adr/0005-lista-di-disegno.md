# 5. Una lista di disegno, e un driver per macchina

## Stato

Accettata. 1° gennaio 2027. Per l'MSX2++ la precisa la [0017](0017-msx-taglio-e-zoom.md).

## Contesto

Zakix è fatto di poligoni a tinta piatta. HiraHira nel browser chiede WebGPU, e con WebGL 2 il suo wasm passava da 0,55 a 2,17 MB. Un arcade che si prova al volo non può lasciare fuori nessuno né farsi aspettare.

## Decisione

- `zakix_scene` scrive in un buffer a capacità fissa poche primitive: **poligono convesso pieno, linea spessa, disco, lettera**, con un indice di colore. Ordine di disegno: dal fondo al davanti.
- **Nativo:** `wgpu`. Un poligono convesso è un ventaglio di triangoli.
- **Browser:** Canvas 2D con `web-sys`, **senza wgpu né winit**. Obiettivo: wasm e JavaScript sotto 150 KB in brotli.
- **Amiga:** linee e riempimento del blitter, inquilino come sprite, colori dal copper.
- **MSX2++:** SCREEN 5, 16 colori su tavolozza estesa; un poligono convesso ha una striscia per riga, che il motore dei comandi riempie. Inquilino come sprite di modo 3.
- **Tra un taglio e l'altro la lastra è ferma:** si disegna una volta. Solo lo zoom ridisegna tutto; dove non regge si anima il contorno e si riempie alla fine.

## Conseguenze

- Due disegnatori da tenere uguali, nativo e web: un test confronta le liste, `snapshot` e Playwright le immagini.
- Trasparenze e sfocature non esistono: una primitiva che l'MSX non sa fare non entra nella lista.
