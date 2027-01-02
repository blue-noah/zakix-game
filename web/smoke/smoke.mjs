// Gioca nella pagina vera, in Chromium e in WebKit, su un telefono e su una scrivania (ADR 0007).
// Uso: node web/smoke/smoke.mjs [cartella]      (la fa scripts/build-web.sh)
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { chromium, webkit } from 'playwright';
import { serve } from './serve.mjs';

const here = path => fileURLToPath(new URL(path, import.meta.url));
// Con ADDRESS prova un gioco che qualcun altro serve già.
const server = process.env.ADDRESS ? null : await serve(process.argv[2] ?? here('../dist'));
const address = process.env.ADDRESS ?? `http://127.0.0.1:${server.address().port}/play/`;
await mkdir(here('shots'), { recursive: true });

async function play(type, size, options) {
  const name = `${type.name()}-${size}`;
  const browser = await type.launch();
  try {
    const context = await browser.newContext(options);
    const page = await context.newPage();
    const troubles = [];
    page.on('console', message => ['error', 'warning'].includes(message.type()) && troubles.push(message.text()));
    page.on('pageerror', error => troubles.push(error.message));
    page.on('response', response => response.status() >= 400 && troubles.push(`${response.status()} ${response.url()}`));
    const shoot = async moment => {
      const before = troubles.length;
      await page.screenshot({ path: here(`shots/${name}-${moment}.png`) });
      // In WebKit Playwright aggiunge uno stile suo, che la politica della pagina rifiuta: non è del gioco.
      const found = troubles.splice(before);
      troubles.push(...found.filter(text => !text.startsWith('Refused to apply a stylesheet')));
    };
    await page.goto(address);
    const game = page.locator('#game');
    const until = (name, wanted) => page.waitForFunction(
      ([name, wanted]) => wanted.includes(document.getElementById('game').dataset[name]), [name, wanted], { timeout: 15_000 });
    const read = name => game.evaluate((element, name) => element.dataset[name], name);
    await until('state', ['ready']);
    await page.waitForTimeout(600);
    await shoot('inizio');
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, 'la pagina non scorre di lato');
    for (const button of await page.locator('nav button').all()) {
      const box = await button.boundingBox();
      assert.ok(box.height >= 44 && box.x >= 0 && box.x + box.width <= options.viewport.width, 'i pulsanti si toccano e stanno dentro');
    }

    // In Flusso una lama spezzata non chiude la partita: si riprova finché un taglio dà punti. Una scheggia
    // sotto lo 0,5% dell'arena ne dà zero, ed è la regola.
    assert.equal(await read('audio'), 'waiting', 'prima di un gesto non c’è suono');
    await page.locator('#flow').click();
    const box = await game.boundingBox();
    const at = (x, y) => [box.x + box.width / 2 + x * box.width, box.y + box.height / 2 + y * box.height];
    const side = Math.min(box.width, box.height) / 2;
    for (let tries = 0; await read('score') === '0'; tries += 1) {
      assert.ok(tries < 20, 'un trascinamento taglia e dà punti');
      const x = (tries % 2 ? 1 : -1) * side * 0.5 / box.width;
      await page.mouse.move(...at(x, 0.35));
      await page.mouse.down();
      await page.mouse.move(...at(x, -0.3), { steps: 4 });
      if (tries === 0) await shoot('mira');
      await page.mouse.up();
      await page.waitForTimeout(900);
    }
    assert.ok(Number(await read('cuts')) > 0, 'i tagli si contano');
    await shoot('gioco');

    // Il suono parte con il primo gesto.
    await until('audio', ['running']);

    // Le frecce muovono il cursore, e lo spazio taglia.
    await page.keyboard.press('Space');
    await page.waitForFunction(() => document.getElementById('game').dataset.cursor);
    const before = await read('cursor');
    await page.keyboard.down('ArrowRight');
    await page.waitForTimeout(400);
    await page.keyboard.up('ArrowRight');
    assert.notEqual(await read('cursor'), before, 'le frecce muovono il cursore');
    await shoot('cursore');
    const cuts = Number(await read('cuts'));
    for (let tries = 0; Number(await read('cuts')) === cuts; tries += 1) {
      assert.ok(tries < 20, 'lo spazio taglia');
      await page.keyboard.press('Space');
      await page.keyboard.down('ArrowLeft');
      await page.waitForTimeout(700);
      await page.keyboard.up('ArrowLeft');
    }

    // Nascosta, la pagina si ferma; un tocco la fa continuare.
    await page.evaluate(() => {
      Object.defineProperty(document, 'hidden', { configurable: true, value: true });
      document.dispatchEvent(new Event('visibilitychange'));
    });
    await until('state', ['paused']);
    await page.evaluate(() => delete document.hidden);
    await page.mouse.click(...at(0, 0));
    await until('state', ['playing']);

    // Il modo, il record e il suono spento restano.
    await page.keyboard.press('KeyM');
    await page.waitForFunction(() => document.getElementById('sound').ariaPressed === 'false');
    await page.reload();
    await until('state', ['ready']);
    assert.equal(await page.locator('#flow').getAttribute('aria-pressed'), 'true', 'il modo resta');
    assert.equal(await page.locator('#sound').getAttribute('aria-pressed'), 'false', 'il suono resta spento');
    await page.locator('#sound').click();
    assert.match(await page.evaluate(() => localStorage.getItem('zakix')), /^zakix 1\n[^]*\nflow [1-9]/);

    // In Tensione il tempo finisce, e appare la scheda. Parte con il primo taglio, e un taglio solo non
    // finisce un mondo: un minuto e poco più basta sempre. L'orologio della pagina lo fa passare in fretta.
    await page.clock.install();
    await page.reload();
    await until('state', ['ready']);
    await page.locator('#tension').click();
    await page.mouse.move(...at(-0.05, 0.35));
    await page.mouse.down();
    await page.mouse.move(...at(0.05, -0.35), { steps: 2 });
    await page.mouse.up();
    await until('state', ['playing']);
    await page.clock.runFor(70_000);
    assert.equal(await read('state'), 'over', 'il tempo finisce');
    assert.match(await page.locator('#status').textContent(), /^\d+ \w+/, 'il risultato si legge anche senza vedere');
    await shoot('fine');
    await page.mouse.click(...at(0, 0));
    await until('state', ['ready']);
    assert.deepEqual(troubles, [], 'nessun errore in console');
    console.log(`ok   ${name}`);
  } catch (error) {
    throw new Error(`${name}: ${error.message}`, { cause: error });
  } finally {
    await browser.close();
  }
}

const phone = { viewport: { width: 375, height: 740 }, deviceScaleFactor: 2, hasTouch: true, locale: 'it-IT' };
const desktop = { viewport: { width: 1280, height: 800 }, locale: 'en-US' };
const games = [chromium, webkit].flatMap(type => [play(type, 'telefono', phone), play(type, 'scrivania', desktop)]);
const results = await Promise.allSettled(games);
server?.close();
for (const { reason } of results.filter(result => result.status === 'rejected')) {
  console.error(`FAIL ${reason.message}`);
  process.exitCode = 1;
}
