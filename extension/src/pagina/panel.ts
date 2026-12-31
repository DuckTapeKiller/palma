import { logo } from '../logo';
import { fragmento } from '../edicion';
import { idiomaDelAviso, leyendo, resumen, rotulo, texto, type Clave, type Idioma } from '../textos';
import type { Lectura } from '../modelo';
import type { Aviso } from '../tipos';
import { TRAZO, siLaTapan, visible } from './capa';

export interface AccionesDelPanel {
  corrige(a: Aviso, nuevo: string): Promise<boolean>;
  ignora(a: Aviso): Promise<void>;
  /** Lleva la página hasta ese sitio. */
  muestra(a: Aviso): void;
  cierra(): void;
  /** Si la capa se ve de verdad: una página podría taparla para que se pulse sin saberlo. */
  aLaVista(guarda: boolean): boolean;
}

/** La revisión a fondo: una columna a la derecha con todo lo que hay, también lo dudoso. */
export class Panel {
  private readonly caja: HTMLElement;
  private readonly cuenta: HTMLParagraphElement;
  private readonly lista: HTMLOListElement;
  /** Cuánto lleva leído el modelo. */
  private readonly pie: HTMLElement;
  private idioma: Idioma = 'es';
  private acciones: AccionesDelPanel | null = null;
  private tapado = false;

  constructor(
    private readonly d: Document,
    raiz: ShadowRoot,
  ) {
    this.caja = d.createElement('aside');
    this.caja.className = 'panel';
    this.caja.hidden = true;
    this.caja.tabIndex = -1;
    this.cuenta = d.createElement('p');
    this.cuenta.className = 'cuenta';
    this.cuenta.setAttribute('role', 'status');
    this.lista = d.createElement('ol');
    this.pie = d.createElement('footer');
    // Pulsar en el panel no debe quitar el cursor del texto.
    this.caja.addEventListener('mousedown', (e) => { e.preventDefault(); });
    this.caja.addEventListener('keydown', (e) => {
      e.stopPropagation();
      if (e.key === 'Escape') this.acciones?.cierra();
    });
    raiz.append(this.caja);
    siLaTapan(this.caja, (si) => { this.tapado = si; });
  }

  get abierto(): boolean {
    return !this.caja.hidden;
  }

  private di(k: Clave): string {
    return texto(this.idioma, k);
  }

  private boton(clase: string, dice: string, f: () => void, guarda = false): HTMLButtonElement {
    const b = this.d.createElement('button');
    b.type = 'button';
    b.className = clase;
    b.textContent = dice;
    b.addEventListener('click', (e) => {
      if (!e.isTrusted) return;
      if (this.acciones?.aLaVista(guarda) && !(guarda && this.tapado)) f();
      else this.avisa('tapada');
    });
    return b;
  }

  abre(idioma: Idioma, acciones: AccionesDelPanel): void {
    this.idioma = idioma;
    this.acciones = acciones;
    this.caja.lang = idioma;
    this.caja.setAttribute('aria-label', this.di('aFondoTitulo'));
    const cabeza = this.d.createElement('header');
    const dibujo = this.d.createElement('div');
    dibujo.className = 'logo';
    dibujo.append(logo(this.d, 32));
    const dice = this.d.createElement('div');
    const titulo = this.d.createElement('h2');
    titulo.textContent = this.di('aFondoTitulo');
    dice.append(titulo, this.cuenta);
    // Cerrar no toca nada: vale aunque la página tape el panel.
    const cierra = this.d.createElement('button');
    cierra.type = 'button';
    cierra.className = 'cierra';
    cierra.textContent = '×';
    cierra.setAttribute('aria-label', this.di('cierra'));
    cierra.addEventListener('click', () => { acciones.cierra(); });
    cabeza.append(dibujo, dice, cierra);
    this.lista.replaceChildren();
    this.pie.replaceChildren();
    this.caja.replaceChildren(cabeza, this.lista, this.pie);
    this.avisa('revisando');
    this.caja.hidden = false;
    // Con el teclado se sigue desde aquí: el panel está al final de la página. Al cerrarlo, el cursor vuelve al texto.
    this.caja.focus({ preventScroll: true });
  }

  /** Una frase en lugar de la cuenta: que se está revisando, o que algo ha fallado. */
  avisa(k: Clave): void {
    this.cuenta.textContent = this.di(k);
  }

  /** Lo que lleva leído el modelo, y un aviso si no ha podido. */
  lee(l: Lectura | 'falla' | null): void {
    this.pie.textContent = !l ? '' : l !== 'falla' && l.leido < 1 ? leyendo(this.idioma, l.leido) : l === 'falla' || l.falla ? this.di('modeloFalla') : '';
  }

  pinta(texto: string, avisos: Aviso[]): void {
    const posibles = avisos.filter((a) => a.dudoso).length;
    this.cuenta.textContent = avisos.length === 0 ? this.di('nadaAFondo') : `${resumen(this.idioma, avisos.length - posibles, posibles)}.${posibles ? ` ${this.di('posibleAyuda')}` : ''}`;
    // El que tenía el foco deja su sitio al siguiente.
    const filas = [...this.lista.children];
    const foco = filas.findIndex((f) => f.matches(':focus-within'));
    const alto = this.caja.scrollTop;
    this.lista.replaceChildren(...avisos.map((a) => this.fila(texto, a)));
    this.caja.scrollTop = alto;
    if (foco >= 0) this.enfoca(foco);
  }

  private enfoca(fila: number): void {
    (this.lista.children[Math.min(fila, this.lista.children.length - 1)] ?? this.caja).querySelector('button')?.focus({ preventScroll: true });
  }

  private fila(entero: string, a: Aviso): HTMLLIElement {
    const el = <K extends keyof HTMLElementTagNameMap>(t: K, clase: string, dice: string): HTMLElementTagNameMap[K] => {
      const e = this.d.createElement(t);
      e.className = clase;
      e.textContent = dice;
      return e;
    };
    // Cada aviso habla en la lengua de lo que corrige; el panel, en la de los menús.
    const i = idiomaDelAviso(a);
    const li = el('li', a.dudoso ? 'dudoso' : '', '');
    li.lang = i;
    const alto = el('p', 'alto', '');
    alto.append(el('span', `clase ${TRAZO[a.clase]}`, rotulo(a)));
    if (a.dudoso) alto.append(el('span', 'posible', this.di('posible')));
    const [antes, palabra, detras] = fragmento(entero, a);
    const frase = this.boton('frase', '', () => this.acciones?.muestra(a));
    frase.append(antes, el('mark', '', palabra), detras);
    const nota = (k: Clave): void => {
      li.querySelector('.nota')?.remove();
      li.append(el('p', 'nota', this.di(k)));
    };
    const ps = el('div', 'propuestas', '');
    for (const p of a.propuestas) {
      ps.append(this.boton('', p.trim() === '' ? texto(i, 'espacio') : visible(p, i), () => {
        // Corregir lleva el cursor al texto. Si se ha hecho con el teclado, vuelve a la lista.
        const fila = li.matches(':focus-within') ? [...this.lista.children].indexOf(li) : -1;
        void this.acciones?.corrige(a, p).then((bien) => {
          if (!bien) nota('noCambia');
          if (fila >= 0 && this.abierto) this.enfoca(fila);
        });
      }));
    }
    ps.append(this.boton('ignora', texto(i, 'ignora'), () => {
      this.acciones?.ignora(a).catch(() => { nota('noGuarda'); });
    }, true));
    li.append(alto, frase, el('p', 'mensaje', a.mensaje), ps);
    return li;
  }

  cierra(): void {
    this.caja.hidden = true;
    this.lista.replaceChildren();
    this.pie.replaceChildren();
    this.acciones = null;
  }
}
