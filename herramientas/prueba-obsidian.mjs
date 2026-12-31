// Prueba el plugin en un Obsidian ya abierto con --remote-debugging-port=9223 (u otro, en PUERTO) sobre un vault de pruebas que se llame «6 — TestVault» (u otro, en VAULT).
// node herramientas/prueba-obsidian.mjs <carpeta de capturas>
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const fotos = process.argv[2];
const PUERTO = process.env.PUERTO ?? '9223';
const t = (await (await fetch(`http://127.0.0.1:${PUERTO}/json`)).json()).find((x) => x.url === 'app://obsidian.md/index.html');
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
const marcas = () => js(() => [...document.querySelectorAll('.workspace-leaf.mod-active .palma-marca')].map((m) => { const r = m.getBoundingClientRect(); return { t: m.textContent, x: r.x + r.width / 2, y: r.y + r.height / 2 }; }));
const palabras = async (...xs) => { let m; for (let i = 0; i < 100; i++) { m = (await marcas()).map((x) => x.t); if (m.join('|') === xs.join('|')) return; await duerme(80); } assert.deepEqual(m, xs); };
const pulsa = async (x, y) => { for (const type of ['mousePressed', 'mouseReleased']) await cdp('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 }); };
const texto = () => js(() => app.workspace.activeEditor.editor.getValue());
const pon = (x) => js((y) => { app.workspace.activeEditor.editor.setValue(y); }, x);

await cdp('Runtime.enable');
assert.equal(await js(() => app.vault.getName()), process.env.VAULT ?? '6 — TestVault');
let mal = 0;
const prueba = async (nombre, f) => { try { await f(); console.log(`  bien  ${nombre}`); } catch (e) { mal++; console.log(`  MAL   ${nombre}: ${e.message.split('\n').slice(0, 14).join('\n        ')}`); await foto(`mal-${mal}`); } };

await js(async () => {
  if (!app.plugins.isEnabled()) await app.plugins.setEnable(true);
  await app.plugins.loadManifests();
  if (app.plugins.enabledPlugins.has('palma')) await app.plugins.disablePluginAndSave('palma');
  await app.plugins.enablePluginAndSave('palma');
  if (!app.plugins.plugins.palma) throw new Error('no se ha encendido');
  await app.plugins.plugins.palma.cambia({ encendido: true, es: true, en: true, dialecto: 'GB', variedad: 'ES', comillas: 'angulares', interfaz: 'es', reglas: {}, palabras: [], ignorados: [] });
  const f = app.vault.getAbstractFileByPath('zz Palma.md') ?? (await app.vault.create('zz Palma.md', ''));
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
  await hasta(() => js(() => document.querySelector('.palma-tarjeta')?.innerText.includes('mañana')), 'la tarjeta');
  await duerme(200);
  await foto('tarjeta');
  assert.ok(await js(() => { const [a, b] = ['.palma-tarjeta', '.workspace-leaf.mod-active .cm-editor'].map((x) => document.querySelector(x).getBoundingClientRect()); return a.left >= b.left && a.right <= b.right; }), 'la tarjeta se sale del panel');
  assert.ok(await js(() => document.querySelector('.palma-dice').getBoundingClientRect().width > 200), 'el mensaje no cabe a lo ancho');
  const b = await js(() => { const r = document.querySelector('.palma-propuestas button').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; });
  await pulsa(...b);
  await hasta(async () => (await texto()).includes('vienes mañana,'), 'el cambio');
  assert.equal(await js(() => document.querySelector('.palma-tarjeta')), null);
  await js(() => { app.workspace.activeEditor.editor.undo(); });
  assert.equal(await texto(), NOTA);
});
await prueba('la orden y el teclado', async () => {
  await pon('Un camion y una estacion.\n');
  await palabras('camion', 'estacion');
  await js(() => { app.workspace.activeEditor.editor.setCursor({ line: 0, ch: 0 }); });
  for (const w of ['camión', 'estación']) {
    await js(() => { app.commands.executeCommandById('palma:siguiente'); });
    await hasta(() => js((x) => document.activeElement.textContent === x, w), `foco en ${w}`);
    await tecla('Enter');
    await hasta(async () => (await texto()).includes(w), w);
  }
  await palabras();
  await pon('Un camion.\n');
  await palabras('camion');
  await js(() => { app.commands.executeCommandById('palma:siguiente'); });
  await hasta(() => js(() => document.activeElement.textContent === 'camión'), 'foco');
  await tecla('Escape');
  assert.equal(await js(() => document.querySelector('.palma-tarjeta')), null);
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
  await pon('Un amigo mío, un camion en españa.\n');
  await palabras('camion', 'españa');
  const accion = async (cual, b) => { await js((c) => { app.workspace.activeEditor.editor.setCursor({ line: 0, ch: c }); app.commands.executeCommandById('palma:siguiente'); }, cual); await js((x) => { [...document.querySelectorAll('.palma-tarjeta button')].find((y) => y.textContent === x).click(); }, b); };
  await accion(19, 'Añadir al diccionario');
  await palabras('españa');
  await accion(29, 'Apagar esta regla');
  await palabras();
  assert.deepEqual(await js(async () => { await sleep(100); const { palabras, reglas } = JSON.parse(await app.vault.adapter.read('.obsidian/plugins/palma/data.json')); return { palabras, reglas }; }), { palabras: ['camion'], reglas: { nombre: false } });
  await js(() => app.plugins.plugins.palma.cambia({ palabras: [], reglas: {} }));
  await palabras('camion', 'españa');
  await accion(19, 'Ignorar');
  await palabras('españa');
  await js(() => app.plugins.plugins.palma.cambia({ ignorados: [] }));
  await palabras('camion', 'españa');
});
await prueba('las dos lenguas en una nota', async () => {
  await pon('# Notas\n\nAyer hable con tu hermano. I recieved your **mesage** yesterday.\n\nWe would of gone with him.\n');
  await palabras('hable', 'recieved', 'mesage', 'would of');
  const m = (await marcas())[1];
  await pulsa(m.x, m.y);
  await hasta(() => js(() => /^Spelling\s+“recieved” is not in the British[^]*Add to dictionary\s+Ignore\s+Turn off this rule/i.test(document.querySelector('.palma-tarjeta')?.innerText ?? '')), 'la tarjeta inglesa');
  await foto('ingles');
  await js(() => { [...document.querySelectorAll('.palma-tarjeta button')].find((x) => x.textContent === 'received').click(); });
  await palabras('hable', 'mesage', 'would of');
  await js(() => app.plugins.plugins.palma.cambia({ en: false }));
  await palabras('hable');
  await js(() => app.plugins.plugins.palma.cambia({ en: true, es: false }));
  await palabras('mesage', 'would of');
  await js(() => app.plugins.plugins.palma.cambia({ es: true }));
  await palabras('hable', 'mesage', 'would of');
  await pon('Un camion en españa.\n');
  await palabras('camion', 'españa');
});
await prueba('el español de cada país y la interfaz en inglés', async () => {
  await pon('Si tenés tiempo, trae el video.\n');
  await palabras('tenés', 'video');
  await js(() => app.plugins.plugins.palma.cambia({ variedad: 'RP' }));
  await palabras();
  await js(() => app.plugins.plugins.palma.cambia({ variedad: 'ES', interfaz: 'en' }));
  await palabras('tenés', 'video');
  assert.deepEqual(await js(() => [document.querySelector('.palma-barra').textContent, document.querySelector('.palma-barra').getAttribute('aria-label'), app.commands.commands['palma:siguiente'].name]), ['2 corrections', 'Palma, Spanish and English checker', 'Palma: Go to the next correction']);
  await js(() => { app.setting.open(); app.setting.openTabById('palma'); });
  const x = await hasta(() => js(() => { const y = (app.setting.win ?? window).document.querySelector('.vertical-tab-content')?.innerText ?? ''; return y.includes('The Spanish you write') ? y : ''; }), 'los ajustes en inglés');
  for (const y of ['Check what I write', 'From Spain', 'British', 'Missing or unnecessary accents', 'Your dictionary', 'Contribute on GitHub', 'Ko-fi']) assert.ok(x.includes(y), y);
  await foto('ajustes');
  await js(() => { [...(app.setting.win ?? window).document.querySelectorAll('.vertical-tab-content button')].find((y) => y.textContent === 'Español').click(); });
  await hasta(() => js(() => ((app.setting.win ?? window).document.querySelector('.vertical-tab-content')?.innerText ?? '').includes('Español que escribes')), 'los ajustes en español');
  await js(() => { app.setting.close(); });
  assert.equal(await js(() => app.commands.commands['palma:siguiente'].name), 'Palma: Corregir el siguiente aviso');
  await pon('Un camion en españa.\n');
  await palabras('camion', 'españa');
});
await prueba('las comillas se cambian las dos y se deshacen de una vez', async () => {
  await pon('Dijo "vamos a casa" y se fue.\n');
  await palabras('"', '"');
  for (const cual of [5, 18]) {
    await js((c) => { app.workspace.activeEditor.editor.setCursor({ line: 0, ch: c }); app.commands.executeCommandById('palma:siguiente'); }, cual);
    await hasta(() => js(() => !!document.querySelector('.palma-primera')), 'la tarjeta');
    if (cual === 5) await foto('comillas');
    await js(() => { document.querySelector('.palma-primera').click(); });
    await palabras();
    assert.match(await texto(), /^Dijo «vamos a casa» y se fue\./);
    await js(() => { app.workspace.activeEditor.editor.undo(); });
    await palabras('"', '"');
  }
  await js(() => app.plugins.plugins.palma.cambia({ comillas: 'inglesas' }));
  await palabras();
  await js(() => app.plugins.plugins.palma.cambia({ comillas: 'angulares' }));
  await palabras('"', '"');
  await js(() => { app.commands.executeCommandById('palma:siguiente'); [...document.querySelectorAll('.palma-tarjeta button')].find((x) => x.textContent === 'Ignorar').click(); });
  await palabras();
  await js(() => app.plugins.plugins.palma.cambia({ ignorados: [] }));
  await pon('Un camion en españa.\n');
  await palabras('camion', 'españa');
});
await prueba('callar una nota y apagarlo todo', async () => {
  await js(async () => { app.commands.executeCommandById('palma:nota'); });
  await hasta(async () => /palma: false/.test(await texto()), 'la propiedad');
  await palabras();
  await js(() => { app.commands.executeCommandById('palma:nota'); });
  await palabras('camion', 'españa');
  assert.ok(!/palma/.test(await texto()));
  await js(() => { app.commands.executeCommandById('palma:encender'); });
  await palabras();
  await js(() => { app.commands.executeCommandById('palma:encender'); });
  await palabras('camion', 'españa');
  assert.equal(await js(() => [...document.querySelectorAll('.status-bar-item')].map((x) => x.textContent).find((x) => /avisos?$/.test(x))), '2 avisos');
});
await prueba('propiedades mal escritas, editores cerrados y un hilo que se cae', async () => {
  await pon('---\nmal: [a\n---\n\nUn camion.\n');
  await palabras('camion');
  await js(async () => { await app.workspace.activeEditor.save?.(); await app.commands.executeCommandById('palma:nota'); });
  await hasta(() => js(() => [...document.querySelectorAll('.notice')].some((x) => /mal escritas/.test(x.textContent))), 'el aviso de las propiedades');
  assert.ok((await texto()).includes('mal: [a'));
  const antes = await js(() => app.plugins.plugins.palma.cuentas.size);
  await js(async () => { const h = app.workspace.getLeaf('tab'); await h.openFile(app.vault.getAbstractFileByPath('zz Palma.md'), { state: { mode: 'source', source: false } }); await sleep(900); h.detach(); await sleep(500); });
  assert.equal(await js(() => app.plugins.plugins.palma.cuentas.size), antes, 'el editor cerrado se queda guardado');
  await js(() => { const f = app.vault.getAbstractFileByPath('zz Palma.md'); app.workspace.iterateAllLeaves((h) => { if (h.view.getViewType() === 'markdown' && h.view.file === f) app.workspace.setActiveLeaf(h, { focus: true }); }); window.viejo = app.plugins.plugins.palma.motor; window.viejo.hilo.onerror({ message: 'prueba' }); });
  await duerme(60);
  assert.deepEqual((await marcas()).map((x) => x.t), ['camion'], 'los avisos se quedan');
  await hasta(() => js(() => { const m = app.plugins.plugins.palma.motor; return !!m && m !== window.viejo; }), 'otro hilo sin tener que escribir');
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
  await js(() => { const e = app.workspace.activeEditor.editor; e.setCursor({ line: e.lastLine(), ch: 0 }); window.t = []; let u = performance.now(); window.para = false; (function f() { const x = performance.now(); window.t.push(x - u); u = x; if (!window.para) setTimeout(f, 4); })(); });
  for (const c of 'Aqui sigo escribiendo sin parar un rato mas') { await cdp('Input.insertText', { text: c }); await duerme(30); }
  await palabras('camion', 'Aqui', 'mas').catch(async () => palabras('camion', 'Aqui'));
  const [peor, largo] = await js(() => { window.para = true; return [Math.max(...window.t), app.workspace.activeEditor.editor.getValue().length]; });
  console.log(`        ${largo} letras; la parada más larga, ${Math.round(peor)} ms`);
  assert.ok(peor < 250, `${peor} ms`);
});
await prueba('la página de ajustes', async () => {
  await js(() => { app.setting.open(); app.setting.openTabById('palma'); });
  const x = await hasta(() => js(() => (app.setting.win ?? window).document.querySelector('.vertical-tab-content')?.innerText ?? ''), 'la página de ajustes');
  for (const y of ['Revisar lo que escribo', 'Corregir inglés', 'Inglés que escribes', 'Español que escribes', 'Idioma de Palma', 'Modelos para revisar a fondo', 'Tildes que faltan o sobran', 'Más tildes que dependen de la frase', 'Tu diccionario', 'Avisos ignorados']) assert.ok(x.includes(y), y);
  const v = (await (await fetch(`http://127.0.0.1:${PUERTO}/json`)).json()).find((z) => /^(Settings|Ajustes|Opciones|Configuración)/.test(z.title));
  if (v) {
    const w = new WebSocket(v.webSocketDebuggerUrl);
    await new Promise((r) => { w.onopen = r; });
    const d = await new Promise((r) => { w.onmessage = (e) => r(JSON.parse(e.data)); w.send(JSON.stringify({ id: 1, method: 'Page.captureScreenshot' })); });
    writeFileSync(`${fotos}/obsidian-ajustes.png`, Buffer.from(d.result.data, 'base64'));
    w.close();
  } else await foto('ajustes');
  await js(() => { app.setting.close(); });
});
const panel = () => js(() => { const c = document.querySelector('.palma-panel'); return c && { cuenta: c.querySelector('.palma-cuenta').textContent, pie: c.querySelector('.palma-lectura').textContent, filas: [...c.querySelectorAll('li')].map((l) => ({ palabra: l.querySelector('mark').textContent, posible: !!l.querySelector('.palma-posible'), propuestas: [...l.querySelectorAll('.palma-primera, .palma-otra')].map((b) => b.textContent) })) }; });
const enPanel = (w, sel) => js((x, q) => { [...document.querySelectorAll('.palma-panel li')].find((l) => l.querySelector('mark').textContent === x).querySelector(q).click(); }, w, sel);
await prueba('el panel de la revisión a fondo', async () => {
  await js(() => app.plugins.plugins.palma.quitaModelos());
  await pon('Manana iremos al cine. Llevo el autoplay puesto.\n\nMi arte se centra el la divulgación. Las operadoras telefónicos no dan la información.\n');
  const antes = (await hasta(async () => { const m = await marcas(); return m.length ? m : null; }, 'los subrayados')).length;
  await js(() => { app.commands.executeCommandById('palma:a-fondo'); });
  const v = await hasta(async () => { const x = await panel(); return x?.filas.some((f) => f.posible) && /descarga una sola vez de GitHub/.test(x.pie) ? x : null; }, 'el panel');
  assert.ok(v.filas.some((f) => f.palabra === 'Manana' && !f.posible && f.propuestas[0] === 'Mañana'), JSON.stringify(v));
  assert.equal((await marcas()).length, antes, 'lo dudoso no se subraya');
  await foto('panel');
  await enPanel('Manana', '.palma-primera');
  await hasta(async () => (await texto()).startsWith('Mañana'), 'la corrección');
  await hasta(async () => !(await panel()).filas.some((f) => f.palabra === 'Manana'), 'que se vaya');
  await enPanel('autoplay', '.palma-ignora');
  await hasta(async () => !(await panel()).filas.some((f) => f.palabra === 'autoplay'), 'que se ignore');
});
const MODELOS = Object.fromEntries(['es', 'en'].map((l) => [l, new URL(`../datos/palma-modelo-${l}-1.bin`, import.meta.url)]));
await prueba('los modelos pequeños en Obsidian', async () => {
  const abre = (f, corta) => js(async (x, n) => { const b = require('fs').readFileSync(x); await app.plugins.plugins.palma.abreModelo(new File([n ? b.subarray(0, n) : b], 'modelo.bin')); }, f, corta);
  await abre(fileURLToPath(MODELOS.es), 1000);
  await hasta(() => js(() => [...document.querySelectorAll('.notice')].some((x) => /no es ninguno de los modelos/.test(x.textContent))), 'el aviso de que no vale');
  await abre(fileURLToPath(MODELOS.es));
  const v = await hasta(async () => { const x = await panel(); return x.filas.some((f) => f.palabra === 'telefónicos') ? x : null; }, 'lo que lee el modelo');
  assert.ok(v.filas.some((f) => f.palabra === 'el' && f.posible && f.propuestas[0] === 'en'), JSON.stringify(v));
  await hasta(async () => (await panel()).pie === '', 'que acabe');
  await foto('panel-modelo');
  await enPanel('telefónicos', '.palma-primera');
  await hasta(async () => (await texto()).includes('operadoras telefónicas'), 'la corrección');
  // Con inglés en la nota se ofrece el suyo, y se añade al español.
  await pon('Las operadoras telefónicos no dan la información.\n\nHer brother is much taller that my sister. He walked to the station with his brother.\n');
  await hasta(async () => { const x = await panel(); return /en el inglés.*\(66 MB\)/.test(x.pie) && x.filas.some((f) => f.palabra === 'telefónicos'); }, 'la oferta del inglés');
  await foto('panel-oferta-en');
  await abre(fileURLToPath(MODELOS.en));
  await hasta(async () => { const x = await panel(); return x.pie === '' && x.filas.some((f) => f.palabra === 'that' && f.posible && f.propuestas[0] === 'than') && x.filas.some((f) => f.palabra === 'telefónicos'); }, 'lo que leen los dos');
  await foto('panel-modelo-en');
  // Mientras el modelo lee una nota larga, se puede escribir.
  const frase = (i) => `El tren número ${i} salió de la ciudad a las ocho y nadie dijo nada durante el viaje hasta la frontera. `;
  await pon(`${Array.from({ length: 150 }, (_, i) => frase(i) + (i % 5 === 4 ? '\n\n' : '')).join('')}Un camion.\n`);
  await hasta(async () => /Leyendo frase a frase/.test((await panel()).pie), 'que vaya leyendo');
  await foto('panel-leyendo');
  await js(() => { const e = app.workspace.activeEditor.editor; const c = { line: e.lastLine(), ch: 0 }; e.setCursor(c); e.scrollIntoView({ from: c, to: c }); });
  await palabras('camion');
  assert.match((await panel()).pie, /Leyendo/);
  const t0 = Date.now();
  await js(() => { const e = app.workspace.activeEditor.editor; e.setCursor({ line: e.lastLine(), ch: 0 }); e.focus(); });
  await cdp('Input.insertText', { text: 'Otra cancion. ' });
  await palabras('camion', 'cancion');
  console.log(`        el subrayado, con el modelo leyendo, tarda ${Date.now() - t0} ms`);
  await js(() => app.plugins.plugins.palma.quitaModelos());
  await hasta(async () => /descarga una sola vez de GitHub/.test((await panel()).pie), 'que se vuelva a ofrecer');
  await js(() => { app.workspace.getLeavesOfType('palma-a-fondo').forEach((h) => h.detach()); });
  await js(() => app.plugins.plugins.palma.cambia({ ignorados: [] }));
  await pon('Un camion en españa.\n');
  await palabras('camion', 'españa');
});
await prueba('el panel calla cuando debe', async () => {
  await js(async (x) => { await app.plugins.plugins.palma.quitaModelos(); await app.plugins.plugins.palma.abreModelo(new File([require('fs').readFileSync(x)], 'modelo.bin')); }, fileURLToPath(MODELOS.es));
  const nota = `${Array.from({ length: 200 }, (_, i) => `Aquel barco número ${i} salió del puerto a las nueve y nadie supo nada hasta la primavera. ${i % 5 === 4 ? '\n\n' : ''}`).join('')}Un camion.\n\nThe manager gave them some advice on how to write the letter. He walked to the station with his brother.\n`;
  await pon(nota);
  await js(() => { app.commands.executeCommandById('palma:a-fondo'); });
  // El botón de descargar es siempre el mismo mientras se lee: así no pierde el foco.
  await hasta(async () => /Leyendo.*GitHub/.test((await panel()).pie), 'que lea y ofrezca');
  await js(() => { window.boton = document.querySelector('.palma-lectura button'); window.boton.focus(); });
  const pie = (await panel()).pie;
  await hasta(async () => (await panel()).pie !== pie, 'que siga leyendo');
  assert.equal(await js(() => document.activeElement === window.boton && window.boton.isConnected), true);
  await js(() => { app.workspace.setActiveLeaf(app.workspace.getLeavesOfType('markdown').find((h) => h.view.file?.name === 'zz Palma.md'), { focus: true }); });
  await js(() => app.plugins.plugins.palma.cambia({ encendido: false }));
  assert.deepEqual(await panel(), { cuenta: 'Palma está apagada.', pie: '', filas: [] });
  await duerme(700);
  assert.deepEqual((await panel()).filas, []);
  await js(() => app.plugins.plugins.palma.cambia({ encendido: true }));
  await hasta(async () => (await panel()).filas.some((f) => f.palabra === 'camion'), 'que vuelva');
  await pon(`---\npalma: false\n---\n${nota}`);
  await hasta(async () => (await panel()).cuenta === 'Palma no revisará esta nota.' && (await panel()).filas.length === 0, 'que calle en esta nota');
  await pon(nota.replaceAll('barco', 'carro'));
  await hasta(async () => /Leyendo/.test((await panel()).pie), 'que lea otra vez');
  // Cerrar la nota mientras se lee deja el panel vacío.
  await js(async () => { const h = app.workspace.getLeaf(false); await h.setViewState({ type: 'empty' }); });
  await duerme(1500);
  assert.deepEqual(await panel(), { cuenta: 'Abre una nota para revisarla.', pie: '', filas: [] });
  await js(async () => {
    await app.workspace.getLeaf(false).openFile(app.vault.getAbstractFileByPath('zz Palma.md'), { state: { mode: 'source', source: false } });
    app.workspace.activeEditor.editor.focus();
    await app.plugins.plugins.palma.quitaModelos();
    app.workspace.getLeavesOfType('palma-a-fondo').forEach((h) => h.detach());
  });
  await pon('Un camion en españa.\n');
  await palabras('camion', 'españa');
});
await prueba('se apaga sin dejar nada', async () => {
  await js(() => app.plugins.disablePluginAndSave('palma'));
  await duerme(300);
  assert.equal(await js(() => document.querySelectorAll('.palma-marca, .palma-tarjeta').length), 0);
  await js(() => app.plugins.enablePluginAndSave('palma'));
});
const suyos = errores.filter((e) => /palma/i.test(e));
if (suyos.length) { mal++; console.log('  MAL   errores en la consola:', suyos.slice(0, 3)); }
await js(async () => { await app.vault.delete(app.vault.getAbstractFileByPath('zz Palma.md'), true); });
ws.close();
console.log(mal ? `${mal} mal` : 'todo bien');
process.exit(mal ? 1 : 0);
