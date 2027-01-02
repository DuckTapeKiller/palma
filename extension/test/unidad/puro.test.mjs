import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { build } from 'esbuild';
import { fileURLToPath } from 'node:url';

const trae = async (f) => {
  const r = await build({ entryPoints: [fileURLToPath(new URL(`../../src/${f}`, import.meta.url))], bundle: true, write: false, format: 'esm' });
  return import(`data:text/javascript;base64,${Buffer.from(r.outputFiles[0].contents).toString('base64')}`);
};
globalThis.chrome = { storage: { local: { datos: {}, async get(d) { return { ...d, ...structuredClone(this.datos) }; }, async set(x) { await null; Object.assign(this.datos, x); } } } };
const E = await trae('edicion.ts');
const { recoloca } = E;
const A = await trae('ajustes.ts');
const T = await trae('textos.ts');
const aviso = (ini, escrito) => ({ ini, fin: ini + escrito.length, regla: 'tilde', clase: 'tildes', mensaje: '', escrito, propuestas: [] });

test('los avisos siguen a su palabra', () => {
  const a = [aviso(0, 'cancion'), aviso(10, 'arbol')];
  const antes = 'cancion o arbol';
  assert.deepEqual(recoloca(a, antes, 'cancion bonita o arbol').map((x) => x.ini), [0, 17]);
  assert.deepEqual(recoloca(a, antes, 'canción o arbol').map((x) => x.escrito), ['arbol']);
  assert.deepEqual(recoloca(a, antes, ''), []);
  assert.equal(recoloca(a, antes, antes), a);
});

test('dos cambios seguidos no se pisan', async () => {
  await Promise.all([A.aprende('Uno'), A.aprende('dos'), A.pon('tilde', false), A.sitio('a.es', false), A.sitio('b.es', false)]);
  const a = await A.lee();
  assert.deepEqual([a.palabras, a.reglas, a.sitios], [['dos', 'uno'], { tilde: false }, ['a.es', 'b.es']]);
  await A.sitio('a.es', true);
  assert.deepEqual((await A.lee()).sitios, ['b.es']);
});

test('la huella de un aviso ignorado no contiene el texto', () => {
  const t = 'Mi secreto es una cancion.';
  const k = E.claveDe(t, aviso(18, 'cancion'));
  assert.match(k, /^[a-z0-9]{8,14}$/);
  assert.equal(k, E.claveDe(t, aviso(18, 'cancion')));
  assert.notEqual(k, E.claveDe('Mi secreto es otra cancion.', aviso(19, 'cancion')));
});

test('las reglas apagadas salen de las de fábrica y de lo elegido', () => {
  const r = [{ id: 'a', encendida: true }, { id: 'b', encendida: false }, { id: 'c', encendida: true }];
  assert.equal(A.apagadas(r, { reglas: { b: true, c: false } }), 'c');
  // Las inglesas sueltas, que no están en la lista, también.
  assert.equal(A.apagadas(r, { reglas: { 'en:AnA': false, 'en:ModalOf': true } }), 'b\nen:AnA');
});

test('las dos lenguas van juntas y, si el inglés falla, queda el español', async () => {
  const B = await trae('bilingue.ts');
  const av = (ini, regla) => ({ ini, fin: ini + 1, regla });
  const palma = { revisa: () => JSON.stringify([av(1, 'tilde'), av(30, 'tilde')]), ingleses: () => 1, ingles_texto: () => 'x', ingles_sitios: () => new Uint32Array([9]), ingles_buenas: () => '' };
  const ingles = { revisa: () => JSON.stringify([av(9, 'en:AnA')]), acaba() {} };
  const roto = { revisa: () => { throw new Error('roto'); } };
  const pide = async (l, m) => { const mal = []; const r = await B.revisa(palma, '', false, { es: true, en: true, dialecto: 'GB', variedad: 'ES', ...l }, async () => m, (e) => mal.push(e.message)); return [r.map((x) => x.ini), mal]; };
  assert.deepEqual(await pide({}, ingles), [[1, 9, 30], []]);
  assert.deepEqual(await pide({ en: false }, ingles), [[1, 30], []]);
  assert.deepEqual(await pide({ es: false }, ingles), [[9], []]);
  assert.deepEqual(await pide({}, null), [[1, 30], []]);
  assert.deepEqual(await pide({}, roto), [[1, 30], ['roto']]);
});

test('todo lo que Palma dice está en los dos idiomas', async () => {
  const T = await trae('textos.ts');
  assert.deepEqual([T.idiomaDe(null, 'es-CO'), T.idiomaDe(null, 'en-GB'), T.idiomaDe(null, 'fr'), T.idiomaDe('es', 'en'), T.idiomaDe('en', 'es')], ['es', 'en', 'en', 'es', 'en']);
  const { reglas, initSync } = await import('../../../motor/palma_wasm.js');
  initSync({ module: readFileSync(new URL('../../../motor/palma_wasm_bg.wasm', import.meta.url)) });
  for (const r of JSON.parse(reglas())) {
    assert.notEqual(T.tituloDe(r, 'en'), r.titulo, `falta en inglés: ${r.id}`);
    assert.equal(T.tituloDe(r, 'es'), r.titulo);
  }
  // Las claves que usan las páginas existen.
  for (const f of ['ajustes.html', 'menu.html'])
    for (const [, k] of readFileSync(new URL(`../../src/paginas/${f}`, import.meta.url), 'utf8').matchAll(/data-(?:t|etiqueta)="(\w+)"/g)) assert.ok(T.texto('es', k) && T.texto('en', k), k);
});

test('cada comilla encuentra su pareja, también en objetos nuevos', () => {
  const a = (ini, regla, p) => ({ ini, fin: ini + 1, regla, clase: 'puntuacion', mensaje: '', escrito: '"', propuestas: [p] });
  // «Dijo "leí “eso” ayer".»
  const xs = [a(5, 'comillas', '«'), a(10, 'comillas', '“'), a(12, 'tildes', 'x'), a(14, 'comillas', '”'), a(20, 'punto-dentro', '».')];
  const ini = (i) => E.pareja(xs, xs[i])?.ini ?? null;
  assert.deepEqual([0, 1, 2, 3, 4].map(ini), [20, 14, null, 10, 5]);
  assert.equal(E.pareja(structuredClone(xs), xs[0]).ini, 20);
  assert.equal(E.pareja([xs[4]], xs[4]), null);
  const rs = [a(3, 'raya', '—'), a(9, 'raya', '—')];
  assert.deepEqual([E.pareja(rs, rs[0]).ini, E.pareja(rs, rs[1]).ini], [9, 3]);
});

test('cambiar todas las comillas se lleva también el cierre que mueve el punto, y nada más', () => {
  const a = (ini, regla, p) => ({ ini, fin: ini + 1, regla, clase: 'puntuacion', mensaje: '', escrito: '"', propuestas: p ? [p] : [] });
  const xs = [a(5, 'comillas', '«'), a(12, 'tildes', 'x'), a(20, 'punto-dentro', '».'), a(30, 'comillas', '«'), a(36, 'comillas', '»'), a(40, 'punto-dentro', ').'), a(50, 'comillas', null)];
  assert.deepEqual(E.todasLasComillas(xs).map((x) => x.ini), [5, 20, 30, 36]);
  assert.deepEqual(E.todasLasComillas([]), []);
});

test('corregir todos los diálogos deja fuera lo dudoso y las demás reglas', () => {
  const a = (ini, regla, dudoso) => ({ ini, fin: ini + 1, regla, clase: 'puntuacion', mensaje: '', escrito: '-', propuestas: ['—'], dudoso });
  const xs = [a(0, 'dialogo', false), a(5, 'raya', false), a(9, 'dialogo', true), a(12, 'dialogo')];
  assert.deepEqual(E.todosLosIguales(xs, 'dialogo').map((x) => x.ini), [0, 12]);
  assert.deepEqual(E.todosLosIguales(xs, 'raya'), []);
});

// ─── la revisión a fondo ───

test('un aviso del panel lleva el trozo de texto que lo rodea', () => {
  const t = 'Una frase corta con una cancion dentro.';
  const [antes, palabra, detras] = E.fragmento(t, aviso(24, 'cancion'));
  assert.equal(palabra, 'cancion');
  assert.ok(t.includes(antes.replace('…', '').trimStart()) && t.includes(detras.replace('…', '').trimEnd()));
  const largo = `${'palabra '.repeat(80)}cancion${' palabra'.repeat(80)}`;
  const r = E.fragmento(largo, aviso(640, 'cancion'));
  assert.equal(r[1], 'cancion');
  assert.ok(r.join('').length < 200, String(r.join('').length));
});

test('donde chocan, manda Palma y no el modelo', () => {
  const palma = [aviso(0, 'cancion'), aviso(20, 'arbol')];
  const modelo = [{ ...aviso(3, 'cion o'), modelo: true }, { ...aviso(12, 'telas'), modelo: true }];
  assert.deepEqual(E.une(palma, modelo).map((a) => [a.ini, !!a.modelo]), [[0, false], [12, true], [20, false]]);
  assert.deepEqual(E.une([], []), []);
});

test('la cuenta del panel, en las dos lenguas', () => {
  assert.match(T.resumen('es', 2, 1), /2.*1/);
  assert.match(T.resumen('en', 1, 3), /1.*3/);
  assert.equal(T.leyendo('es', 0.459), 'Leyendo frase a frase: 45 %');
  assert.equal(T.leyendo('en', 0.459), 'Reading each sentence: 45%');
  assert.match(T.ofreceModelos('es', ['es', 'en'], 134), /en el español y el inglés.*una sola vez de GitHub \(134 MB\).*tu texto no se envía/);
  assert.match(T.ofreceModelos('en', ['en'], 66), /in English,.*once from GitHub \(66 MB\).*never sent/);
  assert.equal(T.modelosAyuda('es', ['es', 'en'], [], 0).includes('descargar'), false);
  assert.match(T.modelosAyuda('en', ['es'], ['en'], 66), /Downloaded: Spanish\. To download from GitHub, once: English \(66 MB\)/);
});

/** Un motor de mentira: cada renglón es una frase, y se avisa de su primera letra. */
const falso = (frases, mas = {}) => ({
  frases_hondas: () => frases.join('\n'),
  avisos_hondos: (i, r) => JSON.stringify([aviso(i * 10 + r[0], 'x')]),
  ...mas,
});
const palmaFalsa = (es, en) => falso(es, { revisa_a_fondo: () => '[]', ingleses: () => en.length, ingles_texto: (i) => en[i], ingles_sitios: () => new Uint32Array(), ingles_buenas: () => '' });
const inglesFalso = (en) => falso(en, { hondo_empieza() {}, hondo_prepara() {} });
const LENGUAS = { es: true, en: true };

test('cada modelo se carga solo si hay texto en su lengua', async () => {
  const M = await trae('modelo.ts');
  const pedidos = [];
  let miradas = 0;
  const lector = new M.Lector(async (l) => { pedidos.push(l); return { mira: () => { miradas++; return new Float32Array([l === 'es' ? 1 : 2]); }, free() {} }; });
  const lee = (es, en, l = LENGUAS) => lector.lee(palmaFalsa(es, en), async () => inglesFalso(en), () => assert.fail('no falla'), '', false, l);
  let r = await lee([''], []);
  assert.deepEqual([r.avisos, r.leido, pedidos], [[], 1, []]);
  r = await lee(['a', '', 'b'], []);
  assert.deepEqual([r.avisos.map((a) => a.ini), r.leido, pedidos], [[1, 21], 1, ['es']]);
  assert.ok(r.avisos.every((a) => a.modelo && a.dudoso));
  r = await lee(['a'], ['c'], { es: true, en: false });
  assert.deepEqual([r.avisos.length, pedidos], [1, ['es']]);
  r = await lee(['a'], ['c']);
  assert.deepEqual([r.avisos.map((a) => a.ini), pedidos], [[1, 2], ['es', 'en']]);
  // Lo ya leído no se lee otra vez, y la misma frase en otra lengua es otra.
  assert.equal(miradas, 3);
  await lee(['c'], ['c'], { es: false, en: true });
  assert.equal(miradas, 3);
  await lee(['c'], ['c']);
  assert.equal(miradas, 4);
});

test('si falta un modelo se dice, y si uno falla el otro sigue', async () => {
  const M = await trae('modelo.ts');
  const calla = console.warn;
  console.warn = () => undefined;
  let hay = false;
  let rompe = false;
  const lector = new M.Lector(async (l) => (l === 'en' && !hay ? null : { mira: () => { if (rompe && l === 'en') throw new Error('roto'); return new Float32Array([1]); }, free() {} }));
  let caidas = 0;
  const lee = () => lector.lee(palmaFalsa(['a'], ['c']), async () => inglesFalso(['c']), () => caidas++, '', false, LENGUAS);
  let r = await lee();
  assert.deepEqual([r.avisos.length, r.leido, r.faltan, r.falla], [1, 1, ['en'], false]);
  hay = true;
  assert.deepEqual((await lee()).faltan, ['en'], 'no se vuelve a buscar hasta que se le diga');
  lector.olvida();
  r = await lee();
  assert.deepEqual([r.avisos.length, r.faltan], [2, []]);
  lector.olvida();
  rompe = true;
  for (let i = 0; i < 5; i++) {
    r = await lee();
    assert.deepEqual([r.avisos.length, r.leido, r.falla], [1, 1, true]);
  }
  assert.equal(caidas, 3, 'tras tres fallos no se insiste');
  console.warn = calla;
});

test('un texto largo se lee a ratos', async () => {
  const M = await trae('modelo.ts');
  const lector = new M.Lector(async () => ({ mira: () => { const t = performance.now(); while (performance.now() - t < 40); return new Float32Array([1]); }, free() {} }));
  const frases = Array.from({ length: 20 }, (_, i) => `frase ${i}`);
  const leidos = [];
  for (let n = 0; n < 10; n++) {
    const r = await lector.lee(palmaFalsa(frases, []), async () => null, () => undefined, '', false, LENGUAS);
    leidos.push(r.leido);
    if (r.leido === 1) break;
  }
  assert.ok(leidos.length > 1 && leidos.at(-1) === 1 && leidos.every((x, i) => i === 0 || x > leidos[i - 1]), String(leidos));
});

test('aunque prepararlo gaste todo el rato, siempre se lee algo más', async () => {
  const M = await trae('modelo.ts');
  const tarda = (ms) => { const t = performance.now(); while (performance.now() - t < ms); };
  const lector = new M.Lector(async () => ({ mira: () => { tarda(350); return new Float32Array([1]); }, free() {} }));
  const leidos = [];
  for (let n = 0; n < 5; n++) leidos.push((await lector.lee(palmaFalsa(['a', 'b', 'c'], ['d', 'e', 'f']), async () => inglesFalso(['d', 'e', 'f']), () => undefined, '', false, LENGUAS)).leido);
  assert.deepEqual(leidos.map((x) => Math.round(x * 6)), [2, 4, 6, 6, 6]);
});

test('si cambia lo que se propone, la lista ya no es igual', async () => {
  const a = aviso(3, 'si');
  assert.ok(E.iguales([a], [{ ...a }]));
  assert.ok(!E.iguales([a], [{ ...a, propuestas: ['otra'] }]));
  assert.ok(!E.iguales([a], [{ ...a, mensaje: 'otro' }]));
  assert.ok(!E.iguales([a], []));
});

test('los modelos que descarga Obsidian son los de esta carpeta', async () => {
  const G = await trae('../../obsidian/src/modelos.ts');
  for (const l of G.LENGUAS) {
    const f = readFileSync(new URL(`../../../datos/palma-modelo-${l}-1.bin`, import.meta.url));
    assert.equal(f.length, G.MODELOS[l].bytes);
    assert.equal(createHash('sha256').update(f).digest('hex'), G.MODELOS[l].sha256);
    assert.ok(f.length < 100e6, 'GitHub no admite más de 100 MB');
    assert.match(G.MODELOS[l].url, new RegExp(`^https://raw\\.githubusercontent\\.com/DuckTapeKiller/palma-obsidian/main/modelos/palma-modelo-${l}-1\\.bin$`));
  }
});

const S = await trae('sinonimos.ts');
test('la palabra del cursor o la seleccionada', () => {
  const t = 'Una canción, y «otra».';
  const en = (a, b = a) => { const w = S.palabraEn(t, a, b); return w && t.slice(w.ini, w.fin); };
  assert.equal(en(6), 'canción');
  assert.equal(en(4), 'canción');
  assert.equal(en(11), 'canción');
  assert.equal(en(12), null);
  assert.equal(en(3, 12), 'canción');
  assert.equal(en(0, 11), null);
  assert.equal(en(t.length), null);
  assert.equal(S.palabraEn('', 0, 0), null);
});

test('los sinónimos se buscan cerca y vuelven a su sitio del texto', async () => {
  const delante = `${'Una línea cualquiera.\n'.repeat(200)}`;
  const texto = `${delante}Me gusta esta cancion triste.${'\nOtra línea.'.repeat(200)}`;
  const pedidos = [];
  const busca = async (t, sitio) => {
    pedidos.push(t);
    const escrito = /^[\p{L}]+/u.exec(t.slice(sitio))[0];
    return escrito === 'canción' ? { ini: sitio, fin: sitio + 7, escrito, idioma: 'es', grupos: [[{ ini: sitio, fin: sitio + 7, texto: 'melodía' }, { ini: sitio - 5, fin: sitio + 7, texto: 'este cantar' }]] } : null;
  };
  const a = { ...aviso(texto.indexOf('cancion'), 'cancion'), propuestas: ['canción'] };
  assert.equal(await S.sentidosEn(busca, texto, a.ini), null);
  const s = await S.sentidosDe(busca, texto, a);
  assert.ok(pedidos.every((t) => t.length < 2000));
  const pon = (o) => `${texto.slice(0, o.ini)}${o.pone}${texto.slice(o.fin)}`;
  assert.equal(s.titulo, 'canción');
  assert.equal(pon(s.grupos[0][0]), texto.replace('cancion', 'melodía'));
  assert.equal(pon(s.grupos[0][1]), texto.replace('esta cancion', 'este cantar'));
  // Una sola línea enorme no se manda entera.
  pedidos.length = 0;
  await S.sentidosEn(busca, 'palabra '.repeat(50000), 200000);
  assert.ok(pedidos[0].length < 10000);
});

test('el botón se oculta y vuelve por dominios', async () => {
  await A.botonEn('a.es', false);
  await A.botonEn('a.es', false);
  assert.deepEqual((await A.lee()).sinBoton, ['a.es']);
  await A.botonEn('a.es', true);
  assert.deepEqual((await A.lee()).sinBoton, []);
});
