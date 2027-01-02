import { CAMBIAN_LOS_AVISOS, apagadas, aprende, botonEn, idioma, ignora, lee, pon } from './ajustes';
import { ext } from './ext';
import iniciar, { Palma, reglas as listaDeReglas } from '../../motor/palma_wasm.js';
import { revisa, trozosIngleses } from './bilingue';
import { Lector } from './modelo';
import iniciarModelo, { Modelo } from '../../motor/palma_modelo.js';
import iniciarIngles, { Ingles } from '../../motor/palma_ingles.js';
import { texto as di } from './textos';
import { reglaQueSeApaga, type OrdenAPagina, type Peticion, type Regla, type Sinonimos } from './tipos';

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

/** Los dos modelos vienen con la extensión, y cada uno espera a que se revise a fondo un texto en su lengua. */
const lector = new Lector(async (l) => {
  const [pesos] = await Promise.all([trae(`palma-modelo-${l}.bin`), iniciarModelo({ module_or_path: ext.runtime.getURL('motor/palma_modelo_bg.wasm') })]);
  return new Modelo(new Uint8Array(pesos));
});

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

/** Los motores que ya tienen su lista de sinónimos: se les da con la primera palabra que los pida. */
const conTesauro = new WeakSet<Palma | Ingles>();
const lista = async (f: string): Promise<string> => new TextDecoder().decode(await trae(f));

/** Los de la palabra que hay en `sitio`, en la lengua en que está escrita. */
async function sinonimos(palma: Palma, reglas: Regla[], texto: string, markdown: boolean, sitio: number): Promise<Sinonimos | null> {
  const a = await lee();
  // Revisar el texto dice qué está en inglés.
  palma.revisa(texto, markdown);
  const trozo = trozosIngleses(palma).find((t) => t.sitios.includes(sitio) || t.sitios.includes(sitio - 1));
  if (!trozo) {
    if (!a.es) return null;
    if (!conTesauro.has(palma)) palma.tesauro(await lista('sinonimos.txt'));
    conTesauro.add(palma);
    const hay = palma.sinonimos(texto, markdown, sitio);
    return hay ? { ...(JSON.parse(hay) as Sinonimos), idioma: 'es' } : null;
  }
  const m = a.en ? await cargaIngles(reglas) : null;
  if (!m) return null;
  try {
    if (!conTesauro.has(m)) m.tesauro(await lista('sinonimos-en.txt'));
    conTesauro.add(m);
    const hay = m.sinonimos(trozo.texto, trozo.sitios, sitio);
    return hay ? { ...(JSON.parse(hay) as Sinonimos), idioma: 'en' } : null;
  } catch (e) {
    fallaIngles(e);
    return null;
  }
}

/** En qué marco de cada pestaña se escribe. Se apunta fuera, porque el navegador apaga este guion cuando no hace falta. */
const marco = (tab: number): string => `marco-${tab}`;

async function abrePanel(tab: number): Promise<boolean> {
  const k = marco(tab);
  const frameId = (await ext.storage.session.get(k))[k] as number | undefined;
  const di = (o: OrdenAPagina, a?: { frameId: number }): Promise<unknown> => (a ? ext.tabs.sendMessage(tab, o, a) : ext.tabs.sendMessage(tab, o)).catch(() => null);
  if (frameId !== undefined && (await di({ tipo: 'abre-panel' }, { frameId })) === true) return true;
  // Si ese marco ya no está, o no se sabe cuál es, el primero que tenga un texto. Se lo abre solo él: la orden llega a todos.
  const ficha = await di({ tipo: 'quien-tiene' });
  return typeof ficha === 'string' && (await di({ tipo: 'abre-panel', ficha })) === true;
}

/** Un motor que ha fallado puede haberse quedado a medias: se hace otro, pero no sin fin, que cada uno ocupa sitio. */
function falla(): void {
  fallos++;
  if (fallos <= 3) motor = null;
}

async function atiende(p: Peticion, tab: number | undefined, url: string | undefined, frameId: number | undefined): Promise<unknown> {
  switch (p.tipo) {
    case 'revisa': {
      const { palma, reglas } = await carga();
      const a = await lee();
      try {
        return await revisa(palma, p.texto, p.markdown, a, () => cargaIngles(reglas), fallaIngles, p.fondo);
      } catch (e) {
        falla();
        throw e;
      }
    }
    case 'sinonimos': {
      const { palma, reglas } = await carga();
      try {
        return await sinonimos(palma, reglas, p.texto, p.markdown, p.sitio);
      } catch (e) {
        falla();
        throw e;
      }
    }
    case 'lee': {
      const { palma, reglas } = await carga();
      return lector.lee(palma, () => cargaIngles(reglas), fallaIngles, p.texto, p.markdown, await lee());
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
    case 'sin-boton':
      return botonEn(p.dominio, false);
    case 'cuenta':
      if (tab !== undefined) {
        await ext.action.setBadgeText({ tabId: tab, text: p.cuantos ? String(Math.min(p.cuantos, 999)) : '' });
        if (frameId !== undefined) await ext.storage.session.set({ [marco(tab)]: frameId });
      }
      return null;
    case 'a-fondo':
      return abrePanel(p.tab);
    case 'abre-ajustes':
      return ext.runtime.openOptionsPage();
  }
}

ext.runtime.onMessage.addListener((p: Peticion, quien, responde) => {
  atiende(p, quien.tab?.id, quien.tab?.url, quien.frameId).then(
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

ext.tabs.onRemoved.addListener((tab) => void ext.storage.session.remove(marco(tab)));

// ─── el menú del botón derecho ───

/** Firefox para Android no tiene ese menú. */
const menu = (ext as { contextMenus?: typeof ext.contextMenus }).contextMenus;

/** El navegador lo recuerda, pero no siempre: se pone cada vez, y si ya estaba solo cambian el idioma y si se ve. */
async function ponMenu(): Promise<void> {
  const a = await lee();
  const o = { title: di(idioma(a), 'sinonimos'), visible: a.encendido };
  menu?.create({ id: 'sinonimos', contexts: ['editable'], documentUrlPatterns: ['http://*/*', 'https://*/*'], ...o }, () => {
    if (ext.runtime.lastError) void menu.update('sinonimos', o);
  });
}
void ponMenu();
ext.storage.onChanged.addListener((c, area) => {
  if (area === 'local' && ('interfaz' in c || 'encendido' in c)) void ponMenu();
});
menu?.onClicked.addListener((i, tab) => {
  const o: OrdenAPagina = { tipo: 'sinonimos' };
  if (tab?.id !== undefined) void ext.tabs.sendMessage(tab.id, o, { frameId: i.frameId ?? 0 }).catch(() => undefined);
});
