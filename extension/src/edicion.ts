import type { Aviso } from './tipos';

/**
 * Mientras llega la revisión nueva, coloca los avisos de `antes` en `ahora`. Se supone un solo cambio, el tramo que difiere;
 * los avisos que lo tocan desaparecen. La idea es de Harper (`spanMapping.ts`, Apache-2.0).
 */
export function recoloca(avisos: Aviso[], antes: string, ahora: string): Aviso[] {
  if (antes === ahora) return avisos;
  const n = Math.min(antes.length, ahora.length);
  let p = 0;
  while (p < n && antes[p] === ahora[p]) p++;
  let s = 0;
  while (s < n - p && antes[antes.length - 1 - s] === ahora[ahora.length - 1 - s]) s++;
  const finViejo = antes.length - s;
  const salto = ahora.length - antes.length;
  return avisos.flatMap((a) => {
    const b = a.fin <= p ? a : a.ini >= finViejo ? { ...a, ini: a.ini + salto, fin: a.fin + salto } : null;
    if (!b) return [];
    return ahora.slice(b.ini, b.fin) === b.escrito ? [b] : [];
  });
}

/** Identifica un aviso por su regla y las palabras de alrededor, sin guardar el texto: solo una huella. */
export function claveDe(texto: string, a: Aviso): string {
  const t = `${a.regla}|${texto.slice(Math.max(0, a.ini - 24), a.ini)}|${a.escrito}|${texto.slice(a.fin, a.fin + 24)}`;
  let h = 0xcbf29ce484222325n;
  for (const b of new TextEncoder().encode(t)) h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  return h.toString(36);
}
