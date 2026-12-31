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
  motor: ['wasm:palma_wasm_bg.wasm', 'datos:palma.dat', 'languagetool:languagetool.dat', 'ingles:palma_ingles_bg.wasm', 'reglasIngles:languagetool-en.dat'].map((x) => x.split(':')).map(([n, f]) => `export const ${n} = "${gzipSync(motor(f), { level: 9 }).toString('base64')}";`).join('\n'),
  reglas: `export default ${reglas()};`,
};

await build({
  ...comun,
  entryPoints: [join(aqui, 'src/main.ts')],
  outfile: join(aqui, 'main.js'),
  format: 'cjs',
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
