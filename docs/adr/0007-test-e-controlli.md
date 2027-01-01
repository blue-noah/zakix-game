# 7. Test e controlli

## Stato

Accettata. 1° gennaio 2027.

## Contesto

Gli stessi di HiraHira (0005) e Dinoshark (0006).

## Decisione

- `docs/architettura.md`, punto 5, per intero.
- **Proprietà da provare su migliaia di casi con seme:** i due pezzi rifanno l'intero; ogni pezzo è convesso e sta dalla sua parte; l'inquilino non esce mai; la direzione resta lunga 1; le distanze a somme coincidono con quelle dirette; l'arena più grande non va in overflow.
- **Casi limite scritti a mano:** taglio per due vertici, lungo un lato, fuori dall'arena, inquilino sulla lama.
- **Web:** Playwright in Chromium e WebKit, a 375 × 740 e 1280 × 800: la pagina parte, un trascinamento taglia, le frecce muovono il cursore, nessun errore in console.

## Conseguenze

- Una PR non è finita finché ogni riga è coperta e ogni mutante del core è ucciso.
- La sensazione del gioco si giudica giocando, non con i test.
