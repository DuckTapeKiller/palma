// Palma en un Chrome de verdad: node build.mjs --pruebas && node test/e2e.mjs [parte de un nombre]. Con PARTE=0/3, 1/3 y 2/3 se reparten en tres a la vez.
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';
import { chrome } from './chrome.mjs';
import { servidor, TEXTO } from './servidor.mjs';

const ext = fileURLToPath(new URL('../dist-pruebas/chrome', import.meta.url));
const fotos = fileURLToPath(new URL('../capturas/', import.meta.url));
const perfil = mkdtempSync(join(tmpdir(), 'palma-'));
const web = await servidor();
const nav = await chromium.launchPersistentContext(perfil, { executablePath: chrome(), headless: true, channel: undefined, viewport: { width: 900, height: 800 }, reducedMotion: 'reduce', args: [`--disable-extensions-except=${ext}`, `--load-extension=${ext}`, '--use-mock-keychain', '--headless=new'], ignoreDefaultArgs: ['--disable-extensions'] });
const fondo = nav.serviceWorkers()[0] ?? (await nav.waitForEvent('serviceworker'));
const id = fondo.url().split('/')[2];
const solo = process.argv[2];
const [parte, partes] = (process.env.PARTE ?? '0/1').split('/').map(Number);
let van = 0;
let bien = 0;
const mal = [];

/** Los subrayados que hay pintados. */
const marcas = (p) => p.evaluate(() => [...(document.querySelector('palma-capa')?.shadowRoot.querySelectorAll('.marca') ?? [])].map((m) => { const r = m.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, c: m.className }; }));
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
const tarjeta = (p) => p.evaluate(() => { const t = document.querySelector('palma-capa')?.shadowRoot.querySelector('.tarjeta:not(.ventanita)'); return t && !t.hidden ? t.innerText : ''; });
/** Pulsa de verdad, con el ratón: Palma no atiende los clics fingidos. Sin texto, la primera propuesta. */
async function boton(p, texto) {
  // Lo que se guarda no atiende un clic dado sin tiempo de leer.
  if (texto) await new Promise((r) => setTimeout(r, 400));
  const c = await p.evaluate((t) => { const r = [...document.querySelector('palma-capa').shadowRoot.querySelectorAll('.tarjeta:not(.ventanita) button')].find((b) => !t || b.textContent === t).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }, texto);
  const m = p.frameElement ? await (await p.frameElement()).boundingBox() : { x: 0, y: 0 };
  await (p.page?.() ?? p).mouse.click(c[0] + m.x, c[1] + m.y);
}

async function prueba(nombre, ruta, f) {
  if ((solo && !nombre.includes(solo)) || van++ % partes !== parte) return;
  await fondo.evaluate(async () => { await chrome.storage.local.clear(); await chrome.storage.local.set({ interfaz: 'es' }); });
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

const BIEN = 'Hola, Ana, mañana iré a la estación con mi hermano.';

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
    await boton(p);
    await p.waitForTimeout(200);
  }
  assert.equal((await p.innerText('#gmail')).replace(/\u00a0/g, ' ').replace(/\n+/g, '\n'), 'Hola, Ana:\nMañana iré a la estación con mi hermano.\nUn camion grande y un árbol.\nFirma: camion');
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
  const b = await p.evaluate(() => { const r = document.querySelector('palma-capa').shadowRoot.querySelector('.propuestas button').getBoundingClientRect(); return [r.x + 5, r.y + 5]; });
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
  const e = await p.evaluate(() => { const s = document.querySelector('palma-capa').shadowRoot; return [getComputedStyle(s.querySelector('.tarjeta')).position, getComputedStyle(s.querySelector('.marca')).backgroundImage.slice(0, 15)]; });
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
  await hasta(async () => !(await p.$('palma-capa')), 'capa fuera');
  await fondo.evaluate(() => chrome.storage.local.set({ sitios: [] }));
  await cuantas(p, 3);
  await fondo.evaluate(() => chrome.storage.local.set({ encendido: false }));
  await hasta(async () => !(await p.$('palma-capa')), 'capa fuera');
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

await prueba('un editor grande no frena la página', '/campos', async (p) => {
  await p.evaluate(() => { document.querySelector('#simple').innerHTML = '<p>El <b>tren</b> salió de la <i>ciudad</i> a las ocho y nadie dijo nada durante el viaje.</p>'.repeat(900) + '<p>Manana ire a la estacion.</p>'; });
  await p.focus('#simple');
  await p.waitForTimeout(2500);
  await p.evaluate(() => { const e = document.querySelector('#simple'); getSelection().setPosition(e.lastChild, 1); window.t = []; let u = performance.now(); (function f() { const n = performance.now(); window.t.push(n - u); u = n; requestAnimationFrame(f); })(); });
  await p.keyboard.type(' Y aqui sigo escribiendo un rato.', { delay: 40 });
  await p.mouse.move(200, 400);
  for (let i = 0; i < 20; i++) { await p.mouse.wheel(0, 60); await p.waitForTimeout(16); }
  const [peor, medio] = await p.evaluate(() => [Math.max(...window.t), window.t.reduce((a, b) => a + b) / window.t.length]);
  console.log(`        900 párrafos; el cuadro más lento, ${Math.round(peor)} ms; de media, ${Math.round(medio)} ms`);
  assert.ok(peor < 200, `${peor} ms`);
});

await prueba('una página no puede fingir teclas ni clics', '/campos', async (p) => {
  await p.focus('#area');
  await cuantas(p, 3);
  const [m] = await marcas(p);
  const visto = await p.evaluate(({ x, y }) => {
    const a = document.querySelector('#area');
    const libre = a.dispatchEvent(new KeyboardEvent('keydown', { key: '.', ctrlKey: true, bubbles: true, cancelable: true }));
    a.dispatchEvent(new MouseEvent('click', { clientX: x, clientY: y, detail: 1, bubbles: true, composed: true }));
    return libre;
  }, { x: m.x + m.w / 2, y: m.y - 6 });
  assert.equal(visto, true, 'la tecla fingida se atendió');
  assert.equal(await tarjeta(p), '');
  // Con la capa transparente, un clic de verdad tampoco vale.
  await pulsa(p, 0);
  await p.evaluate(() => { document.querySelector('palma-capa').style.setProperty('opacity', '0', 'important'); });
  await boton(p, 'Añadir al diccionario');
  await p.waitForTimeout(300);
  assert.deepEqual(await fondo.evaluate(() => chrome.storage.local.get('palabras')), {});
});

await prueba('no recorta, no borra lo oculto y no corrige donde no toca', '/campos', async (p) => {
  await p.evaluate(() => { const a = document.querySelector('#area'); a.value = 'Hay aveces'; a.maxLength = 10; });
  await p.focus('#area');
  await cuantas(p, 1);
  await pulsa(p, 0);
  await boton(p, 'a veces');
  await hasta(async () => (await tarjeta(p)).includes('no ha dejado'), 'la nota');
  assert.equal(await p.inputValue('#area'), 'Hay aveces');
  await p.keyboard.press('Escape');
  await p.evaluate(() => { document.querySelector('#area').value = ''; });
  await cuantas(p, 0);
  await p.evaluate(() => { document.querySelector('#simple').innerHTML = 'Una can<span id="marca" style="display:none">x</span>cion y una cancion.'; });
  await p.focus('#simple');
  await cuantas(p, 1);
  await pulsa(p, 0);
  await boton(p, 'canción');
  await cuantas(p, 0);
  assert.equal(await p.locator('#marca').count(), 1, 'la marca oculta sigue');
  // Se acepta y, antes de que llegue el cambio, el foco pasa a otro campo.
  await p.evaluate(() => { document.querySelector('#simple').textContent = 'Otra cancion.'; });
  await cuantas(p, 1);
  await pulsa(p, 0);
  await p.evaluate(() => { document.querySelector('#simple').addEventListener('focus', () => undefined); const s = document.querySelector('#simple'); document.addEventListener('selectionchange', () => { if (String(getSelection()) === 'cancion') document.querySelector('#titulo').focus(); }); s.focus(); });
  const titulo = await p.inputValue('#titulo');
  await boton(p, 'canción');
  await p.waitForTimeout(400);
  assert.equal(await p.inputValue('#titulo'), titulo);
  assert.equal(await p.innerText('#simple'), 'Otra cancion.');
});

await prueba('las contraseñas no se miran, ni a la vista', '/campos', async (p) => {
  await p.evaluate(() => { document.body.insertAdjacentHTML('afterbegin', '<input id="c1" type="text" placeholder="Contraseña" value="arbol estacion"><label for="c2">Clave privada</label><textarea id="c2">arbol estacion</textarea>'); });
  await p.focus('#clave');
  await p.evaluate(() => { document.querySelector('#clave').type = 'text'; document.querySelector('#clave').blur(); });
  for (const c of ['#c1', '#c2', '#clave']) {
    await p.focus(c);
    await p.waitForTimeout(500);
    assert.equal((await marcas(p)).length, 0, c);
  }
});

await prueba('una tarjeta tapada no guarda nada', '/campos', async (p) => {
  await p.fill('#area', 'Una cansion bonita.');
  await cuantas(p, 1);
  await pulsa(p, 0);
  await p.evaluate(() => { const t = document.createElement('div'); t.id = 'tapa'; t.style.cssText = 'position:fixed;inset:0;background:#fff;z-index:2147483647;pointer-events:none'; document.documentElement.append(t); });
  await p.waitForTimeout(600);
  await boton(p, 'Añadir al diccionario');
  await p.waitForTimeout(300);
  assert.equal((await marcas(p)).length, 1);
  await p.evaluate(() => { document.querySelector('#tapa').remove(); });
  await p.waitForTimeout(400);
  await boton(p, 'Añadir al diccionario');
  await cuantas(p, 0);
});

await prueba('un tema parecido a un secreto sí se mira, y un comentario pegado no estorba', '/campos', async (p) => {
  await p.evaluate(() => {
    for (const [t, x] of [['textarea', 'Descripción del token'], ['textarea', 'pin-draft-note'], ['div', 'Cuerpo'], ['textarea', 'PIN'], ['textarea', 'txtPin_1']]) {
      const e = document.createElement(t);
      e.setAttribute('aria-label', x);
      e.className = 'tema';
      e.style.cssText = 'display:block;width:300px;height:40px';
      if (t === 'div') { e.contentEditable = 'true'; e.innerHTML = '<p><!---->Una <!---->cansion<a id="x"></a> bonita.</p>'; } else e.value = 'Una cansion bonita.';
      document.body.prepend(e);
    }
  });
  // Los dos primeros de la página son los del secreto: se añaden por delante.
  for (const [i, n] of [[0, 0], [1, 0], [2, 1], [3, 2], [4, 3]]) {
    await p.locator('.tema').nth(i).focus();
    await p.waitForTimeout(900);
    assert.equal((await marcas(p)).length, n, `campo ${i}`);
  }
});

await prueba('las anclas vacías y los comentarios no se borran', '/campos', async (p) => {
  await p.evaluate(() => {
    const e = document.createElement('div');
    e.contentEditable = 'true';
    e.id = 'anclas';
    e.innerHTML = '<p>Es muy grande la <a id="nota1"></a>problema de hoy.</p><p>Es muy grande la <!-- c -->problema de hoy.</p><p>Es muy grande la problema de hoy.</p>';
    document.body.prepend(e);
  });
  await p.locator('#anclas').focus();
  await cuantas(p, 1);
  await pulsa(p, 0);
  await boton(p);
  await hasta(() => p.evaluate(() => /el problema/.test(document.querySelector('#anclas').lastChild.textContent)), 'la corrección');
  assert.ok(await p.evaluate(() => document.querySelector('#nota1') && document.querySelector('#anclas').innerHTML.includes('<!-- c -->')));
});

await prueba('la propuesta cambia con el signo del final', '/campos', async (p) => {
  await p.fill('#area', 'Vienes mañana?');
  await cuantas(p, 1);
  await p.keyboard.press('Backspace');
  await p.keyboard.type('!');
  await cuantas(p, 1);
  await p.waitForTimeout(900);
  await pulsa(p, 0);
  await boton(p);
  await hasta(async () => (await p.inputValue('#area')) === '¡Vienes mañana!', 'el signo que toca');
});

await prueba('no escribe en otro campo ni mira los secretos', '/campos', async (p) => {
  await p.fill('#area', 'Una cansion bonita.');
  await cuantas(p, 1);
  await pulsa(p, 0);
  await p.evaluate(() => {
    const o = document.createElement('textarea');
    o.id = 'otro';
    document.body.append(o);
    document.querySelector('#area').addEventListener('focus', () => { o.focus({ preventScroll: true }); });
    o.focus({ preventScroll: true });
  });
  await boton(p);
  await p.waitForTimeout(300);
  assert.equal(await p.inputValue('#otro'), '');
  assert.equal(await p.inputValue('#area'), 'Una cansion bonita.');
  await p.evaluate(() => {
    for (const [t, a] of [['textarea', 'API key'], ['textarea', 'Códigos de recuperación'], ['input', 'Frase semilla'], ['div', 'Private key']]) {
      const e = document.createElement(t);
      e.setAttribute('aria-label', a);
      e.className = 'secreto';
      e.style.cssText = 'display:block;width:300px;height:60px';
      if (t === 'div') e.contentEditable = 'true';
      document.body.prepend(e);
    }
  });
  for (let i = 0; i < 4; i++) {
    const e = p.locator('.secreto').nth(i);
    await e.click();
    await p.keyboard.type('una cansion bonita');
    await p.waitForTimeout(1500);
    const c = await e.boundingBox();
    assert.equal((await marcas(p)).filter((m) => m.y > c.y && m.y < c.y + c.height + 4).length, 0, `secreto ${i}`);
  }
});

await prueba('un marco que carga tarde no borra la cuenta', '/campos', async (p) => {
  const insignia = () => fondo.evaluate(async () => { const [t] = await chrome.tabs.query({ active: true, currentWindow: true }); return chrome.action.getBadgeText({ tabId: t.id }); });
  await p.focus('#area');
  await cuantas(p, 3);
  await hasta(async () => (await insignia()) === '3', 'la cuenta');
  await p.evaluate(() => { const f = document.createElement('iframe'); f.src = '/marcos'; document.body.append(f); });
  await p.waitForTimeout(900);
  assert.equal(await insignia(), '3');
  await fondo.evaluate(() => chrome.storage.local.set({ encendido: false }));
  await hasta(async () => (await insignia()) === '', 'la cuenta borrada');
});

await prueba('las dos lenguas en un mismo campo', '/campos', async (p) => {
  const T = 'Ayer hable con tu hermano 😀. I recieved your message yesterday, and he would of answered.';
  await p.fill('#area', T);
  await p.focus('#area');
  await cuantas(p, 3);
  await pulsa(p, 1);
  // La tarjeta de un error inglés está entera en inglés, aunque los menús estén en español.
  await hasta(async () => /Synonyms/.test(await tarjeta(p)), 'el botón de los sinónimos');
  assert.equal((await tarjeta(p)).replace(/\s*\n\s*/g, '|'), 'Spelling|“recieved” is not in the British English dictionary.|received|Synonyms|receive|relieved|Add to dictionary|Ignore|Turn off this rule');
  await p.screenshot({ path: join(fotos, 'ingles.png'), clip: { x: 0, y: 0, width: 640, height: 330 } });
  await boton(p, 'received');
  await cuantas(p, 2);
  assert.equal(await p.inputValue('#area'), T.replace('recieved', 'received'));
  await pulsa(p, 1);
  assert.match(await tarjeta(p), /^Mix-up/);
  await boton(p, 'Turn off this rule');
  await cuantas(p, 1);
  const r = (await fondo.evaluate(() => chrome.storage.local.get('reglas'))).reglas;
  // Tres reglas ven ese error: se apagan las tres, o seguiría señalado.
  assert.deepEqual(Object.keys(r).sort(), ['en:COULD_OF', 'en:MODAL_OF', 'en:ModalOf']);
  // Con una lengua apagada queda la otra.
  await fondo.evaluate(() => chrome.storage.local.set({ reglas: {}, es: false }));
  // Sin tocar el texto: los subrayados se ponen al día solos.
  await hasta(async () => { const ms = await marcas(p); return ms.length === 1 && ms[0].x > 200; }, 'solo el inglés');
  await pulsa(p, 0);
  assert.match(await tarjeta(p), /Turn off this rule/);
  await p.keyboard.press('Escape');
  await fondo.evaluate(() => chrome.storage.local.set({ es: true, en: false }));
  await hasta(async () => { const ms = await marcas(p); return ms.length === 1 && ms[0].x < 200; }, 'solo el español');
  await pulsa(p, 0);
  assert.match(await tarjeta(p), /hablé/);
});

await prueba('un signo en una tarjeta inglesa', '/campos', async (p) => {
  await p.fill('#area', 'I saw them yesterday. Yes,I know that they are late.');
  await p.focus('#area');
  await cuantas(p, 1);
  await pulsa(p, 0);
  const t = await tarjeta(p);
  assert.match(t, /Turn off this rule/);
  assert.doesNotMatch(t, /[«»áéíóúñ]/);
});

await prueba('el inglés: diccionario, ortografía apagada y variedad', '/campos', async (p) => {
  await p.fill('#area', 'I like the color of your new flurbonn, thank you very much.');
  await p.focus('#area');
  await hasta(async () => (await marcas(p)).length >= 1, 'color');
  await pulsa(p, 0);
  assert.match(await tarjeta(p), /colour/);
  await p.keyboard.press('Escape');
  await fondo.evaluate(() => chrome.storage.local.set({ dialecto: 'US' }));
  await p.fill('#area', 'I like the color of your house, but i recieved nothing.');
  await cuantas(p, 2);
  await pulsa(p, 1);
  await boton(p, 'Add to dictionary');
  await cuantas(p, 1);
  await fondo.evaluate(() => chrome.storage.local.set({ palabras: [] }));
  await cuantas(p, 2);
  await pulsa(p, 1);
  await boton(p, 'Turn off this rule');
  await cuantas(p, 1);
  assert.deepEqual((await fondo.evaluate(() => chrome.storage.local.get('reglas'))).reglas, { 'en-ortografia': false });
});

await prueba('la página de ajustes', `chrome-extension://${id}/ajustes.html`, async (p) => {
  // Alta, para que el recuadro de prueba no se salga de la vista al bajar a las reglas.
  await p.setViewportSize({ width: 900, height: 1700 });
  await cuantas(p, 13);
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
  await fondo.evaluate(() => chrome.storage.local.set({ reglas: { 'en:ModalOf': false } }));
  await hasta(async () => (await p.innerText('#inglesas')).includes('Modal of'), 'la regla inglesa apagada');
  await p.locator('#inglesas button').click();
  await hasta(() => p.locator('#caja-inglesas').isHidden(), 'la lista vacía');
  await p.selectOption('#dialecto', 'US');
  await hasta(async () => (await fondo.evaluate(() => chrome.storage.local.get('dialecto'))).dialecto === 'US', 'la variedad');
  await p.evaluate(() => { scrollTo(0, 0); });
  await p.focus('#prueba');
  // Que los subrayados sigan al texto después de mover la página.
  await p.waitForTimeout(300);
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

await prueba('el español de cada país', '/campos', async (p) => {
  await p.fill('#area', 'Si tenés tiempo, trae el video a casa.');
  await p.focus('#area');
  await cuantas(p, 2);
  await pulsa(p, 0);
  assert.match(await tarjeta(p), /en España no se usa[^]*tienes[^]*tenéis/);
  await p.keyboard.press('Escape');
  await fondo.evaluate(() => chrome.storage.local.set({ variedad: 'RP' }));
  await cuantas(p, 0);
  await p.fill('#area', 'Si tenes tiempo, trae el vídeo a casa.');
  await cuantas(p, 2);
  await pulsa(p, 0);
  await boton(p, 'tenés');
  await cuantas(p, 1);
  await pulsa(p, 0);
  assert.match(await tarjeta(p), /En América se escribe «video»/);
});

await prueba('la interfaz en inglés', `chrome-extension://${id}/ajustes.html`, async (p) => {
  await hasta(async () => (await marcas(p)).length > 8, 'marcas');
  assert.equal(await p.innerText('h2 >> nth=0'), 'Pruébalo aquí');
  assert.deepEqual([await p.inputValue('#variedad'), await p.inputValue('#dialecto'), await p.inputValue('#comillas')], ['ES', 'GB', 'angulares']);
  assert.ok(await p.locator('#i-es').isChecked());
  // La lengua, arriba a la derecha.
  const l = await p.locator('#interfaz').boundingBox();
  assert.ok(l.y < 60 && l.x + l.width > (await p.evaluate(() => innerWidth)) - 60, JSON.stringify(l));
  await p.locator('#interfaz label', { hasText: 'English' }).click();
  await hasta(async () => (await p.innerText('h2 >> nth=0')) === 'Try it here', 'el inglés');
  assert.equal(await p.evaluate(() => document.documentElement.lang + document.title), 'enPalma: settings');
  // No queda nada en español salvo los ejemplos y los nombres de las cosas.
  const resto = await p.evaluate(() => [...document.querySelectorAll('h2, h3, .regla > span:first-child, p, button, option, li')].map((x) => x.textContent).filter((x) => /[áéíóúñ¿¡«]/.test(x.replace(/“[^”]*”/g, ''))));
  assert.deepEqual(resto, ['«Angled»']);
  assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('a')].map((a) => [a.textContent, a.href, a.rel])), [['Contribute on GitHub', 'https://github.com/DuckTapeKiller/palma', 'noopener noreferrer'], ['Buy me a coffee', 'https://ko-fi.com/ducktapekiller', 'noopener noreferrer']]);
  assert.deepEqual([await p.inputValue('#variedad'), await p.inputValue('#dialecto')], ['ES', 'GB']);
  await p.screenshot({ path: join(fotos, 'ajustes-en.png'), fullPage: true });
  // Las tarjetas siguen hablando la lengua del texto.
  await p.focus('#prueba');
  await p.waitForTimeout(300);
  await pulsa(p, 0);
  assert.match(await tarjeta(p), /Ignorar/);
  await p.goto(`chrome-extension://${id}/menu.html`);
  await hasta(async () => (await p.innerText('body')).includes('Check what I write'), 'el menú en inglés');
  await p.setViewportSize({ width: 310, height: 400 });
  await p.screenshot({ path: join(fotos, 'menu-en.png') });
});

await prueba('las comillas se cambian las dos', '/campos', async (p) => {
  const mal = 'Dijo "vamos a casa" y se fue.';
  for (const c of [0, 1]) {
    await p.fill('#area', mal);
    await p.focus('#area');
    await cuantas(p, 2);
    await pulsa(p, c);
    if (!c) await p.screenshot({ path: join(fotos, 'comillas.png'), clip: { x: 0, y: 0, width: 640, height: 330 } });
    await boton(p, c ? '»' : '«');
    await cuantas(p, 0);
    assert.equal(await p.inputValue('#area'), 'Dijo «vamos a casa» y se fue.');
  }
  await p.fill('#area', mal);
  await cuantas(p, 2);
  await fondo.evaluate(() => chrome.storage.local.set({ comillas: 'inglesas' }));
  await cuantas(p, 0);
  await fondo.evaluate(() => chrome.storage.local.set({ comillas: 'angulares' }));
  await cuantas(p, 2);
  await pulsa(p, 0);
  await boton(p, 'Ignorar');
  await cuantas(p, 0);
});

/** El panel de la revisión a fondo: lo que dice arriba y sus filas. */
const panel = (p) => p.evaluate(() => { const c = document.querySelector('palma-capa')?.shadowRoot.querySelector('.panel'); return c && !c.hidden ? { cuenta: c.querySelector('.cuenta').textContent, filas: [...c.querySelectorAll('li')].map((l) => ({ palabra: l.querySelector('mark').textContent, posible: Boolean(l.querySelector('.posible')), propuestas: [...l.querySelectorAll('.propuestas button:not(.ignora)')].map((b) => b.textContent) })) } : null; });
const enPanel = async (p, sel, n = 0) => { const c = await p.evaluate(([q, i]) => { const b = document.querySelector('palma-capa').shadowRoot.querySelectorAll(`.panel ${q}`)[i]; b.scrollIntoView({ block: 'nearest' }); const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }, [sel, n]); await p.mouse.click(...c); };
/** Como desde la ventanita, que aquí no se puede abrir encima de la página. */
async function aFondo(p) {
  const tab = await fondo.evaluate(async (u) => (await chrome.tabs.query({})).filter((t) => t.url === u).pop()?.id ?? (await chrome.tabs.query({ active: true }))[0].id, p.url());
  const m = await nav.newPage();
  await m.goto(`chrome-extension://${id}/menu.html`);
  const r = await m.evaluate((t) => chrome.runtime.sendMessage({ tipo: 'a-fondo', tab: t }), tab);
  await m.close();
  await p.bringToFront();
  return r.bien;
}
// Va antes que las demás del panel, que ya los cargan. Los modelos vienen con la extensión, y cada uno se carga al revisar a fondo un texto en su lengua.
await fondo.evaluate(() => { const f = globalThis.fetch; globalThis.pedidos = []; globalThis.fetch = (u, ...x) => { globalThis.pedidos.push(String(u)); return f(u, ...x); }; });
const cargados = () => fondo.evaluate(() => globalThis.pedidos.map((u) => /palma-modelo-(..)\.bin/.exec(u)?.[1]).filter(Boolean).sort().join(' '));
const pie = (p) => p.evaluate(() => document.querySelector('palma-capa').shadowRoot.querySelector('.panel footer').innerText);
const ES = 'Mi arte se centra el la divulgación. Hoy comemos verdura fresco del huerto.';
const EN = 'He walked to the station and waits there for a hour. Her brother is much taller that my sister.';
await prueba('los modelos pequeños: cada uno con su lengua', '/campos', async (p) => {
  await p.setViewportSize({ width: 1100, height: 800 });
  // Al escribir no se cargan, y lo que encuentran no se subraya.
  await p.fill('#area', ES);
  await p.click('#area');
  await new Promise((r) => setTimeout(r, 1500));
  assert.equal(await cargados(), '');
  const antes = (await marcas(p)).length;
  assert.equal(await aFondo(p), true);
  let v = await hasta(async () => { const x = await panel(p); return x.filas.some((f) => f.palabra === 'fresco') ? x : null; }, 'lo que lee el modelo español', 20000);
  assert.ok(v.filas.some((f) => f.palabra === 'el' && f.posible && f.propuestas[0] === 'en'), JSON.stringify(v));
  assert.equal(v.filas.find((f) => f.palabra === 'fresco').propuestas[0], 'fresca');
  await hasta(async () => (await pie(p)) === '', 'que acabe de leer');
  assert.equal((await marcas(p)).length, antes, 'lo que dice el modelo no se subraya');
  assert.equal(await cargados(), 'es');
  await p.screenshot({ path: join(fotos, 'panel-modelo.png') });
  await enPanel(p, 'li:has(mark) .propuestas button', v.filas.slice(0, v.filas.findIndex((f) => f.palabra === 'el')).reduce((n, f) => n + f.propuestas.length + 1, 0));
  await hasta(async () => (await p.inputValue('#area')).includes('centra en la'), 'la corrección');
  // Un texto en las dos lenguas.
  await p.fill('#area', `${ES}\n\n${EN}`);
  v = await hasta(async () => { const x = await panel(p); return x.filas.some((f) => f.palabra === 'that') && x.filas.some((f) => f.palabra === 'fresco') ? x : null; }, 'lo que lee el modelo inglés', 20000);
  const f = v.filas.find((x) => x.palabra === 'that');
  assert.ok(f.posible && f.propuestas[0] === 'than', JSON.stringify(v));
  await hasta(async () => (await pie(p)) === '', 'que acabe de leer');
  assert.equal(await cargados(), 'en es');
  await p.screenshot({ path: join(fotos, 'panel-modelo-en.png') });
  // Con el inglés apagado, el modelo inglés calla.
  await fondo.evaluate(() => chrome.storage.local.set({ en: false }));
  await p.click('#area');
  await p.keyboard.press('End');
  await p.keyboard.type(' ');
  await hasta(async () => { const x = await panel(p); return x.filas.length > 0 && !x.filas.some((y) => y.palabra === 'that'); }, 'que calle');
});

await prueba('la revisión a fondo', '/campos', async (p) => {
  await p.setViewportSize({ width: 1100, height: 800 });
  await p.fill('#area', 'Manana iremos al cine. Me dijo que falto al trabajo por la gripe. Es para mi. Llevo el autoplay puesto.');
  await hasta(async () => (await marcas(p)).length > 0, 'los subrayados');
  const antes = (await marcas(p)).length;
  assert.equal(await aFondo(p), true);
  const v = await hasta(async () => { const x = await panel(p); return x?.filas.length ? x : null; }, 'el panel');
  assert.ok(v.filas.some((f) => f.palabra === 'Manana' && !f.posible && f.propuestas[0] === 'Mañana'), JSON.stringify(v));
  assert.ok(v.filas.some((f) => f.posible), JSON.stringify(v));
  assert.match(v.cuenta, /posible/);
  // Lo dudoso no se subraya en el texto.
  assert.equal((await marcas(p)).length, antes);
  await p.screenshot({ path: join(fotos, 'panel-light.png') });
  // Ir a un sitio lo ilumina.
  const i = v.filas.findIndex((f) => f.posible);
  await enPanel(p, 'li .frase', i);
  await hasta(async () => (await marcas(p)).some((m) => m.c.includes('viva')), 'la palabra elegida');
  await p.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' });
  await p.screenshot({ path: join(fotos, 'panel-dark.png') });
  await p.emulateMedia({ colorScheme: 'light', reducedMotion: 'reduce' });
  // Un clic fingido no hace nada.
  await p.evaluate(() => { document.querySelector('palma-capa').shadowRoot.querySelector('.panel .propuestas button').click(); });
  assert.match(await p.inputValue('#area'), /^Manana/);
  await enPanel(p, '.propuestas button');
  await hasta(async () => (await p.inputValue('#area')).startsWith('Mañana'), 'la corrección');
  await hasta(async () => !(await panel(p)).filas.some((f) => f.palabra === 'Manana'), 'que se vaya de la lista');
  // Ignorar vale también para el subrayado.
  const n = (await panel(p)).filas.length;
  await new Promise((r) => setTimeout(r, 400));
  await enPanel(p, 'li .ignora');
  await hasta(async () => (await panel(p)).filas.length === n - 1, 'una menos');
  // Lo que se escribe después también se revisa.
  await p.click('#area');
  await p.keyboard.press('End');
  await p.keyboard.type(' La estacion.');
  await hasta(async () => (await panel(p)).filas.some((f) => f.palabra === 'estacion'), 'lo nuevo');
  await enPanel(p, '.cierra');
  assert.equal(await panel(p), null);
});
await prueba('a fondo, con el teclado, tapado y sin decir nada antes de tiempo', '/campos', async (p) => {
  await p.setViewportSize({ width: 1100, height: 800 });
  await p.fill('#area', 'Manana iremos al cine. La cancion es bonita. El camion no llega.');
  await hasta(async () => (await marcas(p)).length > 0, 'los subrayados');
  await p.evaluate(() => {
    const c = document.querySelector('palma-capa').shadowRoot.querySelector('.panel');
    window.dichos = [];
    new MutationObserver(() => window.dichos.push(c.querySelector('.cuenta')?.textContent)).observe(c, { subtree: true, childList: true, characterData: true });
  });
  assert.equal(await aFondo(p), true);
  await hasta(async () => (await panel(p))?.filas.length === 3, 'las filas');
  const dichos = await p.evaluate(() => window.dichos);
  assert.ok(!dichos.some((x) => /nada que corregir|nothing/i.test(x)), JSON.stringify(dichos));
  const foco = () => p.evaluate(() => { const a = document.querySelector('palma-capa').shadowRoot.activeElement; return a && (a.matches('.panel') ? 'panel' : a.closest('li')?.querySelector('mark').textContent ?? a.className); });
  assert.equal(await foco(), 'panel');
  // Cerrar, la frase y la primera propuesta.
  for (let i = 0; i < 3; i++) await p.keyboard.press('Tab');
  assert.equal(await foco(), 'Manana');
  await p.keyboard.press('Enter');
  await hasta(async () => (await p.inputValue('#area')).startsWith('Mañana'), 'la corrección');
  await hasta(async () => (await foco()) === 'cancion', 'el foco en la fila siguiente');
  // Con algo de la página por encima no se puede ignorar para siempre.
  await p.evaluate(() => { const d = document.createElement('div'); d.id = 'velo'; d.style.cssText = 'position:fixed;inset:0;background:white;pointer-events:none;z-index:2147483647'; d.popover = 'manual'; document.body.append(d); d.showPopover(); });
  await new Promise((r) => setTimeout(r, 600));
  await enPanel(p, 'li .ignora');
  await new Promise((r) => setTimeout(r, 300));
  assert.equal((await panel(p)).filas.length, 2);
  await p.evaluate(() => { document.querySelector('#velo').remove(); });
  await new Promise((r) => setTimeout(r, 600));
  await enPanel(p, 'li .ignora');
  await hasta(async () => (await panel(p)).filas.length === 1, 'ignorado');
  await p.keyboard.press('Escape');
  assert.equal(await panel(p), null);
  assert.equal(await p.evaluate(() => document.activeElement?.id), 'area');
});
await prueba('a fondo, en una ventana estrecha y con un texto largo', '/campos', async (p) => {
  await p.setViewportSize({ width: 420, height: 700 });
  await p.fill('#area', `${'Todo va bien por aquí. '.repeat(60)}La estacion está lejos.`);
  await p.click('#area');
  assert.equal(await aFondo(p), true);
  await hasta(async () => (await panel(p))?.filas.length === 1, 'la fila');
  await enPanel(p, 'li .frase');
  const m = await hasta(async () => (await marcas(p)).find((x) => x.c.includes('viva')), 'que se vea');
  const c = await p.evaluate(() => { const r = document.querySelector('palma-capa').shadowRoot.querySelector('.panel').getBoundingClientRect(); return r.top; });
  assert.ok(m.y > 0 && m.y < c, `la palabra queda a la vista: ${m.y}, el panel empieza en ${c}`);
  await p.screenshot({ path: join(fotos, 'panel-estrecho.png') });
});

// ─── la chapa de la esquina y los sinónimos ───

const caja = (p, s) => p.evaluate((q) => { const e = document.querySelector('palma-capa')?.shadowRoot.querySelector(q); if (!e || e.hidden || !e.getClientRects().length) return null; const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, t: e.innerText, c: e.className }; }, s);
const chapa = (p) => caja(p, '.chapa');
/** «4» si está roja, «bien» si está verde, «» si no está. */
const luz = async (p) => { const c = await chapa(p); return !c ? '' : c.c.includes('sin') ? 'bien' : c.t; };
const esLuz = (p, que) => hasta(async () => (await luz(p)) === que, `la chapa «${que}»`).catch(async () => assert.equal(await luz(p), que));
async function da(p, s, texto) {
  const r = await hasta(() => p.evaluate(([q, t]) => { const e = [...document.querySelector('palma-capa').shadowRoot.querySelectorAll(q)].find((b) => b.getClientRects().length && (!t || b.textContent === t)); if (!e) return null; e.scrollIntoView({ block: 'nearest' }); const c = e.getBoundingClientRect(); return { x: c.x + c.width / 2, y: c.y + c.height / 2 }; }, [s, texto]), `${s} ${texto ?? ''}`);
  await p.mouse.click(r.x, r.y);
}
const ponCursor = (p, s, palabra) => p.evaluate(([q, w]) => {
  const e = document.querySelector(q);
  if ('value' in e) { const i = e.value.indexOf(w) + 2; e.setSelectionRange(i, i); return; }
  const r = document.createTreeWalker(e, NodeFilter.SHOW_TEXT);
  while (r.nextNode()) { const i = r.currentNode.data.indexOf(w); if (i >= 0) { getSelection().collapse(r.currentNode, i + 2); return; } }
}, [s, palabra]);
const sentidos = async (p) => (await caja(p, '.ventanita .sentidos'))?.t ?? '';

await prueba('la chapa: roja con la cuenta, corrige desde la lista y acaba verde', '/campos', async (p) => {
  await p.focus('#area');
  await esLuz(p, '3');
  const [c, a] = [await chapa(p), await p.locator('#area').boundingBox()];
  assert.ok(c.x > a.x + a.width - 60 && c.x + c.w < a.x + a.width && c.y > a.y + a.height - 40 && c.y + c.h < a.y + a.height, JSON.stringify({ c, a }));
  await da(p, '.chapa');
  assert.match((await caja(p, '.ventanita')).t, /3 avisos/);
  for (const n of ['2', '1', 'bien']) {
    await da(p, '.fila .bien');
    await esLuz(p, n);
    assert.ok(await caja(p, '.ventanita'), 'sigue abierta');
  }
  assert.equal(await p.inputValue('#area'), BIEN);
  assert.match((await caja(p, '.ventanita')).t, /No hay nada que corregir/);
  assert.equal(await p.evaluate(() => document.activeElement.id), 'area');
  await da(p, '.chapa');
  assert.equal(await caja(p, '.ventanita'), null);
  // Sin foco no hay chapa.
  await p.focus('#busca');
  await esLuz(p, '');
});

await prueba('la chapa: lo escrito lleva a su tarjeta', '/campos', async (p) => {
  await p.focus('#area');
  await esLuz(p, '3');
  await da(p, '.chapa');
  await da(p, '.fila .mal', 'estacion');
  await hasta(async () => /estación/.test(await tarjeta(p)), 'la tarjeta de «estacion»');
  assert.equal(await caja(p, '.ventanita'), null);
  // Con el texto vacío no dice que esté bien.
  await p.fill('#area', '');
  await esLuz(p, '');
});

await prueba('los sinónimos de la palabra del cursor, en las dos lenguas', '/campos', async (p) => {
  await p.fill('#area', 'Ayer compré una casa bonita en el pueblo. She walked quickly to the old house and closed the door.');
  await esLuz(p, 'bien');
  await ponCursor(p, '#area', 'bonita');
  await da(p, '.chapa');
  // Al principio, solo un renglón: se abren si se piden.
  await hasta(async () => /Sinónimos de «bonita»/.test(await sentidos(p)), 'el renglón');
  assert.equal((await sentidos(p)).trim(), 'Sinónimos de «bonita»');
  await da(p, '.sentidos .titulo');
  await hasta(async () => /Sinónimos de «bonita»[\s\S]*hermosa/.test(await sentidos(p)), 'los de «bonita», en femenino');
  // Otra palabra, sin cerrar: se pulsa en el texto.
  await ponCursor(p, '#area', 'walked');
  await hasta(async () => /«walked»[\s\S]*strolled/.test(await sentidos(p)), 'los de «walked», en pasado');
  await p.screenshot({ path: join(fotos, 'sinonimos.png') });
  await da(p, '.sentidos button', 'strolled');
  await hasta(async () => (await p.inputValue('#area')).includes('She strolled quickly'), 'el cambio');
  await hasta(async () => (await caja(p, '.ventanita')) === null, 'que se cierre');
  await p.keyboard.press('Meta+z');
  assert.match(await p.inputValue('#area'), /She walked quickly/);
  // Si está mal escrita, los de la buena, y elegir uno corrige.
  await p.fill('#area', 'Me gusta esta cancion tan triste.');
  await esLuz(p, '1');
  await ponCursor(p, '#area', 'cancion');
  await da(p, '.chapa');
  await da(p, '.sentidos .titulo', 'Sinónimos de «canción»');
  await da(p, '.sentidos button', 'melodía');
  await hasta(async () => (await p.inputValue('#area')) === 'Me gusta esta melodía tan triste.', 'melodía');
  await hasta(async () => (await caja(p, '.ventanita')) === null, 'que se cierre');
  // Sin palabra, o con una que no los tiene, no sale el renglón.
  await p.fill('#area', 'Vivo en una casa de Zaragoza. ');
  await esLuz(p, 'bien');
  await p.evaluate(() => { const a = document.querySelector('#area'); a.setSelectionRange(a.value.length, a.value.length); });
  await da(p, '.chapa');
  await p.waitForTimeout(500);
  assert.equal(await caja(p, '.sentidos'), null);
  await ponCursor(p, '#area', 'Zaragoza');
  await p.waitForTimeout(700);
  assert.equal(await caja(p, '.sentidos'), null);
  // Ya abiertos, sí se dice por qué no hay; y se pliegan.
  await ponCursor(p, '#area', 'casa');
  await da(p, '.sentidos .titulo', 'Sinónimos de «casa»');
  await hasta(async () => await caja(p, '.sentidos .propuestas'), 'los de «casa»');
  await ponCursor(p, '#area', 'Zaragoza');
  await hasta(async () => /no conoce sinónimos/.test(await sentidos(p)), 'que no hay');
  await ponCursor(p, '#area', 'casa');
  await hasta(async () => await caja(p, '.sentidos .propuestas'), 'los de «casa», otra vez');
  await da(p, '.sentidos .titulo');
  await hasta(async () => !(await caja(p, '.sentidos .propuestas')), 'plegados');
});

await prueba('los sinónimos desde la tarjeta y con el botón derecho', '/campos', async (p) => {
  await p.fill('#area', 'Me gusta esta cancion tan triste.');
  await cuantas(p, 1);
  await pulsa(p, 0);
  await da(p, '.tarjeta .ver', 'Sinónimos');
  await hasta(async () => /Sinónimos de «canción»/.test(await sentidos(p)), 'los de «canción»');
  assert.equal(await tarjeta(p), '');
  await da(p, '.sentidos button', 'melodía');
  await hasta(async () => (await p.inputValue('#area')) === 'Me gusta esta melodía tan triste.', 'melodía');
  // El menú del navegador no se puede pulsar desde aquí: se pulsa el botón derecho y se da la orden que daría el menú.
  await p.keyboard.press('End');
  const a = await p.locator('#area').boundingBox();
  await p.mouse.click(a.x + 30, a.y + 22, { button: 'right' });
  await fondo.evaluate(async () => { const [t] = await chrome.tabs.query({ active: true, lastFocusedWindow: true }); await chrome.contextMenus.onClicked.dispatch({ menuItemId: 'sinonimos', frameId: 0 }, t); });
  await hasta(async () => /Sinónimos de «(Me|gusta)»/.test(await sentidos(p)), 'los de la palabra pulsada');
  await p.keyboard.press('Escape');
  assert.equal(await caja(p, '.ventanita'), null);
  assert.equal(await fondo.evaluate(() => new Promise((r) => { chrome.contextMenus.update('sinonimos', {}, () => r(chrome.runtime.lastError?.message ?? 'está')); })), 'está');
});

await prueba('la chapa no estorba a la tarjeta que le cae encima', '/campos', async (p) => {
  await p.evaluate(() => { const a = document.querySelector('#area'); a.style.width = '230px'; a.value = 'Hay un arbol'; a.focus(); });
  await cuantas(p, 1);
  await pulsa(p, 0);
  const [c, t] = [await chapa(p), await caja(p, '.tarjeta:not(.ventanita)')];
  assert.ok(c.y + c.h + 14 > t.y && c.x + c.w > t.x, JSON.stringify({ c, t }));
  await boton(p, 'Añadir al diccionario');
  await esLuz(p, 'bien');
});

await prueba('la chapa no tapa los botones de la página ni cierra su ventana', '/chat', async (p) => {
  await p.focus('#chat');
  await esLuz(p, '2');
  const [c, b] = [await chapa(p), await p.locator('#envia').boundingBox()];
  assert.ok(c.x + c.w <= b.x || c.y + c.h <= b.y, JSON.stringify({ c, b }));
  for (const m of await marcas(p)) assert.ok(c.x >= m.x + m.w || c.x + c.w <= m.x, 'tapa un subrayado');
  await p.screenshot({ path: join(fotos, 'chapa-chat.png') });
  await p.click('#envia');
  assert.equal(await p.evaluate(() => window.enviados), 1);
  await p.focus('#chat');
  await da(p, '.chapa');
  await da(p, '.fila .bien');
  await esLuz(p, '1');
  assert.ok(await p.isVisible('#ventana'));
  assert.ok(await caja(p, '.ventanita'));
});

await prueba('la chapa se oculta en una página y vuelve desde los ajustes', '/campos', async (p) => {
  await p.focus('#area');
  await esLuz(p, '3');
  await da(p, '.chapa');
  await da(p, '.ventanita .pie button', 'Ocultar en esta página');
  await esLuz(p, '');
  await cuantas(p, 3);
  assert.deepEqual(await fondo.evaluate(async () => (await chrome.storage.local.get('sinBoton')).sinBoton), ['127.0.0.1']);
  const q = await nav.newPage();
  await q.goto(`chrome-extension://${id}/ajustes.html`);
  await q.click('#sin-boton button');
  await hasta(() => q.isHidden('#caja-sin-boton'), 'la lista vacía');
  await q.close();
  await p.bringToFront();
  await esLuz(p, '3');
  await fondo.evaluate(() => chrome.storage.local.set({ boton: false }));
  await esLuz(p, '');
});

await prueba('la chapa: teclado, diálogo y clics fingidos', '/campos', async (p) => {
  await p.fill('#area', 'Ayer compré una casa bonita.');
  await esLuz(p, 'bien');
  await p.evaluate(() => { document.querySelector('palma-capa').shadowRoot.querySelector('.chapa').click(); });
  assert.equal(await caja(p, '.ventanita'), null);
  await ponCursor(p, '#area', 'bonita');
  await p.keyboard.press('Control+.');
  await hasta(async () => /«bonita»/.test(await sentidos(p)), 'con el teclado');
  await p.keyboard.press('Escape');
  assert.equal(await caja(p, '.ventanita'), null);
  assert.equal(await p.evaluate(() => document.activeElement.id), 'area');
  await p.evaluate(() => { document.querySelector('#dialogo').showModal(); document.querySelector('#en-dialogo').focus(); });
  await esLuz(p, '1');
  await da(p, '.chapa');
  // Al abrir los sinónimos, la ventanita crece pero no se mueve de donde se iba a pulsar.
  const y = (await caja(p, '.ventanita')).y;
  await da(p, '.fila .bien');
  await esLuz(p, 'bien');
  assert.equal(await p.inputValue('#en-dialogo'), 'Una canción.');
  await ponCursor(p, '#en-dialogo', 'canción');
  await da(p, '.sentidos .titulo');
  await hasta(async () => await caja(p, '.sentidos .propuestas'), 'los sinónimos');
  assert.equal((await caja(p, '.ventanita')).y, y);
});

await prueba('la ventanita de la chapa cabe siempre en la ventana', '/campos', async (p) => {
  for (const [width, height] of [[360, 640], [900, 300], [500, 420]]) {
    await p.setViewportSize({ width, height });
    await p.evaluate(() => { document.querySelector('#simple').textContent = 'Ayer compré una casa bonita y manana ire a la estacion.'; });
    await p.focus('#simple');
    await p.evaluate(() => { document.querySelector('#simple').scrollIntoView({ block: 'center' }); });
    await ponCursor(p, '#simple', 'bonita');
    await p.waitForTimeout(500);
    await esLuz(p, '3');
    await da(p, '.chapa');
    // Encima de la chapa, el renglón la empuja al llegar: un clic en ese instante no cuenta.
    await hasta(async () => await caja(p, '.sentidos .titulo'), 'el renglón');
    await p.screenshot({ path: join(fotos, `chapa-${width}-plegada.png`) });
    await p.waitForTimeout(350);
    await da(p, '.sentidos .titulo');
    await hasta(async () => await caja(p, '.sentidos .propuestas'), 'los sinónimos');
    const c = await caja(p, '.ventanita');
    assert.ok(c.x >= 0 && c.y >= 0 && c.x + c.w <= width && c.y + c.h <= height, JSON.stringify({ width, height, c }));
    await p.screenshot({ path: join(fotos, `chapa-${width}.png`) });
    await p.keyboard.press('Escape');
  }
});

await prueba('los sinónimos en cada editor', '/editores', async (p) => {
  await p.evaluate(() => window.listo);
  const malos = [];
  for (const s of ['#prosemirror .ProseMirror', '#lexical', '#quill .ql-editor', '#slate [contenteditable]', '#react textarea', '#ckeditor .ck-editor__editable, .ck-editor__editable']) {
    try {
      const e = p.locator(s).first();
      await e.scrollIntoViewIfNeeded();
      await e.focus();
      await hasta(async () => (await luz(p)) === '3', `la chapa de ${s}`);
      await ponCursor(p, s, 'hermano');
      await p.waitForTimeout(250);
      await da(p, '.chapa');
      await da(p, '.sentidos .titulo', 'Sinónimos de «hermano»');
      await da(p, '.sentidos button', 'religioso');
      await hasta(async () => (await e.evaluate((x) => x.value ?? x.textContent)).includes('con mi religioso.'), 'el cambio');
    } catch (e) { malos.push(`${s}: ${e.message.split('\n')[0]}`); }
  }
  assert.deepEqual(malos, []);
});

await prueba('el menú', `chrome-extension://${id}/menu.html`, async (p) => {
  await p.setViewportSize({ width: 310, height: 400 });
  await hasta(() => p.locator('#encendido').isChecked(), 'encendido');
  await p.locator('.regla').first().click();
  await hasta(async () => (await fondo.evaluate(() => chrome.storage.local.get('encendido'))).encendido === false, 'apagado');
  await hasta(async () => (await p.innerText('#estado')) === 'Apagada', 'que lo diga');
  await p.locator('.regla').first().click();
  for (const c of ['light', 'dark']) {
    await p.emulateMedia({ colorScheme: c, reducedMotion: 'reduce' });
    await p.screenshot({ path: join(fotos, `menu-${c}.png`), fullPage: true });
  }
  // El navegador no deja crecer el menú más de 600 píxeles.
  assert.ok((await p.evaluate(() => document.documentElement.scrollHeight)) <= 600, 'el menú cabe');
});

await prueba('el botón de la esquina se enciende y se apaga desde el menú', '/campos', async (p) => {
  await p.fill('#area', 'El camion.');
  await esLuz(p, '1');
  const m = await p.context().newPage();
  // En una pestaña, la activa sería el propio menú: se le dice cuál es la página.
  await m.addInitScript((url) => { chrome.tabs.query = async () => [{ id: 1, url }]; }, p.url());
  await m.goto(`chrome-extension://${id}/menu.html`);
  const regla = m.locator('.regla', { has: m.locator('#boton') });
  await hasta(() => m.locator('#boton').isChecked(), 'encendido');
  await regla.click();
  await p.bringToFront();
  await p.focus('#area');
  await hasta(async () => (await caja(p, '.chapa')) === null, 'sin botón');
  // Oculto solo aquí: el interruptor lo dice, y al encenderlo vuelve.
  await fondo.evaluate(() => chrome.storage.local.set({ boton: true, sinBoton: ['127.0.0.1', 'otra.es'] }));
  await m.reload();
  await hasta(async () => (await m.innerText('#boton-donde')) === 'Oculto en esta página', 'oculto aquí');
  assert.equal(await m.locator('#boton').isChecked(), false);
  await regla.click();
  await hasta(async () => (await fondo.evaluate(() => chrome.storage.local.get('sinBoton'))).sinBoton.join() === 'otra.es', 'solo cambia esta página');
  await p.bringToFront();
  await p.focus('#area');
  await esLuz(p, '1');
  await fondo.evaluate(() => chrome.storage.local.set({ sinBoton: [] }));
  await m.close();
});

await nav.close();
web.cierra();
rmSync(perfil, { recursive: true, force: true });
console.log(`\n${bien} bien, ${mal.length} mal`);
process.exit(mal.length ? 1 : 0);
