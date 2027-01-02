import type { Aviso, Sinonimos } from './tipos';

/** Un sinónimo: lo que se lee, y el cambio que hace en el texto. */
export interface Opcion {
  ve: string;
  ini: number;
  fin: number;
  pone: string;
}

/** Los sinónimos de lo que hay escrito entre `ini` y `fin`, por sentidos. */
export interface Sentidos {
  ini: number;
  fin: number;
  escrito: string;
  /** La palabra, ya corregida si estaba mal. */
  titulo: string;
  idioma: 'es' | 'en';
  grupos: Opcion[][];
}

/** Pide al motor los de la palabra que hay en ese sitio. */
export type Busca = (texto: string, sitio: number) => Promise<Sinonimos | null>;

const CERCA = 800;
const LEJOS = 4000;

/** Las líneas de alrededor: bastan para saber en qué lengua está escrita la palabra. Una línea sin fin se corta entre palabras. */
function alrededor(texto: string, ini: number, fin: number): [number, number] {
  let a = texto.lastIndexOf('\n', Math.max(0, ini - CERCA) - 1) + 1;
  if (ini <= CERCA) a = 0;
  let b = texto.indexOf('\n', Math.min(texto.length, fin + CERCA));
  if (b < 0) b = texto.length;
  if (ini - a > LEJOS) a = texto.indexOf(' ', ini - LEJOS) + 1;
  if (b - fin > LEJOS) b = texto.lastIndexOf(' ', fin + LEJOS);
  return [Math.min(a, ini), Math.max(b, fin)];
}

const LETRA = /[\p{L}\p{M}\p{N}]/u;
/** La palabra seleccionada o la del cursor. `null` si no hay ninguna, o si se ha seleccionado más de una. */
export function palabraEn(texto: string, ini: number, fin: number): { ini: number; fin: number } | null {
  const sel = texto.slice(ini, fin);
  if (/\S\s+\S/.test(sel)) return null;
  let a = ini === fin ? ini : ini + sel.length - sel.trimStart().length;
  let b = a;
  while (a > 0 && LETRA.test(texto.charAt(a - 1))) a--;
  while (b < texto.length && LETRA.test(texto.charAt(b))) b++;
  return /\p{L}/u.test(texto.slice(a, b)) ? { ini: a, fin: b } : null;
}

/** Los sinónimos de la palabra que hay en `sitio`. */
export async function sentidosEn(busca: Busca, texto: string, sitio: number): Promise<Sentidos | null> {
  const [d, hasta] = alrededor(texto, sitio, sitio);
  const s = await busca(texto.slice(d, hasta), sitio - d);
  if (!s?.grupos.length) return null;
  return { ini: s.ini + d, fin: s.fin + d, escrito: s.escrito, titulo: s.escrito, idioma: s.idioma, grupos: s.grupos.map((g) => g.map((o) => ({ ve: o.texto, ini: o.ini + d, fin: o.fin + d, pone: o.texto }))) };
}

/** Los de la palabra que propone un aviso. Se buscan en la frase corregida, y elegir uno corrige y cambia a la vez. */
export async function sentidosDe(busca: Busca, texto: string, a: Aviso): Promise<Sentidos | null> {
  const buena = a.propuestas[0] ?? '';
  if (!/^[\p{L}-]+$/u.test(buena) || texto.slice(a.ini, a.fin) !== a.escrito) return null;
  const [d, hasta] = alrededor(texto, a.ini, a.fin);
  const ini = a.ini - d;
  const t = texto.slice(d, a.ini) + buena + texto.slice(a.fin, hasta);
  const s = await busca(t, ini);
  // En inglés, la palabra puede seguir en la partícula: «gave up».
  const fin = s?.fin ?? 0;
  if (!s?.grupos.length || s.ini !== ini || fin < ini + buena.length) return null;
  const sobra = buena.length - (a.fin - a.ini);
  const grupos = s.grupos.map((g) =>
    g.map((o) => {
      // El sinónimo puede llevarse el artículo o el adjetivo de al lado, pero siempre la palabra entera.
      const [x, y] = [Math.min(o.ini, ini), Math.max(o.fin, fin)];
      return { ve: o.texto, ini: x + d, fin: y - sobra + d, pone: t.slice(x, o.ini) + o.texto + t.slice(o.fin, y) };
    }),
  );
  const hastaAqui = fin - sobra + d;
  return { ini: a.ini, fin: hastaAqui, escrito: texto.slice(a.ini, hastaAqui), titulo: s.escrito, idioma: s.idioma, grupos };
}
