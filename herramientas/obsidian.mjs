// Construye main.js con el motor y sus datos dentro: node herramientas/obsidian.mjs
import { readFileSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { initSync, reglas } from '../motor/palma_wasm.js';

const aqui = join(dirname(fileURLToPath(import.meta.url)), '../obsidian');
const { build } = createRequire(join(aqui, 'package.json'))('esbuild');
const motor = (f) => readFileSync(join(aqui, '../motor', f));
const comun = { bundle: true, target: 'es2022', charset: 'utf8', legalComments: 'none', logLevel: 'warning', define: { 'import.meta.url': '""' } };

const obrero = await build({ ...comun, entryPoints: [join(aqui, 'src/obrero.ts')], format: 'iife', write: false, minify: true });
initSync({ module: motor('palma_wasm_bg.wasm') });
const dentro = {
  obrero: `export default ${JSON.stringify(obrero.outputFiles[0].text)};`,
  motor: ['wasm:palma_wasm_bg.wasm', 'datos:palma.dat', 'languagetool:languagetool.dat', 'modelo:palma_modelo_bg.wasm', 'ingles:palma_ingles_bg.wasm', 'reglasIngles:languagetool-en.dat', 'sinonimos:sinonimos.txt', 'sinonimosIngles:sinonimos-en.txt'].map((x) => x.split(':')).map(([n, f]) => `export const ${n} = "${gzipSync(motor(f), { level: 9 }).toString('base64')}";`).join('\n'),
  reglas: `export default ${reglas()};`,
};

const banner = `/*! Palma, by DuckTapeKiller. Apache-2.0. Source, licences and credits: https://github.com/DuckTapeKiller/palma-obsidian
It contains Harper (Apache-2.0), rules and dictionaries from LanguageTool (LGPL-2.1-or-later), synonyms from RLA-ES (LGPL-2.1) and data under CC BY-SA 4.0. */`;
await build({
  ...comun,
  entryPoints: [join(aqui, 'src/main.ts')],
  outfile: join(aqui, 'main.js'),
  format: 'cjs',
  banner: { js: banner },
  external: ['obsidian', '@codemirror/state', '@codemirror/view'],
  plugins: [
    {
      name: 'incrustado',
      setup(b) {
        b.onResolve({ filter: /^incrustado:/ }, (a) => ({ path: a.path.slice(11), namespace: 'incrustado' }));
        b.onLoad({ filter: /.*/, namespace: 'incrustado' }, (a) => ({ contents: dentro[a.path], loader: 'js' }));
      },
    },
  ],
});
console.log(`main.js: ${(statSync(join(aqui, 'main.js')).size / 1e6).toFixed(1)} MB`);
