// Serve una cartella, con la politica che avrà online: niente script nella pagina, e wasm.
// Uso: node web/smoke/serve.mjs [cartella] [porta]
// Con HOST=0.0.0.0 risponde a tutta la rete locale, telefoni compresi.
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { networkInterfaces } from 'node:os';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.wasm': 'application/wasm',
  '.txt': 'text/plain; charset=utf-8'
};
// La stessa che avrà online.
const headers = await readFile(new URL('../cloudflare/_headers', import.meta.url), 'utf8');
const POLICY = headers.match(/Content-Security-Policy: (.+)/)[1];

/** Il gioco sta sotto /play/, come online: così si prova che i percorsi sono relativi. */
export async function serve(folder, port = 0, host = '127.0.0.1') {
  const server = createServer(async (request, response) => {
    const { pathname } = new URL(request.url, 'http://localhost');
    if (!pathname.startsWith('/play/')) return response.writeHead(302, { location: '/play/' }).end();
    const path = normalize(decodeURIComponent(pathname.slice('/play'.length)));
    const file = join(folder, path === '/' ? 'index.html' : path);
    try {
      const body = await readFile(file);
      response.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream', 'content-security-policy': POLICY, 'cache-control': 'no-store' }).end(body);
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise(ready => server.listen(port, host, ready));
  return server;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const folder = process.argv[2] ?? fileURLToPath(new URL('../dist', import.meta.url));
  const host = process.env.HOST ?? '127.0.0.1';
  const server = await serve(folder, Number(process.argv[3] ?? 8080), host);
  const nearby = Object.values(networkInterfaces()).flat().filter(({ family, internal }) => family === 'IPv4' && !internal);
  const addresses = host === '0.0.0.0' ? nearby.map(({ address }) => address) : [host];
  for (const address of addresses) console.log(`http://${address}:${server.address().port}/play/`);
}
