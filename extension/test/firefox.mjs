// Palma en el Firefox instalado, con un perfil de usar y tirar: node build.mjs --pruebas && node test/firefox.mjs
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { servidor, TEXTO } from './servidor.mjs';

const perfil = mkdtempSync(join(tmpdir(), 'palma-ff-'));
// La ventanita no se puede abrir desde fuera: la extensión de probar lleva una pieza más, que abre el panel cuando la página cambia de título.
const palma = join(perfil, 'palma');
cpSync(fileURLToPath(new URL('../dist-pruebas/firefox', import.meta.url)), palma, { recursive: true });
const manifiesto = JSON.parse(readFileSync(join(palma, 'manifest.json'), 'utf8'));
manifiesto.background.scripts.push('prueba.js');
writeFileSync(join(palma, 'manifest.json'), JSON.stringify(manifiesto));
writeFileSync(join(palma, 'prueba.js'), "browser.tabs.onUpdated.addListener((id, c) => { if (c.title === 'a fondo') void browser.tabs.sendMessage(id, { tipo: 'abre-panel' }); });");
const puerto = 9333 + Math.floor(Math.random() * 500);
const ff = spawn(process.env.FIREFOX ?? '/Applications/Firefox.app/Contents/MacOS/firefox', ['--headless', '--no-remote', '--profile', perfil, `--remote-debugging-port=${puerto}`, 'about:blank'], { stdio: process.env.VER ? 'inherit' : 'ignore' });
const web = await servidor();
const duerme = (ms) => new Promise((r) => setTimeout(r, ms));
let ws;
for (let i = 0; i < 100 && !ws; i++) {
  await duerme(200);
  ws = await new Promise((r) => { const w = new WebSocket(`ws://127.0.0.1:${puerto}/session`); w.onopen = () => r(w); w.onerror = () => r(null); });
}
let n = 0;
const esperan = new Map();
ws.onmessage = (e) => { const m = JSON.parse(e.data); const f = esperan.get(m.id); if (f) { esperan.delete(m.id); if (m.type === 'error') f[1](new Error(m.message)); else f[0](m.result); } };
const orden = (method, params) => new Promise((r, x) => { n++; esperan.set(n, [r, x]); ws.send(JSON.stringify({ id: n, method, params })); });
let mal = 0;
try {
  await orden('session.new', { capabilities: {} });
  await orden('webExtension.install', { extensionData: { type: 'path', path: palma } });
  await duerme(1500);
  const { context } = await orden('browsingContext.create', { type: 'tab' });
  const js = async (f, ...a) => { const r = await orden('script.evaluate', { target: { context }, awaitPromise: true, expression: `Promise.resolve((${f})(...${JSON.stringify(a)})).then((x)=>JSON.stringify(x??null))` }); if (r.type === 'exception') throw new Error(r.exceptionDetails.text); return JSON.parse(r.result.value); };
  const marcas = () => js(() => [...(document.querySelector('palma-capa')?.shadowRoot?.querySelectorAll('.marca') ?? [])].map((m) => { const r = m.getBoundingClientRect(); return [r.x + r.width / 2, r.y - 6]; }));
  const cuantas = async (k) => { let m; for (let i = 0; i < 120; i++) { m = await marcas(); if (m.length === k) return m; await duerme(80); } assert.equal(m.length, k, 'marcas'); };
  const pulsa = async ([x, y]) => { await orden('input.performActions', { context, actions: [{ type: 'pointer', id: 'raton', actions: [{ type: 'pointerMove', x: Math.round(x), y: Math.round(y) }, { type: 'pointerDown', button: 0 }, { type: 'pointerUp', button: 0 }] }] }); await duerme(150); };
  const BIEN = TEXTO.replace('manana ire', 'mañana iré').replace('estacion', 'estación');
  const casos = [['/campos', '#area', () => document.querySelector('#area').value], ['/campos?estricta', '#area', () => document.querySelector('#area').value], ['/campos', '#simple', () => document.querySelector('#simple').textContent], ...[['prosemirror', '#prosemirror .ProseMirror'], ['lexical', '#lexical'], ['quill', '.ql-editor'], ['slate', '#slate-e'], ['react', '#react-e'], ['ckeditor', '.ck-editor__editable']].map(([e, s]) => ['/editores', s, `() => window.modelo.${e}()`])];
  for (const [ruta, sel, lee] of casos.filter((c) => !process.argv[2] || c[1].includes(process.argv[2]))) {
    try {
      await orden('browsingContext.navigate', { context, url: web.url + ruta, wait: 'complete' });
      await js(() => window.listo?.then(() => null));
      await js((s) => { document.querySelector(s).focus(); }, sel);
      for (let k = 3; k > 0; k--) {
        await pulsa((await cuantas(k))[0]);
        if (k === 3 && ruta === '/campos' && sel === '#area') {
          const f = await orden('browsingContext.captureScreenshot', { context });
          writeFileSync(fileURLToPath(new URL('../capturas/firefox.png', import.meta.url)), Buffer.from(f.data, 'base64'));
        }
        await pulsa(await js(() => { const r = document.querySelector('palma-capa').shadowRoot.querySelector('.propuestas button').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }));
        await duerme(450);
      }
      await cuantas(0);
      assert.equal((await js(lee)).replace(/\u00a0/g, ' '), BIEN);
      console.log(`  bien  ${ruta} ${sel}`);
    } catch (e) {
      mal++;
      console.log(`  MAL   ${ruta} ${sel}: ${e.message.split('\n').slice(0, 8).join(' / ')}`);
    }
  }
  // La chapa de la esquina: corrige, acaba verde y da sinónimos.
  if (!process.argv[2] || 'chapa'.includes(process.argv[2])) {
    try {
      await orden('browsingContext.navigate', { context, url: `${web.url}/campos`, wait: 'complete' });
      const ve = (s, t) => js((q, x) => { const e = [...(document.querySelector('palma-capa')?.shadowRoot.querySelectorAll(q) ?? [])].find((b) => b.getClientRects().length && (!x || b.textContent === x)); if (!e) return null; const r = e.getBoundingClientRect(); return { c: [r.x + r.width / 2, r.y + r.height / 2], t: e.innerText, k: e.className }; }, s, t ?? '');
      const hasta = async (f, que) => { for (let i = 0; i < 100; i++) { const r = await f(); if (r) return r; await duerme(80); } assert.fail(`no llegó: ${que}`); };
      const da = async (s, t) => pulsa((await hasta(() => ve(s, t), `${s} ${t ?? ''}`)).c);
      await js(() => { document.querySelector('#area').focus(); });
      await hasta(async () => (await ve('.chapa'))?.t === '3', 'la chapa roja');
      await da('.chapa');
      for (const n of ['2', '1', '']) { await da('.fila .bien'); await hasta(async () => (await ve('.chapa'))?.t === n, `la cuenta «${n}»`); }
      assert.match((await ve('.chapa')).k, /sin/);
      assert.equal(await js(() => document.querySelector('#area').value), BIEN);
      await js(() => { const a = document.querySelector('#area'); const i = a.value.indexOf('hermano') + 2; a.setSelectionRange(i, i); });
      await hasta(async () => /hermano/.test((await ve('.sentidos'))?.t ?? ''), 'el renglón');
      assert.equal(await ve('.sentidos .propuestas'), null);
      await da('.sentidos .titulo');
      await hasta(() => ve('.sentidos .propuestas'), 'los sinónimos');
      const f = await orden('browsingContext.captureScreenshot', { context });
      writeFileSync(fileURLToPath(new URL('../capturas/firefox-chapa.png', import.meta.url)), Buffer.from(f.data, 'base64'));
      await da('.sentidos button', 'monje');
      await hasta(async () => (await js(() => document.querySelector('#area').value)) === BIEN.replace('hermano', 'monje'), 'el cambio');
      console.log('  bien  la chapa y los sinónimos');
    } catch (e) {
      mal++;
      console.log(`  MAL   la chapa: ${e.message.split('\n').slice(0, 8).join(' / ')}`);
    }
  }
  // Los dos modelos pequeños, cada uno con su lengua.
  if (!process.argv[2] || 'modelos'.includes(process.argv[2])) {
    try {
      await orden('browsingContext.navigate', { context, url: `${web.url}/campos`, wait: 'complete' });
      await js(() => { const a = document.querySelector('#area'); a.value = 'Mi arte se centra el la divulgación. Hoy comemos verdura fresco del huerto.\n\nHe walked to the station with his brother. Her brother is much taller that my sister.'; a.focus(); a.dispatchEvent(new Event('input', { bubbles: true })); });
      await duerme(1500);
      await js(() => { document.title = 'a fondo'; });
      const filas = () => js(() => [...(document.querySelector('palma-capa')?.shadowRoot.querySelectorAll('.panel li') ?? [])].map((l) => `${l.querySelector('mark').textContent}>${l.querySelector('.propuestas button')?.textContent}`));
      let v = [];
      for (let i = 0; i < 200 && !(v.includes('fresco>fresca') && v.includes('that>than')); i++) { await duerme(100); v = await filas(); }
      assert.ok(v.includes('fresco>fresca') && v.includes('that>than'), `${v.join(' ')} | ${await js(() => document.querySelector('palma-capa').shadowRoot.querySelector('.panel footer').innerText)}`);
      console.log('  bien  los modelos pequeños');
    } catch (e) {
      mal++;
      console.log(`  MAL   los modelos pequeños: ${e.message.split('\n').slice(0, 8).join(' / ')}`);
    }
  }
} finally {
  ws?.close();
  ff.kill();
  await new Promise((r) => { ff.on('exit', r); setTimeout(r, 4000); });
  web.cierra();
  rmSync(perfil, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
process.exit(mal ? 1 : 0);
