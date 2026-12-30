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
  name: 'Lucio, corrector de español',
  short_name: 'Lucio',
  version,
  description: 'Ortografía, tildes y gramática del español mientras escribes. Todo ocurre en tu ordenador: nada se envía a ninguna parte.',
  default_locale: undefined,
  icons: { 16: 'iconos/16.png', 32: 'iconos/32.png', 48: 'iconos/48.png', 128: 'iconos/128.png' },
  action: { default_popup: 'menu.html', default_title: 'Lucio', default_icon: { 16: 'iconos/16.png', 32: 'iconos/32.png' } },
  options_ui: { page: 'ajustes.html', open_in_tab: true },
  permissions: ['storage', 'activeTab'],
  content_scripts: [{ matches: ['http://*/*', 'https://*/*'], all_frames: true, match_about_blank: true, match_origin_as_fallback: true, js: ['pagina.js'], run_at: 'document_idle' }],
  // El motor es WebAssembly y va dentro de la extensión.
  content_security_policy: { extension_pages: "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'" },
};

const manifiestos = {
  chrome: { ...comun, minimum_chrome_version: '120', background: { service_worker: 'fondo.js' } },
  firefox: {
    ...comun,
    background: { scripts: ['fondo.js'] },
    browser_specific_settings: {
      gecko: { id: 'lucio@casaamarillaroja.github.io', strict_min_version: '140.0', data_collection_permissions: { required: ['none'] } },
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
  cpSync(join(aqui, 'iconos'), join(a, 'iconos'), { recursive: true, filter: (f) => !f.endsWith('.svg') });
  for (const f of ['lucio.dat', 'lucio_wasm_bg.wasm']) cpSync(join(aqui, '../motor', f), join(a, 'motor', f));
  for (const f of ['LICENSE', 'NOTICE']) cpSync(join(aqui, '..', f), join(a, f));
  writeFileSync(join(a, 'manifest.json'), `${JSON.stringify(manifiesto, null, 2)}\n`);
}
console.log(`Listo: ${raiz}`);
