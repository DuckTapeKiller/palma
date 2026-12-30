import { ext } from './ext';
import type { Regla } from './tipos';



export interface Ajustes {
  encendido: boolean;
  /** Dominios donde Lucio calla. */
  sitios: string[];
  /** Reglas cuyo estado ha cambiado la persona respecto al de fábrica. */
  reglas: Record<string, boolean>;
  /** Palabras añadidas al diccionario. */
  palabras: string[];
  /** Avisos que se ha pedido no volver a ver, por regla y contexto. */
  ignorados: string[];
}

export const DE_FABRICA: Ajustes = { encendido: true, sitios: [], reglas: {}, palabras: [], ignorados: [] };
const TOPE_IGNORADOS = 2000;

export async function lee(): Promise<Ajustes> {
  const r = await ext.storage.local.get({ ...DE_FABRICA });
  return r as unknown as Ajustes;
}

let cola: Promise<unknown> = Promise.resolve();
/** Los cambios se hacen de uno en uno, para que dos seguidos no se pisen. */
export function cambia(f: (a: Ajustes) => Partial<Ajustes>): Promise<void> {
  const p = cola.then(async () => {
    await ext.storage.local.set(f(await lee()));
  });
  cola = p.catch(() => undefined);
  return p;
}

export function apagadas(reglas: Regla[], a: Ajustes): string[] {
  return reglas.filter((r) => !(a.reglas[r.id] ?? r.encendida)).map((r) => r.id);
}

export const aprende = (palabra: string): Promise<void> =>
  cambia((a) => ({ palabras: [...new Set([...a.palabras, palabra.trim().toLowerCase()])].filter(Boolean).sort((x, y) => x.localeCompare(y, 'es')) }));

export const pon = (regla: string, encendida: boolean): Promise<void> => cambia((a) => ({ reglas: { ...a.reglas, [regla]: encendida } }));

export const ignora = (clave: string): Promise<void> => cambia((a) => ({ ignorados: [...a.ignorados.filter((x) => x !== clave), clave].slice(-TOPE_IGNORADOS) }));

export const sitio = (dominio: string, encendido: boolean): Promise<void> =>
  cambia((a) => ({ sitios: encendido ? a.sitios.filter((s) => s !== dominio) : [...new Set([...a.sitios, dominio])].sort() }));
