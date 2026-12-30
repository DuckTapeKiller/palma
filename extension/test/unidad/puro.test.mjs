import assert from 'node:assert/strict';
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
  assert.deepEqual(A.apagadas(r, { reglas: { b: true, c: false } }), ['c']);
});
