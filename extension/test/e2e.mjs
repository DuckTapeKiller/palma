// Lucio en un Chrome de verdad: node build.mjs --pruebas && node test/e2e.mjs [parte de un nombre]
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';
import { chrome } from './chrome.mjs';
import { servidor, TEXTO } from './servidor.mjs';

const ext = fileURLToPath(new URL('../dist-pruebas/chrome', import.meta.url));
const fotos = fileURLToPath(new URL('../capturas/', import.meta.url));
const perfil = mkdtempSync(join(tmpdir(), 'lucio-'));
const web = await servidor();
const nav = await chromium.launchPersistentContext(perfil, { executablePath: chrome(), headless: true, channel: undefined, viewport: { width: 900, height: 800 }, reducedMotion: 'reduce', args: [`--disable-extensions-except=${ext}`, `--load-extension=${ext}`, '--use-mock-keychain', '--headless=new'], ignoreDefaultArgs: ['--disable-extensions'] });
const fondo = nav.serviceWorkers()[0] ?? (await nav.waitForEvent('serviceworker'));
const id = fondo.url().split('/')[2];
const solo = process.argv[2];
let bien = 0;
const mal = [];

/** Los subrayados que hay pintados. */
const marcas = (p) => p.evaluate(() => [...(document.querySelector('lucio-capa')?.shadowRoot.querySelectorAll('.marca') ?? [])].map((m) => { const r = m.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, c: m.className }; }));
async function hasta(f, que, ms = 8000) {
  const t = Date.now();
  let u;
  while (Date.now() - t < ms) {
    u = await f();
    if (u) return u;
    await new Promise((r) => setTimeout(r, 60));
  }
  assert.fail(`no llegó: ${que}`);
}
const cuantas = (p, n) => hasta(async () => (await marcas(p)).length === n, `${n} marcas`).catch(async () => assert.equal((await marcas(p)).length, n, 'marcas'));
async function pulsa(p, i, marco = p) {
  const m = (await marcas(marco))[i];
  await p.mouse.click(m.x + m.w / 2, m.y - 6);
  await hasta(() => tarjeta(marco), 'la tarjeta');
}
const tarjeta = (p) => p.evaluate(() => { const t = document.querySelector('lucio-capa')?.shadowRoot.querySelector('.tarjeta'); return t && !t.hidden ? t.innerText : ''; });
const boton = (p, texto) => p.evaluate((t) => { [...document.querySelector('lucio-capa').shadowRoot.querySelectorAll('.tarjeta button')].find((b) => b.textContent === t).click(); }, texto);

async function prueba(nombre, ruta, f) {
  if (solo && !nombre.includes(solo)) return;
  await fondo.evaluate(() => chrome.storage.local.clear());
  const p = await nav.newPage();
  const errores = [];
  p.on('pageerror', (e) => errores.push(e.message));
  try {
    await p.goto(ruta.startsWith('chrome') ? ruta : web.url + ruta);
    await f(p);
    assert.deepEqual(errores, []);
    bien++;
    console.log(`  bien  ${nombre}`);
  } catch (e) {
    mal.push(nombre);
    console.log(`  MAL   ${nombre}\n        ${e.message.split('\n').slice(0, 12).join('\n        ')}`);
    await p.screenshot({ path: join(fotos, `mal-${nombre.replace(/\W+/g, '-')}.png`) }).catch(() => undefined);
  }
  await p.close();
}

const BIEN = 'Hola Ana, mañana iré a la estación con mi hermano.';

await prueba('un textarea: subraya, abre, corrige y deshace', '/campos', async (p) => {
  await p.focus('#area');
  await cuantas(p, 3);
  // La marca está debajo de la palabra, no en cualquier parte.
  const [m] = await marcas(p);
  const a = await p.locator('#area').boundingBox();
  assert.ok(m.x > a.x + 70 && m.x < a.x + 110 && m.y > a.y + 20 && m.y < a.y + 40, JSON.stringify({ m, a }));
  await pulsa(p, 0);
  assert.match(await tarjeta(p), /mañana/);
  await p.screenshot({ path: join(fotos, 'textarea.png'), clip: { x: 0, y: 0, width: 640, height: 330 } });
  await boton(p, 'mañana');
  await cuantas(p, 2);
  assert.equal(await p.inputValue('#area'), TEXTO.replace('manana', 'mañana'));
  assert.equal(await tarjeta(p), '');
  await p.keyboard.press('Meta+z');
  assert.equal(await p.inputValue('#area'), TEXTO);
});

await prueba('mientras se teclea no señala la palabra a medias', '/campos', async (p) => {
  await p.fill('#area', '');
  await p.focus('#area');
  await p.keyboard.type('Voy a la estacion', { delay: 25 });
  await p.waitForTimeout(600);
  assert.equal((await marcas(p)).length, 0);
  await cuantas(p, 1);
  await p.keyboard.type(' hoy');
  await cuantas(p, 1);
});

await prueba('el teclado: Ctrl + punto, flechas, Intro y Escape', '/campos', async (p) => {
  await p.focus('#area');
  await cuantas(p, 3);
  await p.evaluate(() => { document.querySelector('#area').setSelectionRange(0, 0); });
  await p.keyboard.press('Control+.');
  assert.match(await tarjeta(p), /mañana/);
  await p.keyboard.press('Escape');
  assert.equal(await tarjeta(p), '');
  assert.equal(await p.evaluate(() => document.activeElement.id), 'area');
  await p.keyboard.press('Control+.');
  await p.keyboard.press('Enter');
  await cuantas(p, 2);
  await p.keyboard.press('Control+.');
  await p.keyboard.press('Enter');
  await cuantas(p, 1);
  await p.keyboard.press('Control+.');
  await p.keyboard.press('Enter');
  await cuantas(p, 0);
  assert.equal(await p.inputValue('#area'), BIEN);
});

await prueba('qué campos se miran y cuáles no', '/campos', async (p) => {
  for (const c of ['#usuario', '#busca', '#clave', '#lectura']) {
    await p.focus(c);
    await p.waitForTimeout(500);
    assert.equal((await marcas(p)).length, 0, c);
  }
  await p.focus('#titulo');
  await cuantas(p, 2);
});

await prueba('un div editable y sus partes', '/campos', async (p) => {
  await p.focus('#gmail');
  // Manana, ire, estacion (partida por la negrita) y arbol; ni el código ni la firma.
  await hasta(async () => (await marcas(p)).length >= 4, 'marcas');
  await pulsa(p, 0);
  await boton(p, 'Mañana');
  await hasta(async () => (await p.innerText('#gmail')).includes('Mañana ire'), 'cambio');
  for (let i = 0; i < 3; i++) {
    await p.waitForTimeout(500);
    await pulsa(p, 0);
    await p.evaluate(() => { document.querySelector('lucio-capa').shadowRoot.querySelector('.propuestas button').click(); });
    await p.waitForTimeout(200);
  }
  assert.equal((await p.innerText('#gmail')).replace(/\u00a0/g, ' ').replace(/\n+/g, '\n'), 'Hola Ana,\nMañana iré a la estación con mi hermano.\nUn camion grande y un árbol.\nFirma: camion');
  await cuantas(p, 0);
});

await prueba('dentro de un shadow root y de un diálogo', '/campos', async (p) => {
  await p.locator('#dentro').focus();
  await cuantas(p, 1);
  await p.evaluate(() => { document.querySelector('#dialogo').showModal(); });
  await p.focus('#en-dialogo');
  await hasta(async () => { const [ms, c] = [await marcas(p), await p.locator('#dialogo').boundingBox()]; return ms.length === 1 && ms[0].y > c.y && ms[0].y < c.y + c.height; }, 'la marca del diálogo');
  await pulsa(p, 0);
  await p.screenshot({ path: join(fotos, 'dialogo.png') });
  const b = await p.evaluate(() => { const r = document.querySelector('lucio-capa').shadowRoot.querySelector('.propuestas button').getBoundingClientRect(); return [r.x + 5, r.y + 5]; });
  await p.mouse.click(...b);
  await hasta(async () => (await p.inputValue('#en-dialogo')) === 'Una canción.', 'corrección en el diálogo');
});

await prueba('las marcas siguen al texto al desplazarse', '/campos', async (p) => {
  await p.focus('#largo');
  await p.waitForTimeout(700);
  assert.equal((await marcas(p)).length, 0, 'lo que no se ve no se marca');
  await p.evaluate(() => { document.querySelector('#largo').parentElement.scrollTop = 9999; });
  await cuantas(p, 1);
  const [antes] = await marcas(p);
  await p.evaluate(() => { scrollBy(0, 60); });
  await hasta(async () => { const [m] = await marcas(p); return m && Math.abs(antes.y - 60 - m.y) < 2; }, 'marca movida');
});

await prueba('una página con normas estrictas', '/campos?estricta', async (p) => {
  await p.focus('#area');
  await cuantas(p, 3);
  await pulsa(p, 0);
  const e = await p.evaluate(() => { const s = document.querySelector('lucio-capa').shadowRoot; return [getComputedStyle(s.querySelector('.tarjeta')).position, getComputedStyle(s.querySelector('.marca')).backgroundImage.slice(0, 15)]; });
  assert.deepEqual(e, ['fixed', 'linear-gradient']);
});

await prueba('marcos sin dirección propia, como los de WordPress y TinyMCE', '/marcos', async (p) => {
  for (const f of p.frames().slice(1)) {
    await f.focus('#p');
    await hasta(async () => (await marcas(f)).length === 1, `marca en ${f.url()}`);
  }
});

for (const [n, sel] of [['prosemirror', '#prosemirror .ProseMirror'], ['lexical', '#lexical'], ['quill', '.ql-editor'], ['slate', '#slate-e'], ['react', '#react-e'], ['ckeditor', '.ck-editor__editable']]) {
  await prueba(`el editor ${n}`, '/editores', async (p) => {
    await p.evaluate(() => window.listo);
    await p.focus(sel);
    await cuantas(p, 3);
    for (const [i, w] of ['mañana', 'iré', 'estación'].entries()) {
      await cuantas(p, 3 - i);
      await pulsa(p, 0);
      await boton(p, w);
    }
    await cuantas(p, 0);
    assert.equal(await p.evaluate((x) => window.modelo[x](), n), BIEN);
    // Después de corregir se puede seguir escribiendo, y deshacer.
    await p.keyboard.press('Meta+z');
    await p.waitForTimeout(100);
    const d = await p.evaluate((x) => window.modelo[x](), n);
    assert.ok(d !== BIEN, `deshacer: ${d}`);
  });
}

await prueba('el editor tinymce', '/editores', async (p) => {
  await p.evaluate(() => window.listo);
  const f = p.frames()[1];
  await f.focus('body');
  await hasta(async () => (await marcas(f)).length === 3, 'marcas');
  const m = (await marcas(f))[0];
  const caja = await p.locator('iframe').boundingBox();
  await p.mouse.click(caja.x + m.x + m.w / 2, caja.y + m.y - 6);
  await hasta(() => tarjeta(f), 'la tarjeta');
  await boton(f, 'mañana');
  await hasta(async () => (await p.evaluate(() => window.modelo.tinymce())).includes('mañana'), 'cambio');
});

await prueba('diccionario, ignorar y apagar una regla', '/campos', async (p) => {
  await p.fill('#area', 'La flurbacion y el arbol de españa. Otra flurbacion.');
  await p.focus('#area');
  await hasta(async () => (await marcas(p)).length >= 2, 'marcas');
  const n = (await marcas(p)).length;
  await p.evaluate(() => { document.querySelector('#area').setSelectionRange(17, 17); });
  await p.keyboard.press('Control+.');
  assert.match(await tarjeta(p), /árbol/);
  await boton(p, 'Añadir al diccionario');
  await cuantas(p, n - 1);
  await p.keyboard.press('Control+.');
  assert.match(await tarjeta(p), /España/);
  await boton(p, 'Apagar esta regla');
  await cuantas(p, n - 2);
  const a = await fondo.evaluate(() => chrome.storage.local.get());
  assert.deepEqual(a.palabras, ['arbol']);
  assert.deepEqual(a.reglas, { nombre: false });
  await p.fill('#area', 'Una cancion.');
  await cuantas(p, 1);
  await p.keyboard.press('Control+.');
  await boton(p, 'Ignorar');
  await cuantas(p, 0);
  const b = await fondo.evaluate(() => chrome.storage.local.get());
  assert.equal(b.ignorados.length, 1);
  assert.doesNotMatch(JSON.stringify(b.ignorados), /cancion/, 'no se guarda lo escrito');
});

await prueba('apagar una página y apagarlo todo', '/campos', async (p) => {
  await p.focus('#area');
  await cuantas(p, 3);
  assert.equal(await fondo.evaluate(async () => { const [t] = await chrome.tabs.query({ active: true, currentWindow: true }); return chrome.action.getBadgeText({ tabId: t.id }); }), '3');
  await fondo.evaluate(() => chrome.storage.local.set({ sitios: ['127.0.0.1'] }));
  await hasta(async () => !(await p.$('lucio-capa')), 'capa fuera');
  await fondo.evaluate(() => chrome.storage.local.set({ sitios: [] }));
  await cuantas(p, 3);
  await fondo.evaluate(() => chrome.storage.local.set({ encendido: false }));
  await hasta(async () => !(await p.$('lucio-capa')), 'capa fuera');
});

await prueba('un texto largo no frena la página', '/campos', async (p) => {
  const t = `${'El tren salió de la ciudad a las ocho y nadie dijo nada durante el viaje. '.repeat(900)}\nManana ire a la estacion.`;
  await p.fill('#area', t);
  await p.focus('#area');
  await p.waitForTimeout(1500);
  await p.evaluate(() => { const a = document.querySelector('#area'); a.setSelectionRange(a.value.length, a.value.length); window.t = []; let u = performance.now(); (function f() { const n = performance.now(); window.t.push(n - u); u = n; requestAnimationFrame(f); })(); });
  await p.keyboard.type(' Y aqui sigo escribiendo un rato.', { delay: 40 });
  const peor = await p.evaluate(() => Math.max(...window.t));
  console.log(`        ${t.length} letras; el cuadro más lento, ${Math.round(peor)} ms`);
  assert.ok(peor < 160, `${peor} ms`);
});

await prueba('la página de ajustes', `chrome-extension://${id}/ajustes.html`, async (p) => {
  await cuantas(p, 11).catch(() => undefined);
  const n = (await marcas(p)).length;
  assert.ok(n >= 8, `${n} marcas`);
  const tildes = async () => { await p.locator('label', { hasText: 'Tildes que faltan o sobran' }).click(); await p.evaluate(() => { scrollTo(0, 0); }); };
  await tildes();
  await hasta(async () => { const m = (await marcas(p)).length; return m > 0 && m < n; }, 'menos marcas');
  await tildes();
  await cuantas(p, n);
  await p.fill('#palabra', 'Vendra, estacion');
  await p.keyboard.press('Enter');
  await hasta(async () => (await p.locator('#palabras li').count()) === 2, 'palabras');
  await cuantas(p, n - 2);
  await p.locator('#palabras button').first().click();
  await cuantas(p, n - 1);
  await p.locator('#palabras button').first().click();
  await cuantas(p, n);
  await pulsa(p, 1);
  for (const [f, w, h, c] of [['claro', 1180, 900, 'light'], ['oscuro', 1180, 900, 'dark'], ['movil', 420, 800, 'light']]) {
    await p.emulateMedia({ colorScheme: c, reducedMotion: 'reduce' });
    await p.setViewportSize({ width: w, height: h });
    await p.waitForTimeout(400);
    await p.screenshot({ path: join(fotos, `ajustes-${f}.png`), fullPage: true });
    assert.equal(await p.evaluate(() => document.documentElement.scrollWidth > innerWidth), false, `se sale a lo ancho: ${f}`);
  }
});

await prueba('el menú', `chrome-extension://${id}/menu.html`, async (p) => {
  await p.setViewportSize({ width: 310, height: 330 });
  await hasta(() => p.locator('#encendido').isChecked(), 'encendido');
  await p.locator('label').first().click();
  await hasta(async () => (await fondo.evaluate(() => chrome.storage.local.get('encendido'))).encendido === false, 'apagado');
  assert.equal(await p.innerText('#estado'), 'Apagado');
  await p.locator('label').first().click();
  for (const c of ['light', 'dark']) {
    await p.emulateMedia({ colorScheme: c, reducedMotion: 'reduce' });
    await p.screenshot({ path: join(fotos, `menu-${c}.png`) });
  }
});

await nav.close();
web.cierra();
rmSync(perfil, { recursive: true, force: true });
console.log(`\n${bien} bien, ${mal.length} mal`);
process.exit(mal.length ? 1 : 0);
