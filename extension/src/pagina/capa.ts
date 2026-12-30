import css from './capa.css';
import { NOMBRES, type Aviso, type Clase } from '../tipos';

export interface Acciones {
  corrige(a: Aviso, nuevo: string): Promise<boolean>;
  aprende(a: Aviso): void;
  ignora(a: Aviso): void;
  apaga(a: Aviso): void;
  cierra(devuelve: boolean): void;
}

export interface Marca {
  aviso: Aviso;
  rects: DOMRect[];
}

const TRAZO: Record<Clase, 'grafia' | 'frase' | 'signo'> = { ortografia: 'grafia', tildes: 'grafia', confusiones: 'frase', gramatica: 'frase', puntuacion: 'signo' };

/** Lo que Lucio pinta encima de la página: los subrayados y la tarjeta. Vive en un árbol aparte, fuera del texto que se edita. */
export class Capa {
  readonly huesped: HTMLElement;
  readonly raiz: ShadowRoot;
  private readonly marcas: HTMLDivElement;
  private readonly tarjeta: HTMLDivElement;
  private pintadas: { aviso: Aviso; x: number; y: number; w: number; h: number }[] = [];
  private abierto: Aviso | null = null;
  private firma = '';

  constructor(private readonly d: Document) {
    this.huesped = d.createElement('lucio-capa');
    // Los estilos de la página no han de poder moverla ni taparla.
    this.huesped.style.cssText = 'all:initial!important;position:fixed!important;top:0!important;left:0!important;width:0!important;height:0!important;z-index:2147483647!important;pointer-events:none!important;';
    this.raiz = this.huesped.attachShadow({ mode: __PRUEBAS__ ? 'open' : 'closed' });
    // Así el estilo entra aunque la página prohíba los estilos escritos en ella. Firefox no siempre lo admite desde una extensión.
    try {
      const hoja = new CSSStyleSheet();
      hoja.replaceSync(css);
      this.raiz.adoptedStyleSheets = [hoja];
    } catch {
      const estilo = d.createElement('style');
      estilo.textContent = css;
      this.raiz.append(estilo);
    }
    this.marcas = d.createElement('div');
    this.marcas.className = 'marcas';
    this.tarjeta = d.createElement('div');
    this.tarjeta.className = 'tarjeta';
    this.tarjeta.hidden = true;
    this.tarjeta.lang = 'es';
    this.tarjeta.setAttribute('role', 'dialog');
    // Pulsar en la tarjeta no debe quitar el cursor del texto.
    this.tarjeta.addEventListener('mousedown', (e) => {
      e.preventDefault();
    });
    this.raiz.append(this.marcas, this.tarjeta);
  }

  /** Cuelga la capa donde se vea: dentro del diálogo, si el campo está en uno. */
  coloca(el: HTMLElement): void {
    let casa: Element = this.d.documentElement;
    for (let n: Node | null = el; n; n = n instanceof ShadowRoot ? n.host : n.parentNode) {
      if (n instanceof HTMLElement && !n.isContentEditable && (n.matches('dialog[open]') || n.matches(':popover-open') || n === this.d.fullscreenElement)) {
        casa = n;
        break;
      }
    }
    if (this.huesped.parentNode !== casa) casa.append(this.huesped);
  }

  pinta(ms: Marca[]): void {
    const o = this.huesped.getBoundingClientRect();
    this.pintadas = ms.flatMap((m) => m.rects.map((r) => ({ aviso: m.aviso, x: r.left - o.left, y: r.top - o.top, w: r.width, h: r.height })));
    const firma = this.pintadas.map((p) => `${p.aviso.regla},${p.x.toFixed(1)},${p.y.toFixed(1)},${p.w.toFixed(1)},${p.h.toFixed(1)},${p.aviso === this.abierto ? 1 : 0}`).join(';');
    if (firma === this.firma) return;
    this.firma = firma;
    const f = this.d.createDocumentFragment();
    for (const p of this.pintadas) {
      const e = this.d.createElement('div');
      const t = TRAZO[p.aviso.clase];
      e.className = `marca ${t}${p.aviso === this.abierto ? ' viva' : ''}`;
      e.style.left = `${p.x}px`;
      const alto = t === 'grafia' ? 3 : 1.5;
      const viva = p.aviso === this.abierto;
      e.style.top = `${p.y + (viva ? 0 : p.h - alto)}px`;
      if (viva) e.style.height = `${p.h - alto + (t === 'frase' ? 2 : 3)}px`;
      e.style.width = `${p.w}px`;
      f.append(e);
    }
    this.marcas.replaceChildren(f);
  }

  /** El aviso que hay en un punto de la pantalla. */
  en(x: number, y: number): Aviso | null {
    const o = this.huesped.getBoundingClientRect();
    const [a, b] = [x - o.left, y - o.top];
    return this.pintadas.find((p) => a >= p.x - 1 && a <= p.x + p.w + 1 && b >= p.y - 1 && b <= p.y + p.h + 3)?.aviso ?? null;
  }

  get actual(): Aviso | null {
    return this.abierto;
  }

  dentro(e: Event): boolean {
    return e.composedPath().includes(this.huesped);
  }

  abre(a: Aviso, ac: Acciones, foco: boolean): void {
    this.abierto = a;
    const d = this.d;
    const el = <K extends keyof HTMLElementTagNameMap>(t: K, clase: string, texto: string): HTMLElementTagNameMap[K] => {
      const e = d.createElement(t);
      e.className = clase;
      e.textContent = texto;
      return e;
    };
    const boton = (texto: string, f: () => void): HTMLButtonElement => {
      const b = el('button', '', texto);
      b.type = 'button';
      b.addEventListener('click', f);
      return b;
    };
    const clase = el('p', `clase ${TRAZO[a.clase]}`, NOMBRES[a.clase]);
    const mensaje = el('p', 'mensaje', a.mensaje);
    mensaje.id = 'mensaje';
    this.tarjeta.setAttribute('aria-labelledby', 'mensaje');
    const props = el('div', 'propuestas', '');
    for (const p of a.propuestas) {
      const b = boton(visible(p), () => {
        void ac.corrige(a, p).then((bien) => {
          if (bien) return;
          const n = el('p', 'nota', 'Este editor no ha dejado hacer el cambio. Escríbelo a mano.');
          this.tarjeta.querySelector('.nota')?.remove();
          props.after(n);
        });
      });
      props.append(b);
    }
    const pie = el('div', 'pie', '');
    if (a.regla === 'palabra' || a.regla === 'nombre' || a.regla === 'pegadas' || a.regla === 'tilde') pie.append(boton('Añadir al diccionario', () => { ac.aprende(a); }));
    pie.append(
      boton('Ignorar', () => { ac.ignora(a); }),
      boton('Apagar esta regla', () => { ac.apaga(a); }),
    );
    this.tarjeta.replaceChildren(clase, mensaje, ...(a.propuestas.length ? [props] : []), pie);
    this.tarjeta.onkeydown = (e) => {
      e.stopPropagation();
      const bs = [...this.tarjeta.querySelectorAll('button')];
      const i = bs.indexOf(this.raiz.activeElement as HTMLButtonElement);
      if (e.key === 'Escape') {
        e.preventDefault();
        ac.cierra(true);
      } else if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
        e.preventDefault();
        bs[(i + 1) % bs.length]?.focus();
      } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
        e.preventDefault();
        bs[(i - 1 + bs.length) % bs.length]?.focus();
      } else if (e.key === 'Tab') {
        // El foco da la vuelta dentro de la tarjeta.
        e.preventDefault();
        bs[(i + (e.shiftKey ? bs.length - 1 : 1)) % bs.length]?.focus();
      }
    };
    this.tarjeta.hidden = false;
    this.situa();
    if (foco) this.tarjeta.querySelector('button')?.focus({ preventScroll: true });
  }

  /** Debajo de la palabra; encima, si no cabe. */
  situa(): void {
    const p = this.pintadas.find((q) => q.aviso === this.abierto);
    if (!p || this.tarjeta.hidden) return;
    const o = this.huesped.getBoundingClientRect();
    const [W, H] = [this.d.documentElement.clientWidth, this.d.defaultView?.innerHeight ?? 0];
    const t = this.tarjeta.getBoundingClientRect();
    const [x, y] = [p.x + o.left, p.y + o.top];
    let arriba = y + p.h + 8;
    if (arriba + t.height > H - 8 && y - 8 - t.height >= 8) arriba = y - 8 - t.height;
    this.tarjeta.style.left = `${Math.max(8, Math.min(x, W - t.width - 8)) - o.left}px`;
    this.tarjeta.style.top = `${Math.max(8, Math.min(arriba, H - t.height - 8)) - o.top}px`;
  }

  cierra(): void {
    this.abierto = null;
    this.tarjeta.hidden = true;
    this.tarjeta.replaceChildren();
  }

  quita(): void {
    this.cierra();
    this.huesped.remove();
  }
}

/** Una propuesta como se lee en el botón: el espacio solo no se vería. */
function visible(p: string): string {
  if (p.trim() === '') return 'un solo espacio';
  return /^[.,;:?!¿¡(] ?$/.test(p) ? `«${p.replace(' ', '␣')}»` : p;
}
