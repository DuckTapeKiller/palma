// Deja en otra carpeta el plugin de Obsidian como un repositorio que se construye solo: node herramientas/publica-obsidian.mjs <carpeta>
// Las fuentes son estas; en la otra no se cambia nada a mano. Antes hay que construir el motor (herramientas/motor.sh). Este programa no borra nada.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, statSync, writeFileSync } from 'node:fs';
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { initSync, reglas } from '../motor/palma_wasm.js';

const casa = realpathSync.native(join(dirname(fileURLToPath(import.meta.url)), '..'));
if (!process.argv[2]) throw new Error('Falta la carpeta de destino.');
const pedido = resolve(process.argv[2]);
const destino = existsSync(pedido) ? realpathSync.native(pedido) : join(realpathSync.native(dirname(pedido)), basename(pedido));
const camino = relative(casa, destino);
if (!isAbsolute(camino) && camino !== '..' && !camino.startsWith(`..${sep}`)) throw new Error('El destino tiene que estar fuera de este repositorio.');

// Lo que este programa puso la última vez, con su huella: es lo único que puede cambiar.
const LISTA = '.generado';
const lista = join(destino, LISTA);
if (existsSync(destino) && readdirSync(destino).length > 0 && !existsSync(lista)) throw new Error(`${destino} ya existe y no la hizo este programa.`);

const de = (f) => join(casa, f);
const lee = (f) => readFileSync(de(f), 'utf8');
const git = (...o) => execFileSync('git', ['-C', casa, ...o], { encoding: 'utf8' });

// El motor no está en git: si alguna de sus fuentes es más nueva, no se sabe de qué commit es.
const hecho = statSync(de('motor/palma_ingles_bg.wasm')).mtimeMs;
const nueva = git('ls-files', '-z', 'crates', 'terceros', 'datos/*.dat', 'Cargo.toml', 'Cargo.lock', 'herramientas/motor.sh').split('\0').find((f) => f && existsSync(de(f)) && statSync(de(f)).mtimeMs > hecho);
if (nueva) throw new Error(`Falta construir el motor con herramientas/motor.sh: ha cambiado ${nueva}`);

/** Cambia un trozo que tiene que estar. */
function cambia(t, antes, despues) {
  if (!t.includes(antes)) throw new Error(`No está: ${antes}`);
  return t.replaceAll(antes, despues);
}
/** Quita de `t` lo que va desde `desde` hasta justo antes de `hasta`. */
function quita(t, desde, hasta) {
  const i = t.indexOf(desde);
  const j = hasta === null ? t.length : t.indexOf(hasta, i);
  if (i < 0 || j < 0) throw new Error(`No está: ${desde}`);
  return t.slice(0, i) + t.slice(j);
}

// Todo se prepara en la memoria. El destino no se toca hasta que está entero.
const nuevos = new Map();
const pon = (f, t) => { nuevos.set(f, Buffer.from(t)); };
const copia = (f, donde) => { pon(donde, readFileSync(de(f))); };

for (const f of ['main.ts', 'ajustes.ts', 'editor.ts', 'motor.ts', 'modelos.ts', 'obrero.ts', 'incrustado.d.ts']) {
  pon(`src/${f}`, lee(`obsidian/src/${f}`).replaceAll('../../extension/src/', './palma/').replaceAll('../../motor/', '../motor/'));
}
// Lo que comparte con la extensión. Desde «src/palma», el motor cae en el mismo sitio.
for (const f of ['textos', 'tipos', 'bilingue', 'edicion', 'logo', 'enlaces', 'modelo']) copia(`extension/src/${f}.ts`, `src/palma/${f}.ts`);

// El motor viaja dentro del plugin: sobra la parte de wasm-bindgen que lo descargaría, y con ella la única mención de «fetch».
for (const n of ['palma_wasm', 'palma_modelo', 'palma_ingles']) {
  let t = lee(`motor/${n}.js`);
  t = quita(t, 'async function __wbg_load(', 'function initSync(');
  t = quita(t, 'let __wbg_init_promise;', 'export {');
  t = cambia(t, 'export { initSync, __wbg_init as default };', 'export { initSync };');
  t = cambia(t, 'let wasmModule, wasmInstance, wasm;', 'let wasm;');
  t = cambia(t, '    wasmInstance = instance;\n', '');
  t = cambia(t, '    wasmModule = module;\n', '');
  t = cambia(t, '__wbg_finalize_init(instance, module)', '__wbg_finalize_init(instance)');
  pon(`motor/${n}.js`, t.replaceAll('globalThis.crypto.', 'crypto.'));
  let d = lee(`motor/${n}.d.ts`);
  d = cambia(d, '/* tslint:disable */\n/* eslint-disable */\n\n', '');
  d = quita(d, 'export type InitInput', 'export interface InitOutput');
  d = quita(d, '/**\n * If `module_or_path`', null);
  pon(`motor/${n}.d.ts`, d);
}
const PIEZAS = { wasm: 'palma_wasm_bg.wasm', datos: 'palma.dat', languagetool: 'languagetool.dat', modelo: 'palma_modelo_bg.wasm', ingles: 'palma_ingles_bg.wasm', reglasIngles: 'languagetool-en.dat', sinonimos: 'sinonimos.txt', sinonimosIngles: 'sinonimos-en.txt' };
for (const f of Object.values(PIEZAS)) pon(`motor/${f}.gz`, gzipSync(readFileSync(de(`motor/${f}`)), { level: 9 }));
// Los modelos no caben dentro de main.js: el plugin los descarga de este repositorio.
for (const l of ['es', 'en']) copia(`datos/palma-modelo-${l}-1.bin`, `modelos/palma-modelo-${l}-1.bin`);
pon('motor/piezas.js', Object.entries(PIEZAS).map(([n, f]) => `export { default as ${n} } from './${f}.gz';\n`).join(''));
initSync({ module: readFileSync(de('motor/palma_wasm_bg.wasm')) });
pon('motor/reglas.json', `${JSON.stringify(JSON.parse(reglas()), null, 2)}\n`);

for (const f of ['manifest.json', 'styles.css', 'tsconfig.json', 'eslint.config.mjs', 'stylelint.config.mjs', 'package-lock.json']) copia(`obsidian/${f}`, f);
pon('package.json', cambia(lee('obsidian/package.json'), 'node ../herramientas/obsidian.mjs', 'node construye.mjs'));
for (const f of ['LICENSE', 'NOTICE', ...['palma.svg', 'video.png', 'obsidian.png', 'synonyms.png', 'obsidian-settings-light.png', 'obsidian-settings-dark.png'].map((x) => `imagenes/${x}`)]) copia(f, f);
copia('terceros/harper/LICENSE', 'licencias/LICENSE-Harper.txt');
copia('datos/languagetool/COPYING.txt', 'licencias/LICENSE-LanguageTool.txt');
copia('datos/sinonimos-en/LICENSE-WordNet.md', 'licencias/LICENSE-WordNet.md');
for (const x of readdirSync(de('obsidian/publica'), { recursive: true, withFileTypes: true })) {
  const f = relative(de('obsidian/publica'), join(x.parentPath, x.name));
  if (x.isFile() && x.name !== '.DS_Store') copia(join('obsidian/publica', f), f);
}
pon('.gitignore', 'node_modules/\nmain.js\n.DS_Store\n*.log\n');

const { version } = JSON.parse(lee('obsidian/manifest.json'));
const commit = `${git('rev-parse', '--short', 'HEAD').trim()}${git('status', '--porcelain') ? ' with uncommitted changes' : ''}`;
pon('motor/DE-DONDE-SALE.md', `# Where these files come from

They are built from the main Palma repository, https://github.com/DuckTapeKiller/palma, at commit ${commit}. Do not edit them here.

| File | What it is | Source in the main repository |
| --- | --- | --- |
| \`palma_wasm*\` | The Spanish checker and the language detector | \`crates/palma-core\`, \`crates/palma-wasm\` |
| \`palma_modelo*\` | What runs the small model of the thorough check; the models themselves are in \`modelos/\`, and the plugin downloads them when the user asks | \`crates/palma-modelo\` |
| \`palma_ingles*\` | The English checker, which contains Harper | \`crates/palma-ingles\`, \`terceros/harper\` |
| \`palma.dat.gz\` | Spanish words and models | \`datos/LEEME.md\` |
| \`languagetool.dat.gz\` | Spanish rules from LanguageTool | \`datos/languagetool\` |
| \`languagetool-en.dat.gz\` | English rules from LanguageTool | \`datos/languagetool-en\` |
| \`sinonimos.txt.gz\` | Spanish synonyms from RLA-ES | \`datos/sinonimos\` |
| \`sinonimos-en.txt.gz\` | English synonyms from Open English WordNet and Moby | \`datos/sinonimos-en\` |
| \`reglas.json\` | The list of rules shown in the settings | \`crates/palma-core\` |

The two \`.js\` files are written by wasm-bindgen. The part that could download the engine has been removed, because the engine is already inside the plugin.
`);

// Ahora sí, el destino.
const huella = (t) => createHash('sha256').update(t).digest('hex');
const viejos = new Map(existsSync(lista) ? readFileSync(lista, 'utf8').split('\n').filter(Boolean).map((l) => [l.slice(66), l.slice(0, 64)]) : []);
const mira = (f) => lstatSync(join(destino, f), { throwIfNoEntry: false });
const ajenos = [];
for (const f of new Set([...nuevos.keys(), ...viejos.keys()])) {
  const partes = f.split(sep);
  if (isAbsolute(f) || partes.includes('..') || partes[0] === '.git') throw new Error(`${LISTA} nombra algo que no es de este programa: ${f}`);
  // Un enlace llevaría a escribir en otro sitio.
  if (partes.some((_, i) => mira(partes.slice(0, i + 1).join(sep))?.isSymbolicLink())) ajenos.push(`${f} (es un enlace o está dentro de uno)`);
  else if (mira(f)) {
    const h = mira(f).isFile() ? huella(readFileSync(join(destino, f))) : '';
    if (h !== viejos.get(f) && !(nuevos.has(f) && h === huella(nuevos.get(f)))) ajenos.push(f);
  }
}
if (ajenos.length > 0 && ajenos.every((f) => f === 'package.json' || f === 'package-lock.json')) throw new Error(`No se ha tocado nada. Dependabot ha subido versiones en el destino: antes, node herramientas/trae-dependencias.mjs ${destino}`);
if (ajenos.length > 0) throw new Error(`No se ha tocado nada. Esto se ha cambiado a mano en el destino:\n  ${ajenos.join('\n  ')}\nLleva el cambio a este repositorio y deja allí el archivo como estaba.`);

mkdirSync(destino, { recursive: true });
// Con la lista puesta desde el principio, si algo lo interrumpe basta con repetirlo.
if (!existsSync(lista)) writeFileSync(lista, '');
for (const [f, t] of nuevos) {
  mkdirSync(dirname(join(destino, f)), { recursive: true });
  writeFileSync(join(destino, f), t);
}
// Lo que ya no hace falta sigue en la lista hasta que alguien lo quita.
const sobran = [...viejos.keys()].filter((f) => !nuevos.has(f) && mira(f));
writeFileSync(lista, [...[...nuevos].map(([f, t]) => [f, huella(t)]), ...sobran.map((f) => [f, viejos.get(f)])].sort(([x], [y]) => (x < y ? -1 : 1)).map(([f, h]) => `${h}  ${f}\n`).join(''));
console.log(`Plugin ${version} en ${destino}, de ${commit}. Allí falta: npm ci && npm run build`);
if (sobran.length > 0) console.log(`Esto ya no hace falta y se puede quitar a mano:\n  ${sobran.join('\n  ')}`);
