import { apagadas, aprende, ignora, lee, pon } from './ajustes';
import { ext } from './ext';
import iniciar, { Lucio, reglas as listaDeReglas } from '../../motor/lucio_wasm.js';
import type { Aviso, Peticion, Regla } from './tipos';

let motor: Promise<{ lucio: Lucio; reglas: Regla[] }> | null = null;
let fallos = 0;

function carga(): Promise<{ lucio: Lucio; reglas: Regla[] }> {
  motor ??= (async () => {
    const [datos] = await Promise.all([
      fetch(ext.runtime.getURL('motor/lucio.dat')).then((r) => r.arrayBuffer()),
      iniciar({ module_or_path: ext.runtime.getURL('motor/lucio_wasm_bg.wasm') }),
    ]);
    const lucio = new Lucio(new Uint8Array(datos));
    const reglas = JSON.parse(listaDeReglas()) as Regla[];
    await ajusta(lucio, reglas);
    return { lucio, reglas };
  })();
  motor.catch(() => {
    motor = null;
  });
  return motor;
}

async function ajusta(lucio: Lucio, reglas: Regla[]): Promise<void> {
  const a = await lee();
  lucio.ajusta(apagadas(reglas, a).join('\n'), a.palabras.join('\n'));
}

async function alDia(): Promise<void> {
  const { lucio, reglas } = await carga();
  await ajusta(lucio, reglas);
}

async function atiende(p: Peticion, tab: number | undefined, url: string | undefined): Promise<unknown> {
  switch (p.tipo) {
    case 'revisa': {
      const { lucio } = await carga();
      try {
        return JSON.parse(lucio.revisa(p.texto, p.markdown)) as Aviso[];
      } catch (e) {
        // Un motor que ha fallado puede haberse quedado a medias: se hace otro, pero no sin fin, que cada uno ocupa sitio.
        fallos++;
        if (fallos <= 3) motor = null;
        throw e;
      }
    }
    case 'reglas':
      return (await carga()).reglas;
    // El motor se pone al día antes de contestar: la página vuelve a revisar en cuanto recibe la respuesta.
    case 'aprende':
      await aprende(p.palabra);
      return alDia();
    case 'apaga':
      await pon(p.regla, false);
      return alDia();
    case 'ignora':
      return ignora(p.clave);
    case 'dominio':
      return url ? new URL(url).hostname : null;
    case 'cuenta':
      if (tab !== undefined) await ext.action.setBadgeText({ tabId: tab, text: p.cuantos ? String(Math.min(p.cuantos, 999)) : '' });
      return null;
    case 'abre-ajustes':
      return ext.runtime.openOptionsPage();
  }
}

ext.runtime.onMessage.addListener((p: Peticion, quien, responde) => {
  atiende(p, quien.tab?.id, quien.tab?.url).then(
    (r) => {
      responde({ bien: r ?? null });
    },
    (e: unknown) => {
      responde({ mal: e instanceof Error ? e.message : 'error' });
    },
  );
  return true;
});

// Cuando cambian las reglas o el diccionario, el motor se entera aquí; las páginas vuelven a pedir la revisión por su cuenta.
ext.storage.onChanged.addListener((c, area) => {
  if (area === 'local' && ('reglas' in c || 'palabras' in c) && motor) void alDia();
});

ext.runtime.onInstalled.addListener((d) => {
  if (d.reason === 'install') void ext.tabs.create({ url: ext.runtime.getURL('ajustes.html#hola') });
});

void ext.action.setBadgeBackgroundColor({ color: '#c8472f' });
