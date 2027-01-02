// La lingua della pagina, poi il gioco. I testi inglesi sono nella pagina, quelli italiani accanto.
import init from './zakix_web.js';

if (navigator.language.startsWith('it')) {
  document.documentElement.lang = 'it';
  for (const element of document.querySelectorAll('[data-it]')) element.textContent = element.dataset.it;
  for (const element of document.querySelectorAll('[data-it-label]')) element.ariaLabel = element.dataset.itLabel;
  const status = document.getElementById('status');
  status.dataset.points = status.dataset.itPoints;
}

try {
  await init({ module_or_path: new URL('./zakix_web_bg.wasm', import.meta.url) });
} catch (error) {
  document.getElementById('trouble').hidden = false;
  throw error;
}
