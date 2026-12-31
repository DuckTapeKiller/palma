import { cambia } from './ajustes';
import { KOFI, REPOSITORIO } from './enlaces';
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

/** Pone los textos de la página en el idioma elegido: los que llevan `data-t` y los que llevan `data-etiqueta`. También marca la lengua elegida. */
export function traduce(i: Idioma): void {
  document.documentElement.lang = i;
  for (const e of document.querySelectorAll<HTMLElement>('[data-t]')) e.textContent = texto(i, e.dataset.t as Clave);
  campo(`i-${i}`).checked = true;
  for (const e of document.querySelectorAll<HTMLElement>('[data-etiqueta]')) e.setAttribute('aria-label', texto(i, e.dataset.etiqueta as Clave));
}

export const teclaAyuda = (): string => (/Mac|iPhone|iPad/.test(navigator.userAgent) ? '⌘ .' : 'Ctrl .');

/** Lo que comparten la ventanita y los ajustes: la lengua de la esquina y los enlaces. */
export function decora(alCambiar?: () => void): void {
  for (const i of ['es', 'en'] as const) campo(`i-${i}`).addEventListener('change', () => void cambia(() => ({ interfaz: i })).then(() => alCambiar?.()));
  for (const a of document.querySelectorAll<HTMLAnchorElement>('[data-enlace]')) {
    a.href = a.dataset.enlace === 'kofi' ? KOFI : REPOSITORIO;
    a.target = '_blank';
    a.rel = 'noopener noreferrer';
  }
}
