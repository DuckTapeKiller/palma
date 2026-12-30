import { ext } from './ext';
import type { Peticion } from './tipos';

/** Pide algo al fondo de la extensión. */
export async function pide<T>(p: Peticion): Promise<T> {
  const r = await ext.runtime.sendMessage<Peticion, { bien?: T; mal?: string } | undefined>(p);
  if (!r || r.mal !== undefined) throw new Error(r?.mal ?? 'sin respuesta');
  return r.bien as T;
}
