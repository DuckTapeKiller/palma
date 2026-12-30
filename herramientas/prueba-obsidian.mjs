// Prueba el plugin en un Obsidian ya abierto con --remote-debugging-port=9223 sobre «6 — TestVault».
// node herramientas/prueba-obsidian.mjs <carpeta de capturas>
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';

const fotos = process.argv[2];
const t = (await (await fetch('http://127.0.0.1:9223/json')).json()).find((x) => x.url === 'app://obsidian.md/index.html');
const ws = new WebSocket(t.webSocketDebuggerUrl);
await new Promise((r) => { ws.onopen = r; });
let n = 0;
const esperan = new Map();
const errores = [];
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.method === 'Runtime.exceptionThrown') errores.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
  esperan.get(m.id)?.(m);
};
const cdp = (method, params = {}) => new Promise((r) => { n++; esperan.set(n, (m) => r(m.result ?? m)); ws.send(JSON.stringify({ id: n, method, params })); });
const js = async (f, ...a) => {
  const r = await cdp('Runtime.evaluate', { expression: `(${f})(...${JSON.stringify(a)})`, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
  return r.result.value;
};
const duerme = (ms) => new Promise((r) => { setTimeout(r, ms); });
const foto = async (x) => { writeFileSync(`${fotos}/obsidian-${x}.png`, Buffer.from((await cdp('Page.captureScreenshot')).data, 'base64')); };
const hasta = async (f, que) => { let u; for (let i = 0; i < 100; i++) { u = await f(); if (u) return u; await duerme(80); } assert.fail(`no llegó: ${que}`); };
const tecla = async (key, mods = 0, code = key) => { for (const type of ['keyDown', 'keyUp']) await cdp('Input.dispatchKeyEvent', { type, key, code, modifiers: mods, windowsVirtualKeyCode: { Enter: 13, Escape: 27, ArrowRight: 39, z: 90 }[key] ?? 0, ...(key === 'Enter' && type === 'keyDown' ? { text: '\r' } : {}) }); };
const marcas = () => js(() => [...document.querySelectorAll('.workspace-leaf.mod-active .lucio-marca')].map((m) => { const r = m.getBoundingClientRect(); return { t: m.textContent, x: r.x + r.width / 2, y: r.y + r.height / 2 }; }));
const palabras = async (...xs) => { let m; for (let i = 0; i < 100; i++) { m = (await marcas()).map((x) => x.t); if (m.join('|') === xs.join('|')) return; await duerme(80); } assert.deepEqual(m, xs); };
const pulsa = async (x, y) => { for (const type of ['mousePressed', 'mouseReleased']) await cdp('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 }); };
const texto = () => js(() => app.workspace.activeEditor.editor.getValue());
const pon = (x) => js((y) => { app.workspace.activeEditor.editor.setValue(y); }, x);

await cdp('Runtime.enable');
assert.equal(await js(() => app.vault.getName()), '6 — TestVault');
let mal = 0;
const prueba = async (nombre, f) => { try { await f(); console.log(`  bien  ${nombre}`); } catch (e) { mal++; console.log(`  MAL   ${nombre}: ${e.message.split('\n').slice(0, 14).join('\n        ')}`); await foto(`mal-${mal}`); } };

await js(async () => {
  if (!app.plugins.isEnabled()) await app.plugins.setEnable(true);
  await app.plugins.loadManifests();
  if (app.plugins.enabledPlugins.has('lucio')) await app.plugins.disablePluginAndSave('lucio');
  await app.plugins.enablePluginAndSave('lucio');
  if (!app.plugins.plugins.lucio) throw new Error('no se ha encendido');
  await app.plugins.plugins.lucio.cambia({ encendido: true, reglas: {}, palabras: [], ignorados: [] });
  const f = app.vault.getAbstractFileByPath('zz Lucio.md') ?? (await app.vault.create('zz Lucio.md', ''));
  await app.workspace.getLeaf(false).openFile(f, { state: { mode: 'source', source: false } });
  app.workspace.activeEditor.editor.focus();
});

const NOTA = '# Titulo de la nota\n\nUn enlace a [[Cancion de cuna]] y otro a [[Archivo|la cancion]].\n\n> [!note] Un arbol\n> Dentro hay **otra** cosa.\n\n- [ ] Comprar un camion #arbol/camion\n\n```\nestacion\n```\n\nHaber si vienes manana, la problema es `camion`.\n';
await prueba('subraya lo que toca y nada más', async () => {
  await pon(NOTA);
  await js(() => { app.workspace.activeEditor.editor.setCursor({ line: 13, ch: 0 }); });
  await palabras('Titulo', 'cancion', 'arbol', 'camion', 'Haber si', 'manana', 'la problema').catch(async (e) => { if (!/arbol/.test(e.message)) throw e; await palabras('Titulo', 'cancion', 'camion', 'Haber si', 'manana', 'la problema'); });
  await foto('nota');
});
await prueba('pulsar, corregir y deshacer', async () => {
  const m = (await marcas()).find((x) => x.t === 'manana');
  await pulsa(m.x, m.y);
  await hasta(() => js(() => document.querySelector('.lucio-tarjeta')?.innerText.includes('mañana')), 'la tarjeta');
  await duerme(200);
  await foto('tarjeta');
  assert.ok(await js(() => { const [a, b] = ['.lucio-tarjeta', '.workspace-leaf.mod-active .cm-editor'].map((x) => document.querySelector(x).getBoundingClientRect()); return a.left >= b.left && a.right <= b.right; }), 'la tarjeta se sale del panel');
  const b = await js(() => { const r = document.querySelector('.lucio-propuestas button').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; });
  await pulsa(...b);
  await hasta(async () => (await texto()).includes('vienes mañana,'), 'el cambio');
  assert.equal(await js(() => document.querySelector('.lucio-tarjeta')), null);
  await js(() => { app.workspace.activeEditor.editor.undo(); });
  assert.equal(await texto(), NOTA);
});
await prueba('la orden y el teclado', async () => {
  await pon('Un camion y una estacion.\n');
  await palabras('camion', 'estacion');
  await js(() => { app.workspace.activeEditor.editor.setCursor({ line: 0, ch: 0 }); });
  for (const w of ['camión', 'estación']) {
    await js(() => { app.commands.executeCommandById('lucio:siguiente'); });
    await hasta(() => js((x) => document.activeElement.textContent === x, w), `foco en ${w}`);
    await tecla('Enter');
    await hasta(async () => (await texto()).includes(w), w);
  }
  await palabras();
  await pon('Un camion.\n');
  await palabras('camion');
  await js(() => { app.commands.executeCommandById('lucio:siguiente'); });
  await hasta(() => js(() => document.activeElement.textContent === 'camión'), 'foco');
  await tecla('Escape');
  assert.equal(await js(() => document.querySelector('.lucio-tarjeta')), null);
  assert.ok(await js(() => app.workspace.activeEditor.editor.hasFocus()));
});
await prueba('no señala la palabra a medias', async () => {
  await pon('');
  await js(() => { app.workspace.activeEditor.editor.focus(); });
  await cdp('Input.insertText', { text: 'Voy a la estacion' });
  await duerme(700);
  assert.equal((await marcas()).length, 0);
  await palabras('estacion');
});
await prueba('diccionario, ignorar, apagar una regla y recuperarlo', async () => {
  await pon('Un flurbon, un camion en españa.\n');
  await palabras('camion', 'españa');
  const accion = async (cual, b) => { await js((c) => { app.workspace.activeEditor.editor.setCursor({ line: 0, ch: c }); app.commands.executeCommandById('lucio:siguiente'); }, cual); await js((x) => { [...document.querySelectorAll('.lucio-tarjeta button')].find((y) => y.textContent === x).click(); }, b); };
  await accion(17, 'Añadir al diccionario');
  await palabras('españa');
  await accion(27, 'Apagar esta regla');
  await palabras();
  assert.deepEqual(await js(async () => { await sleep(100); const { palabras, reglas } = JSON.parse(await app.vault.adapter.read('.obsidian/plugins/lucio/data.json')); return { palabras, reglas }; }), { palabras: ['camion'], reglas: { nombre: false } });
  await js(() => app.plugins.plugins.lucio.cambia({ palabras: [], reglas: {} }));
  await palabras('camion', 'españa');
  await accion(17, 'Ignorar');
  await palabras('españa');
  await js(() => app.plugins.plugins.lucio.cambia({ ignorados: [] }));
  await palabras('camion', 'españa');
});
await prueba('callar una nota y apagarlo todo', async () => {
  await js(async () => { app.commands.executeCommandById('lucio:nota'); });
  await hasta(async () => /lucio: false/.test(await texto()), 'la propiedad');
  await palabras();
  await js(() => { app.commands.executeCommandById('lucio:nota'); });
  await palabras('camion', 'españa');
  assert.ok(!/lucio/.test(await texto()));
  await js(() => { app.commands.executeCommandById('lucio:encender'); });
  await palabras();
  await js(() => { app.commands.executeCommandById('lucio:encender'); });
  await palabras('camion', 'españa');
  assert.equal(await js(() => [...document.querySelectorAll('.status-bar-item')].map((x) => x.textContent).find((x) => /^Lucio/.test(x))), 'Lucio: 2 avisos');
});
await prueba('propiedades mal escritas, editores cerrados y un hilo que se cae', async () => {
  await pon('---\nmal: [a\n---\n\nUn camion.\n');
  await palabras('camion');
  await js(async () => { await app.workspace.activeEditor.save?.(); await app.commands.executeCommandById('lucio:nota'); });
  await hasta(() => js(() => [...document.querySelectorAll('.notice')].some((x) => /mal escritas/.test(x.textContent))), 'el aviso de las propiedades');
  assert.ok((await texto()).includes('mal: [a'));
  const antes = await js(() => app.plugins.plugins.lucio.cuentas.size);
  await js(async () => { const h = app.workspace.getLeaf('tab'); await h.openFile(app.vault.getAbstractFileByPath('zz Lucio.md'), { state: { mode: 'source', source: false } }); await sleep(900); h.detach(); await sleep(500); });
  assert.equal(await js(() => app.plugins.plugins.lucio.cuentas.size), antes, 'el editor cerrado se queda guardado');
  await js(() => { const f = app.vault.getAbstractFileByPath('zz Lucio.md'); app.workspace.iterateAllLeaves((h) => { if (h.view.file === f) app.workspace.setActiveLeaf(h, { focus: true }); }); window.viejo = app.plugins.plugins.lucio.motor; window.viejo.hilo.onerror({ message: 'prueba' }); });
  await duerme(60);
  assert.deepEqual((await marcas()).map((x) => x.t), ['camion'], 'los avisos se quedan');
  await hasta(() => js(() => { const m = app.plugins.plugins.lucio.motor; return !!m && m !== window.viejo; }), 'otro hilo sin tener que escribir');
  await duerme(1500);
  await palabras('camion');
  await pon('Otra cancion.\n');
  await palabras('cancion');
  await pon('Un problema de\nde las casas y un camion.\n');
  await palabras('camion');
  await pon('Un camion en españa.\n');
  await palabras('camion', 'españa');
});
await prueba('una nota larga no frena la escritura', async () => {
  await pon(`${'El tren salió de la ciudad a las ocho y nadie dijo nada durante el viaje. '.repeat(20)}\n\n`.repeat(60) + 'Un camion.\n');
  await js(() => { const e = app.workspace.activeEditor.editor; e.setCursor({ line: e.lastLine(), ch: 0 }); window.t = []; let u = performance.now(); window.para = false; (function f() { const x = performance.now(); window.t.push(x - u); u = x; if (!window.para) requestAnimationFrame(f); })(); });
  for (const c of 'Aqui sigo escribiendo sin parar un rato mas') { await cdp('Input.insertText', { text: c }); await duerme(30); }
  await palabras('camion', 'Aqui', 'mas').catch(async () => palabras('camion', 'Aqui'));
  const [peor, largo] = await js(() => { window.para = true; return [Math.max(...window.t), app.workspace.activeEditor.editor.getValue().length]; });
  console.log(`        ${largo} letras; el cuadro más lento, ${Math.round(peor)} ms`);
  assert.ok(peor < 250, `${peor} ms`);
});
await prueba('la página de ajustes', async () => {
  await js(() => { app.setting.open(); app.setting.openTabById('lucio'); });
  await duerme(700);
  const x = await js(() => (app.setting.win ?? window).document.querySelector('.vertical-tab-content')?.innerText ?? '');
  for (const y of ['Revisar lo que escribo', 'Tildes que faltan o sobran', 'Tu diccionario', 'Avisos ignorados']) assert.ok(x.includes(y), y);
  const v = (await (await fetch('http://127.0.0.1:9223/json')).json()).find((z) => /^(Settings|Ajustes|Opciones|Configuración)/.test(z.title));
  if (v) {
    const w = new WebSocket(v.webSocketDebuggerUrl);
    await new Promise((r) => { w.onopen = r; });
    const d = await new Promise((r) => { w.onmessage = (e) => r(JSON.parse(e.data)); w.send(JSON.stringify({ id: 1, method: 'Page.captureScreenshot' })); });
    writeFileSync(`${fotos}/obsidian-ajustes.png`, Buffer.from(d.result.data, 'base64'));
    w.close();
  } else await foto('ajustes');
  await js(() => { app.setting.close(); });
});
await prueba('se apaga sin dejar nada', async () => {
  await js(() => app.plugins.disablePluginAndSave('lucio'));
  await duerme(300);
  assert.equal(await js(() => document.querySelectorAll('.lucio-marca, .lucio-tarjeta').length), 0);
  await js(() => app.plugins.enablePluginAndSave('lucio'));
});
const suyos = errores.filter((e) => /lucio/i.test(e));
if (suyos.length) { mal++; console.log('  MAL   errores en la consola:', suyos.slice(0, 3)); }
await js(async () => { await app.vault.delete(app.vault.getAbstractFileByPath('zz Lucio.md'), true); });
ws.close();
console.log(mal ? `${mal} mal` : 'todo bien');
process.exit(mal ? 1 : 0);
