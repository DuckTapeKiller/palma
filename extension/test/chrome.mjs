// El Chrome de pruebas de Playwright: el Chrome normal no acepta extensiones sin empaquetar desde la línea de órdenes.
import { existsSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

export function chrome() {
  if (process.env.CHROMIUM) return process.env.CHROMIUM;
  const c = join(homedir(), 'Library/Caches/ms-playwright');
  const v = existsSync(c) ? readdirSync(c).filter((d) => /^chromium-\d+$/.test(d)).sort((a, b) => b.slice(9) - a.slice(9)) : [];
  for (const d of v)
    for (const a of ['chrome-mac-arm64', 'chrome-mac-x64']) {
      const e = join(c, d, a, 'Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing');
      if (existsSync(e)) return e;
    }
  throw new Error('Falta Chrome for Testing: pon su ruta en CHROMIUM.');
}
