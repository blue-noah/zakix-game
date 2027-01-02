// Il Worker del gioco, su zakix.keepcalm.fun/play/ (ADR 0012). Il dominio, con il suo record DNS e il
// certificato, è del Worker del sito (blue-noah/zakix-site): qui ci sono solo le route, che passano davanti.
import { defineConfig, triggers } from 'cf/config';
import * as entrypoint from './worker.js' with { type: 'cf-worker' };

export default defineConfig({
  worker: {
    name: 'zakix',
    entrypoint,
    compatibilityDate: '2026-12-16',
    triggers: [
      triggers.fetch({ pattern: 'zakix.keepcalm.fun/play', zone: 'keepcalm.fun' }),
      triggers.fetch({ pattern: 'zakix.keepcalm.fun/play/*', zone: 'keepcalm.fun' })
    ],
    workersDev: false,
    previewUrls: false,
    // Nessun registro: conterrebbe l'indirizzo di chi gioca.
    observability: { enabled: false }
  }
});
