import { CAMBIAN_LOS_AVISOS, lee } from '../ajustes';
import { ext } from '../ext';
import { pide } from '../pide';
import { Vigila } from './vigila';

let v: Vigila | null = null;

/** El dominio que cuenta es el de la pestaña, también dentro de un marco. */
async function dominio(): Promise<string> {
  try {
    return window.top?.location.hostname ?? location.hostname;
  } catch {
    const a = location.ancestorOrigins as DOMStringList | undefined;
    const raiz = a?.[a.length - 1];
    if (raiz) return new URL(raiz).hostname;
    // Firefox no se lo dice a la página; el fondo de la extensión sí lo sabe.
    return (await pide<string | null>({ tipo: 'dominio' }).catch(() => null)) ?? location.hostname;
  }
}

async function ajusta(): Promise<void> {
  const a = await lee();
  const si = a.encendido && !(a.sitios.length && a.sitios.includes(await dominio()));
  if (!si) {
    v?.para();
    v = null;
    return;
  }
  v ??= new Vigila(document, pide);
  v.ponIgnorados(a.ignorados);
}

ext.storage.onChanged.addListener((c, area) => {
  if (area !== 'local') return;
  void ajusta().then(() => {
    // Se da un momento al fondo para que ponga al día el motor.
    if (CAMBIAN_LOS_AVISOS.some((k) => k in c)) setTimeout(() => v?.otraVez(), 200);
  });
});

void ajusta();
