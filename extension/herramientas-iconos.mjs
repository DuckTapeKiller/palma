// Dibuja los iconos con el logo elegido en src/logo.ts, o con otro: node herramientas-iconos.mjs [isla|ene|cursor|mano|letra]
import { chromium } from 'playwright-core';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { ELEGIDO, fondoDe, trazos } from './src/logo.ts';
import { chrome } from './test/chrome.mjs';

const id = process.argv[2] ?? ELEGIDO;
const rect = (x, y, w, h, c) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${c}"/>`;
const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" shape-rendering="crispEdges">${rect(0, 0, 16, 16, fondoDe(id))}${trazos(id).map((t) => rect(t.x, t.y, t.width, 1, t.fill)).join('')}</svg>\n`;
writeFileSync(new URL('iconos/palma.svg', import.meta.url), svg);
const n = await chromium.launch({ executablePath: chrome(), args: ['--use-mock-keychain'] });
const p = await n.newPage();
// La tienda de Chrome pide 16 píxeles de aire alrededor del icono de 128. Todos los lados son múltiplos de 16.
for (const [t, d] of [[16, 16], [32, 32], [48, 48], [128, 96]]) {
  await p.setViewportSize({ width: t, height: t });
  await p.setContent(`<body style="margin:0;padding:${(t - d) / 2}px">${svg.replace('<svg ', `<svg width="${d}" height="${d}" style="display:block" `)}</body>`);
  await p.screenshot({ path: fileURLToPath(new URL(`iconos/${t}.png`, import.meta.url)), omitBackground: true });
}
await n.close();
