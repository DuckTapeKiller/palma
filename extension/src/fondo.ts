import { CAMBIAN_LOS_AVISOS, apagadas, aprende, ignora, lee, pon } from './ajustes';
import { ext } from './ext';
import iniciar, { Palma, reglas as listaDeReglas } from '../../motor/palma_wasm.js';
import { revisa } from './bilingue';
import iniciarIngles, { Ingles } from '../../motor/palma_ingles.js';
import { reglaQueSeApaga, type Peticion, type Regla } from './tipos';

let motor: Promise<{ palma: Palma; reglas: Regla[] }> | null = null;
let fallos = 0;

/** El inglés pesa y tarda: se carga con el primer texto que lo pida. */
let ingles: Promise<Ingles | null> | null = null;
let fallosIngles = 0;

async function ajustaIngles(m: Ingles, reglas: Regla[]): Promise<void> {
  const a = await lee();
  m.ajusta(apagadas(reglas, a), a.dialecto);
}

const trae = (f: string): Promise<ArrayBuffer> => fetch(ext.runtime.getURL(`motor/${f}`)).then((r) => r.arrayBuffer());

/** `null` si no se puede usar: el español se revisa igual. */
async function cargaIngles(reglas: Regla[]): Promise<Ingles | null> {
  if (fallosIngles > 3) return null;
  ingles ??= (async () => {
    try {
      await iniciarIngles({ module_or_path: ext.runtime.getURL('motor/palma_ingles_bg.wasm') });
      let m = new Ingles('GB');
      try {
        m.completa(new Uint8Array(await trae('languagetool-en.dat')));
      } catch (e) {
        // Sin las reglas de LanguageTool, el inglés se revisa con lo de Harper. El que ha fallado puede haberse quedado a medias.
        console.warn('Palma: no se ha podido leer languagetool-en.dat.', e);
        m = new Ingles('GB');
      }
      await ajustaIngles(m, reglas);
      return m;
    } catch (e) {
      // Aquí, y no donde se espera: varias páginas pueden esperar la misma carga, y es un solo fallo.
      fallaIngles(e);
      return null;
    }
  })();
  return ingles;
}

function fallaIngles(e: unknown): void {
  fallosIngles++;
  ingles = null;
  console.warn('Palma: el motor de inglés ha fallado.', e);
}

function carga(): Promise<{ palma: Palma; reglas: Regla[] }> {
  motor ??= (async () => {
    const [datos, languagetool] = await Promise.all([
      trae('palma.dat'),
      trae('languagetool.dat').catch(() => null),
      iniciar({ module_or_path: ext.runtime.getURL('motor/palma_wasm_bg.wasm') }),
    ]);
    let palma = new Palma(new Uint8Array(datos));
    // Va en un archivo aparte, que se puede cambiar o quitar: sin él, o si el motor ya ha fallado una vez, Palma revisa con lo suyo.
    try {
      if (languagetool && fallos === 0) palma.completa(new Uint8Array(languagetool));
    } catch (e) {
      // El que ha fallado puede haberse quedado a medias.
      palma = new Palma(new Uint8Array(datos));
      console.warn('Palma: no se ha podido leer languagetool.dat.', e);
    }
    const reglas = JSON.parse(listaDeReglas()) as Regla[];
    await ajusta(palma, reglas);
    return { palma, reglas };
  })();
  motor.catch(() => {
    motor = null;
  });
  return motor;
}

async function ajusta(palma: Palma, reglas: Regla[]): Promise<void> {
  const a = await lee();
  palma.ajusta(apagadas(reglas, a), a.palabras.join('\n'), a.en && !a.es, a.variedad, a.comillas === 'inglesas');
}

async function alDia(): Promise<void> {
  const { palma, reglas } = await carga();
  await ajusta(palma, reglas);
  const m = await ingles;
  if (m) await ajustaIngles(m, reglas).catch(fallaIngles);
}

async function atiende(p: Peticion, tab: number | undefined, url: string | undefined): Promise<unknown> {
  switch (p.tipo) {
    case 'revisa': {
      const { palma, reglas } = await carga();
      const a = await lee();
      try {
        return await revisa(palma, p.texto, p.markdown, a, () => cargaIngles(reglas), fallaIngles);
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
      for (const r of p.reglas) await pon(reglaQueSeApaga(r), false);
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
  if (area === 'local' && CAMBIAN_LOS_AVISOS.some((k) => k in c) && (motor ?? ingles)) void alDia();
});

ext.runtime.onInstalled.addListener((d) => {
  if (d.reason === 'install') void ext.tabs.create({ url: ext.runtime.getURL('ajustes.html#hola') });
});

void ext.action.setBadgeBackgroundColor({ color: '#c72a26' });
