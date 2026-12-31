import assert from 'node:assert/strict';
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
