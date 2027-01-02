// Prova in locale il Worker che pubblica il gioco, dopo `make worker`: le intestazioni, ciò che non esiste, e
// una partita nei browser. Non pubblica niente.
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { readdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const here = path => fileURLToPath(new URL(path, import.meta.url));
const root = 'http://127.0.0.1:8788';
const worker = spawn(process.execPath, ['node_modules/vite/bin/vite.js', 'preview', '--host', '127.0.0.1', '--port', '8788', '--strictPort'],
  { cwd: here('../cloudflare'), stdio: ['ignore', 'ignore', 'inherit'] });
const ask = path => fetch(root + path, { redirect: 'manual' });

try {
  for (let tries = 0; !(await ask('/play/').catch(() => null)); tries += 1) {
    assert.ok(tries < 100 && worker.exitCode === null, 'il Worker parte');
    await new Promise(ready => setTimeout(ready, 200));
  }
  const page = await ask('/play/');
  assert.equal(page.status, 200);
  assert.equal(page.headers.get('cache-control'), 'no-cache', 'la pagina si ricontrolla');
  assert.match(page.headers.get('content-security-policy'), /^default-src 'none'/);
  assert.equal(page.headers.get('x-content-type-options'), 'nosniff');

  const [version] = await readdir(here('../dist/v'));
  const wasm = await ask(`/play/v/${version}/zakix_web_bg.wasm`);
  assert.deepEqual([wasm.status, wasm.headers.get('content-type')], [200, 'application/wasm']);
  assert.match(wasm.headers.get('cache-control'), /^public, max-age=31536000, immutable$/);

  const short = await ask('/play');
  assert.ok([302, 307].includes(short.status) && short.headers.get('location') === '/play/', 'senza barra si arriva lo stesso');
  for (const path of ['/play/v/000000000000/boot.js', '/play/niente']) {
    const missing = await ask(path);
    assert.deepEqual([missing.status, missing.headers.get('cache-control')], [404, 'no-store'], path);
  }
  console.log('ok   il Worker');

  const played = spawnSync(process.execPath, [here('smoke.mjs')], { stdio: 'inherit', env: { ...process.env, ADDRESS: `${root}/play/` } });
  assert.equal(played.status, 0, 'il gioco si gioca');
} finally {
  if (worker.exitCode === null) {
    worker.kill();
    await once(worker, 'exit');
  }
}
