// Construye la extensión para Chrome y para Firefox: node build.mjs [--pruebas]
import { build } from 'esbuild';
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const pruebas = process.argv.includes('--pruebas');
const raiz = join(aqui, pruebas ? 'dist-pruebas' : 'dist');
const { version } = JSON.parse(readFileSync(join(aqui, 'package.json'), 'utf8'));

const comun = {
  manifest_version: 3,
  name: '__MSG_nombre__',
  short_name: 'Palma',
  version,
  description: '__MSG_descripcion__',
  default_locale: 'en',
  icons: { 16: 'iconos/16.png', 32: 'iconos/32.png', 48: 'iconos/48.png', 128: 'iconos/128.png' },
  action: { default_popup: 'menu.html', default_title: 'Palma', default_icon: { 16: 'iconos/16.png', 32: 'iconos/32.png' } },
  options_ui: { page: 'ajustes.html', open_in_tab: true },
  permissions: ['storage', 'activeTab', 'contextMenus'],
  content_scripts: [{ matches: ['http://*/*', 'https://*/*'], all_frames: true, match_about_blank: true, match_origin_as_fallback: true, js: ['pagina.js'], run_at: 'document_idle' }],
  // El motor es WebAssembly y va dentro de la extensión.
  content_security_policy: { extension_pages: "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'" },
};

/** Lo que enseña el propio navegador, en el idioma en que esté. */
const NOMBRES = {
  es: { nombre: 'Palma, corrector de español e inglés', descripcion: 'Corrige el español y el inglés mientras escribes, y reconoce solo cada idioma. Todo ocurre en tu ordenador: nada se envía.' },
  en: { nombre: 'Palma, Spanish and English checker', descripcion: 'Checks your Spanish and English as you write, and tells them apart by itself. It all happens on your computer: nothing is sent.' },
};

const manifiestos = {
  chrome: { ...comun, minimum_chrome_version: '120', background: { service_worker: 'fondo.js' } },
  firefox: {
    ...comun,
    background: { scripts: ['fondo.js'] },
    browser_specific_settings: {
      gecko: { id: 'palma@ducktapekiller.github.io', strict_min_version: '140.0', data_collection_permissions: { required: ['none'] } },
      gecko_android: { strict_min_version: '142.0' },
    },
  },
};

for (const [nombre, manifiesto] of Object.entries(manifiestos)) {
  const a = join(raiz, nombre);
  rmSync(a, { recursive: true, force: true });
  mkdirSync(join(a, 'motor'), { recursive: true });
  await build({
    entryPoints: { fondo: join(aqui, 'src/fondo.ts'), pagina: join(aqui, 'src/pagina/index.ts'), menu: join(aqui, 'src/menu.ts'), ajustes: join(aqui, 'src/pagina-ajustes.ts') },
    outdir: a,
    bundle: true,
    format: 'iife',
    target: ['chrome120', 'firefox140'],
    loader: { '.css': 'text' },
    define: { __PRUEBAS__: String(pruebas), 'import.meta.url': '""' },
    charset: 'utf8',
    legalComments: 'none',
    logLevel: 'warning',
  });
  for (const f of ['menu.html', 'ajustes.html', 'estilo.css']) cpSync(join(aqui, 'src/paginas', f), join(a, f));
  cpSync(join(aqui, 'iconos'), join(a, 'iconos'), { recursive: true });
  for (const f of ['palma.dat', 'languagetool.dat', 'languagetool-en.dat', 'palma_wasm_bg.wasm', 'palma_modelo_bg.wasm', 'palma_ingles_bg.wasm', 'sinonimos.txt', 'sinonimos-en.txt']) cpSync(join(aqui, '../motor', f), join(a, 'motor', f));
  for (const l of ['es', 'en']) cpSync(join(aqui, `../datos/palma-modelo-${l}-1.bin`), join(a, `motor/palma-modelo-${l}.bin`));
  for (const f of ['LICENSE', 'NOTICE']) cpSync(join(aqui, '..', f), join(a, f));
  cpSync(join(aqui, '../terceros/harper/LICENSE'), join(a, 'LICENSE-Harper.txt'));
  cpSync(join(aqui, '../datos/languagetool/COPYING.txt'), join(a, 'LICENSE-LanguageTool.txt'));
  cpSync(join(aqui, '../datos/sinonimos-en/LICENSE-WordNet.md'), join(a, 'LICENSE-WordNet.md'));
  for (const [i, m] of Object.entries(NOMBRES)) {
    mkdirSync(join(a, '_locales', i), { recursive: true });
    writeFileSync(join(a, '_locales', i, 'messages.json'), `${JSON.stringify(Object.fromEntries(Object.entries(m).map(([k, message]) => [k, { message }])), null, 2)}\n`);
  }
  writeFileSync(join(a, 'manifest.json'), `${JSON.stringify(manifiesto, null, 2)}\n`);
}
console.log(`Listo: ${raiz}`);
