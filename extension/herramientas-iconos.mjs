// Dibuja los iconos a partir de iconos/lucio.svg: node herramientas-iconos.mjs
import { chromium } from 'playwright-core';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { chrome } from './test/chrome.mjs';

const svg = readFileSync(new URL('iconos/lucio.svg', import.meta.url), 'utf8');
const n = await chromium.launch({ executablePath: chrome(), args: ['--use-mock-keychain'] });
const p = await n.newPage();
// La tienda de Chrome pide 16 píxeles de aire alrededor del icono de 128.
for (const [t, d] of [[16, 16], [32, 32], [48, 48], [128, 96]]) {
  await p.setViewportSize({ width: t, height: t });
  await p.setContent(`<body style="margin:0;padding:${(t - d) / 2}px">${svg.replace('<svg ', `<svg width="${d}" height="${d}" style="display:block" `)}</body>`);
  await p.screenshot({ path: fileURLToPath(new URL(`iconos/${t}.png`, import.meta.url)), omitBackground: true });
}
await n.close();
