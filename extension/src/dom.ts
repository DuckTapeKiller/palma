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

export const teclaAyuda = (): string => (/Mac|iPhone|iPad/.test(navigator.userAgent) ? '⌘ .' : 'Ctrl .');
