import { texto, type Clave, type Idioma } from './textos';

/** Un elemento de la página que tiene que estar. */
export function por(id: string): HTMLElement {
  const e = document.getElementById(id);
  if (!e) throw new Error(`Falta #${id}`);
  return e;
}

/** Lo mismo para una casilla o un campo de una línea. */
export function campo(id: string): HTMLInputElement {
  const e = por(id);
  if (!(e instanceof HTMLInputElement)) throw new Error(`#${id} no es un campo`);
  return e;
}

/** Pone los textos de la página en el idioma elegido: los que llevan `data-t` y los que llevan `data-etiqueta`. */
export function traduce(i: Idioma): void {
  document.documentElement.lang = i;
  for (const e of document.querySelectorAll<HTMLElement>('[data-t]')) e.textContent = texto(i, e.dataset.t as Clave);
  for (const e of document.querySelectorAll<HTMLElement>('[data-etiqueta]')) e.setAttribute('aria-label', texto(i, e.dataset.etiqueta as Clave));
}

export const teclaAyuda = (): string => (/Mac|iPhone|iPad/.test(navigator.userAgent) ? '⌘ .' : 'Ctrl .');
