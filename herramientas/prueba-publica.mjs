// Prueba publica-obsidian.mjs en una carpeta temporal, que deja ahí: node herramientas/prueba-publica.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const casa = join(dirname(fileURLToPath(import.meta.url)), '..');
const base = realpathSync(mkdtempSync(join(tmpdir(), 'prueba-publica-')));
const corre = (d) => { const r = spawnSync('node', [join(casa, 'herramientas/publica-obsidian.mjs'), d], { encoding: 'utf8' }); return { bien: r.status === 0, dice: r.stderr + r.stdout }; };
const todo = (d) => Object.fromEntries(readdirSync(d, { recursive: true, withFileTypes: true }).filter((x) => x.isFile()).map((x) => join(x.parentPath, x.name)).sort().map((f) => [f, readFileSync(f, 'base64')]));
const rechaza = (d, que) => { const r = corre(d); assert.ok(!r.bien && que.test(r.dice), `${d}: ${r.dice}`); };
const P = join(base, 'plugin');
const pon = (f, t) => { mkdirSync(dirname(join(P, f)), { recursive: true }); writeFileSync(join(P, f), t); };
const lee = (f) => readFileSync(join(P, f), 'utf8');

rechaza('', /Falta la carpeta/);
for (const d of ['obsidian', '.', '..nueva', 'nueva']) rechaza(join(casa, d), /fuera de este repositorio/);
rechaza(join(casa.toUpperCase(), 'nueva'), /fuera de este repositorio|ENOENT/);
symlinkSync(join(casa, 'obsidian'), join(base, 'enlace'));
rechaza(join(base, 'enlace'), /fuera de este repositorio/);
mkdirSync(join(base, 'boveda/src'), { recursive: true });
writeFileSync(join(base, 'boveda/manifest.json'), '{"id":"palma"}');
writeFileSync(join(base, 'boveda/src/mio.ts'), 'mio');
const antes = todo(join(base, 'boveda'));
rechaza(join(base, 'boveda'), /no la hizo este programa/);
assert.deepEqual(todo(join(base, 'boveda')), antes);
console.log('  bien  rechaza lo que no es suyo');

assert.ok(corre(P).bien);
const limpio = todo(P);
assert.ok(corre(P).bien);
assert.deepEqual(todo(P), limpio);
console.log('  bien  repetirlo no cambia nada');

const mios = { '.git/HEAD': 'x', 'node_modules/a.js': 'x', '.github/FUNDING.yml': 'x', '.github/ISSUE_TEMPLATE/a.md': 'x', 'src/extra/n.ts': 'x', 'CHANGELOG.md': 'x' };
for (const [f, t] of Object.entries(mios)) pon(f, t);
assert.ok(corre(P).bien);
for (const [f, t] of Object.entries(mios)) assert.equal(lee(f), t);
console.log('  bien  respeta lo que se añade');

const leeme = lee('README.md');
const principal = lee('src/main.ts');
pon('README.md', `${leeme}a mano\n`);
pon('src/main.ts', 'a mano');
const tocado = todo(P);
rechaza(P, /src\/main\.ts[\s\S]*README\.md/);
assert.deepEqual(todo(P), tocado);
pon('README.md', leeme);
pon('src/main.ts', principal);
assert.ok(corre(P).bien);
console.log('  bien  se para si algo se ha cambiado a mano');

// Dependabot sube allí la versión del lint: se para, y dice cómo traerla.
const cerrojo = lee('package-lock.json');
pon('package-lock.json', `${cerrojo}\n`);
rechaza(P, /trae-dependencias\.mjs/);
pon('src/main.ts', 'a mano');
rechaza(P, /cambiado a mano[\s\S]*src\/main\.ts/);
pon('src/main.ts', principal);
pon('package-lock.json', cerrojo);
assert.ok(corre(P).bien);
console.log('  bien  avisa de lo que sube Dependabot');

// Interrumpido a medias la primera vez: la lista vacía y solo algunos archivos.
const Q = join(base, 'a-medias');
mkdirSync(join(Q, 'src'), { recursive: true });
writeFileSync(join(Q, '.generado'), '');
writeFileSync(join(Q, 'src/main.ts'), principal);
assert.ok(corre(Q).bien);
assert.deepEqual(Object.values(todo(Q)), Object.values(limpio));
console.log('  bien  se completa si se quedó a medias');

// Un archivo suyo que ya no se genera se queda, y lo dice.
const huella = '2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881'; // sha256 de «x»
pon('licencias/VIEJA.txt', 'x');
const lista = lee('.generado');
writeFileSync(join(P, '.generado'), `${lista}${huella}  licencias/VIEJA.txt\n`);
for (let i = 0; i < 2; i++) assert.match(corre(P).dice, /se puede quitar a mano:\n  licencias\/VIEJA\.txt/);
assert.equal(lee('licencias/VIEJA.txt'), 'x');
writeFileSync(join(P, '.generado'), `${lista}${huella}  ../fuera.txt\n`);
rechaza(P, /no es de este programa/);
console.log('  bien  no borra nada');

const E = join(base, 'con-enlace');
mkdirSync(E);
writeFileSync(join(E, '.generado'), '');
writeFileSync(join(base, 'otro.json'), 'otro');
symlinkSync(join(base, 'otro.json'), join(E, 'package.json'));
rechaza(E, /package\.json \(es un enlace/);
assert.equal(readFileSync(join(base, 'otro.json'), 'utf8'), 'otro');
assert.ok(!existsSync(join(E, 'src')));
console.log('  bien  no escribe a través de un enlace');
