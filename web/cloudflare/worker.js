// Cloudflare serve i file da sé: questo codice gira solo per ciò che non corrisponde a nessun file. La
// risposta non va mai conservata: mentre una versione nuova si diffonde, un browser può chiedere un file che
// lì non c'è ancora, e deve poterlo richiedere.
export default {
  fetch(request) {
    const headers = { 'Cache-Control': 'no-store' };
    if (new URL(request.url).pathname === '/play') {
      return new Response(null, { status: 302, headers: { ...headers, Location: '/play/' } });
    }
    return new Response('404\n', { status: 404, headers });
  }
};
