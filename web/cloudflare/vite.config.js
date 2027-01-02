// Quello che lancia `cf build`: mette il gioco già costruito, così com'è, accanto al suo Worker.
import { cloudflare } from '@cloudflare/vite-plugin';
import { defineConfig } from 'vite';

export default defineConfig({ publicDir: 'site', plugins: [cloudflare()] });
