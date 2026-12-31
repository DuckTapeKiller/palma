// La extensión en el editor de bloques de WordPress: node build.mjs --pruebas && node test/wordpress/prueba.mjs
import assert from 'node:assert/strict';
import { build } from 'esbuild';
import { createServer } from 'node:http';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';
import { chrome } from '../chrome.mjs';

const aqui = (f) => fileURLToPath(new URL(f, import.meta.url));
const js = (await build({ entryPoints: [aqui('editor.jsx')], bundle: true, write: false, format: 'esm', define: { 'process.env.NODE_ENV': '"production"', 'process.env.IS_GUTENBERG_PLUGIN': 'false', 'process.env.IS_WORDPRESS_CORE': 'false', 'globalThis.IS_GUTENBERG_PLUGIN': 'false', 'globalThis.IS_WORDPRESS_CORE': 'false', 'globalThis.SCRIPT_DEBUG': 'false' }, loader: { '.css': 'text', '.svg': 'text' }, logLevel: 'error' })).outputFiles[0].contents;
const s = createServer((q, r) => { if (q.url === '/e.js') r.writeHead(200, { 'content-type': 'text/javascript' }).end(js); else r.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end('<!doctype html><html lang="es"><meta charset="utf-8"><title>WordPress</title><style>iframe{width:100%;height:420px;border:0}</style><body><div id="e"></div><script type="module" src="/e.js"></script></body></html>'); });
await new Promise((f) => { s.listen(0, '127.0.0.1', f); });
const perfil = mkdtempSync(join(tmpdir(), 'palma-'));
const ext = aqui('../../dist-pruebas/chrome');
const nav = await chromium.launchPersistentContext(perfil, { executablePath: chrome(), headless: true, viewport: { width: 900, height: 600 }, args: [`--disable-extensions-except=${ext}`, `--load-extension=${ext}`, '--use-mock-keychain', '--headless=new'], ignoreDefaultArgs: ['--disable-extensions'] });
let mal = 0;
try {
  const p = await nav.newPage();
  p.on('pageerror', (e) => { console.log('  error de la página:', e.message.slice(0, 200)); });
  await p.goto(`http://127.0.0.1:${s.address().port}`);
  await p.waitForSelector('iframe');
  const m = await (await p.waitForSelector('iframe')).contentFrame();
  await m.waitForSelector('p[contenteditable], [data-type="core/paragraph"]');
  const hay = () => m.evaluate(() => [...(document.querySelector('palma-capa')?.shadowRoot.querySelectorAll('.marca') ?? [])].map((x) => { const r = x.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y }; }));
  const espera = async (f, que) => { for (let i = 0; i < 90; i++) { if (await f()) return; await p.waitForTimeout(80); } mal++; await p.screenshot({ path: aqui('../../capturas/mal-wordpress.png') }); assert.fail(`no llegó: ${que}; marcas ${(await hay()).length}; ${await p.evaluate(() => window.modelo())}`); };
  console.log('  marco:', m.url().slice(0, 30));
  const marco = await p.locator('iframe').first().boundingBox();
  for (const [sel, n, de, a, x, foto] of [['[data-type="core/paragraph"]', 5, 'manana', 'mañana', 200, 'wordpress'], ['[data-type="core/heading"]', 4, 'arbol', 'árbol', 300], ['[data-type="core/list-item"]', 3, 'cancion', 'canción', 150]]) {
    const caja = await m.locator(sel).first().boundingBox();
    await p.mouse.click(caja.x + x, caja.y + caja.height / 2);
    // Según la versión, se edita el bloque o la página entera; en ningún caso puede haber dos marcas en el mismo sitio.
    await espera(async () => { const h = await hay(); return h.length > 0 && h.length <= n && new Set(h.map((y) => `${y.x} ${y.y}`)).size === h.length; }, `hasta ${n} marcas al editar ${sel}`);
    const w = await m.evaluate((d) => { const c = document.createTreeWalker(document.body, 4); while (c.nextNode()) { const i = c.currentNode.data.indexOf(d); if (i >= 0) { const r = document.createRange(); r.setStart(c.currentNode, i); r.setEnd(c.currentNode, i + d.length); const b = r.getBoundingClientRect(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 }; } } return null; }, de);
    // Dos clics seguidos en el mismo sitio serían un doble clic, que selecciona la palabra y no abre la tarjeta.
    await p.waitForTimeout(600);
    await p.mouse.click(marco.x + w.x, marco.y + w.y);
    const boton = m.locator('palma-capa .tarjeta button', { hasText: a }).first();
    await boton.waitFor({ timeout: 5000 });
    if (foto) await p.screenshot({ path: aqui(`../../capturas/${foto}.png`) });
    await boton.click();
    await espera(async () => { const t = await p.evaluate(() => window.modelo()); return t.includes(a) && !t.includes(de); }, `${de} → ${a}`);
    console.log(`  bien  ${de} → ${a}`);
  }
  const t = await p.evaluate(() => window.modelo());
  assert.ok(t.includes('<strong>gran</strong>de'), t);
  console.log(t);
} catch (e) { mal++; console.log('  MAL  ', e.message.slice(0, 900)); }
await nav.close(); s.close(); rmSync(perfil, { recursive: true });
process.exit(mal ? 1 : 0);
