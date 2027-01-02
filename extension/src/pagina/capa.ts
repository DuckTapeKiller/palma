import css from './capa.css';
import { logo } from './logo';
import { idiomaDelAviso, rotulo, texto, type Clave, type Idioma } from '../textos';
import { seAprende, type Aviso, type Clase } from '../tipos';

export interface Acciones {
  corrige(a: Aviso, nuevo: string): Promise<boolean>;
  aprende: (a: Aviso) => Promise<void>;
  ignora: (a: Aviso) => Promise<void>;
  apaga: (a: Aviso) => Promise<void>;
  /** Lo que enseña los sinónimos de la palabra buena, si los hay. */
  sinonimos: (a: Aviso) => Promise<(() => void) | null>;
  cierra(devuelve: boolean): void;
}

export interface Marca {
  aviso: Aviso;
  rects: DOMRect[];
  /** La que se ha elegido en el panel: se ve de fondo, y no abre tarjeta. */
  elegida?: boolean;
}

export const TRAZO: Record<Clase, 'grafia' | 'frase' | 'signo'> = { ortografia: 'grafia', tildes: 'grafia', confusiones: 'frase', gramatica: 'frase', puntuacion: 'signo' };

const ESTILO = 'all:initial!important;position:fixed!important;top:0!important;left:0!important;width:0!important;height:0!important;z-index:2147483647!important;pointer-events:none!important;';

/** Avisa cuando algo de la página cubre ese elemento, y cuando deja de cubrirlo. Firefox no lo sabe decir. */
export function siLaTapan(el: Element, f: (tapado: boolean) => void): void {
  const o: IntersectionObserverInit & { trackVisibility: boolean; delay: number } = { threshold: [0, 1], trackVisibility: true, delay: 100 };
  new IntersectionObserver((es) => {
    const e: { isIntersecting: boolean; isVisible?: boolean } | undefined = es[es.length - 1];
    if (e) f(e.isIntersecting && e.isVisible === false);
  }, o).observe(el);
}

/** Las teclas dentro de una tarjeta: las flechas y el tabulador dan la vuelta a sus botones, y Escape la cierra. */
export function conTeclas(caja: HTMLElement, raiz: ShadowRoot, cierra: () => void): void {
  caja.addEventListener('keydown', (e) => {
    e.stopPropagation();
    const bs = [...caja.querySelectorAll('button')];
    const i = bs.indexOf(raiz.activeElement as HTMLButtonElement);
    const pasos: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1, Tab: e.shiftKey ? -1 : 1 };
    const paso = pasos[e.key];
    if (e.key !== 'Escape' && !paso) return;
    e.preventDefault();
    if (paso) bs[(i + paso + bs.length) % bs.length]?.focus();
    else cierra();
  });
}

/** Lo que Palma pinta encima de la página: los subrayados y la tarjeta. Vive en un árbol aparte, fuera del texto que se edita. */
export class Capa {
  readonly huesped: HTMLElement;
  readonly raiz: ShadowRoot;
  private readonly marcas: HTMLDivElement;
  private readonly tarjeta: HTMLDivElement;
  private pintadas: { aviso: Aviso; x: number; y: number; w: number; h: number; elegida: boolean }[] = [];
  private abierto: Aviso | null = null;
  private firma = '';
  private alCerrar: (() => void) | null = null;
  private desde = 0;
  /** Chrome dice que algo de la página cubre la tarjeta. Firefox no lo sabe decir. */
  private tapada = false;
  private readonly estilo: string;

  constructor(private readonly d: Document) {
    this.huesped = d.createElement('palma-capa');
    // Los estilos de la página no han de poder moverla ni taparla.
    this.huesped.style.cssText = ESTILO;
    this.estilo = this.huesped.style.cssText;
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
    this.tarjeta.setAttribute('role', 'dialog');
    // Pulsar en la tarjeta no debe quitar el cursor del texto.
    this.tarjeta.addEventListener('mousedown', (e) => {
      e.preventDefault();
    });
    conTeclas(this.tarjeta, this.raiz, () => this.alCerrar?.());
    this.raiz.append(this.marcas, this.tarjeta);
    siLaTapan(this.tarjeta, (si) => { this.tapada = si; });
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
    this.pintadas = ms.flatMap((m) => m.rects.map((r) => ({ aviso: m.aviso, x: r.left - o.left, y: r.top - o.top, w: r.width, h: r.height, elegida: m.elegida ?? false })));
    const firma = this.pintadas.map((p) => `${p.aviso.regla},${p.x.toFixed(1)},${p.y.toFixed(1)},${p.w.toFixed(1)},${p.h.toFixed(1)},${p.aviso === this.abierto ? 1 : 0}${p.elegida ? 'e' : ''}`).join(';');
    if (firma === this.firma) return;
    this.firma = firma;
    const f = this.d.createDocumentFragment();
    for (const p of this.pintadas) {
      const e = this.d.createElement('div');
      const t = TRAZO[p.aviso.clase];
      const viva = p.aviso === this.abierto || p.elegida;
      e.className = `marca ${t}${viva ? ' viva' : ''}`;
      e.style.left = `${p.x}px`;
      const alto = t === 'grafia' ? 3 : 1.5;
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
    // Un signo mide tres o cuatro píxeles: se le da más sitio, si no hay otra marca justo ahí.
    const cae = (aire: number): Aviso | undefined => this.pintadas.find((p) => !p.elegida && a >= p.x - Math.max(1, aire - p.w / 2) && a <= p.x + p.w + Math.max(1, aire - p.w / 2) && b >= p.y - 1 && b <= p.y + p.h + 3)?.aviso;
    return cae(1) ?? cae(7) ?? null;
  }

  get actual(): Aviso | null {
    return this.abierto;
  }

  dentro(e: Event): boolean {
    return e.composedPath().includes(this.huesped);
  }

  /** Si la tarjeta se ve de verdad. Una página podría volverla transparente para que alguien pulsara en ella sin saberlo. */
  aLaVista(guarda: boolean): boolean {
    if (this.huesped.style.cssText !== this.estilo) return false;
    let opaco = 1;
    for (let n: Node | null = this.huesped; n; n = n instanceof ShadowRoot ? n.host : n.parentNode) {
      if (!(n instanceof Element)) continue;
      const c = getComputedStyle(n);
      opaco *= Number(c.opacity);
      if (/opacity|(brightness|contrast)\(0?\.[0-4]|(brightness|contrast)\(0\)/.test(c.filter) || c.clipPath !== 'none' || !/^(none|)$/.test(c.maskImage)) return false;
    }
    // Lo que se guarda para siempre pide algo más: que haya dado tiempo a leerlo y que nada de la página tape la tarjeta.
    return opaco > 0.5 && (!guarda || (performance.now() - this.desde > 350 && !this.tapada));
  }

  private nota(texto: string): void {
    const n = this.d.createElement('p');
    n.className = 'nota';
    n.textContent = texto;
    this.tarjeta.querySelector('.nota')?.remove();
    this.tarjeta.querySelector('.pie')?.before(n);
  }

  abre(a: Aviso, ac: Acciones, foco: boolean): void {
    this.abierto = a;
    const d = this.d;
    // La tarjeta habla en la lengua de lo que corrige.
    const idioma = idiomaDelAviso(a);
    const di = (k: Clave): string => texto(idioma, k);
    this.tarjeta.lang = idioma;
    const el = <K extends keyof HTMLElementTagNameMap>(t: K, clase: string, texto: string): HTMLElementTagNameMap[K] => {
      const e = d.createElement(t);
      e.className = clase;
      e.textContent = texto;
      return e;
    };
    const boton = (texto: string, f: () => void, guarda = false): HTMLButtonElement => {
      const b = el('button', '', texto);
      b.type = 'button';
      b.addEventListener('click', (e) => { 
        if (!e.isTrusted) return;
        if (this.aLaVista(guarda)) f();
        else this.nota(di('tapada'));
      });
      return b;
    };
    const cabeza = el('div', 'cabeza', '');
    const dibujo = el('div', 'logo', '');
    dibujo.append(logo(d, 32));
    const dice = el('div', 'dice', '');
    const clase = el('p', `clase ${TRAZO[a.clase]}`, rotulo(a));
    const mensaje = el('p', 'mensaje', a.mensaje);
    mensaje.id = 'mensaje';
    this.tarjeta.setAttribute('aria-labelledby', 'mensaje');
    dice.append(clase, mensaje);
    cabeza.append(dice, dibujo);
    const props = el('div', 'propuestas', '');
    const primera = el('div', 'primera', '');
    props.append(primera);
    // El botón sale cuando se sabe que hay sinónimos. Tiene ya su sitio: no mueve nada.
    void ac.sinonimos(a).then((ve) => {
      if (ve && this.abierto === a) primera.append(Object.assign(boton(di('sinonimos'), ve), { className: 'ver' }));
    }).catch(() => undefined);
    for (const [i, p] of a.propuestas.entries()) {
      const b = boton(p.trim() === '' ? di('espacio') : visible(p, idioma), () => {
        void ac.corrige(a, p).then((bien) => {
          if (!bien) this.nota(di('noCambia'));
        });
      });
      (i ? props : primera).append(b);
    }
    const pie = el('div', 'pie', '');
    const guarda = (f: (x: Aviso) => Promise<void>) => (): void => {
      f(a).catch(() => { this.nota(di('noGuarda')); });
    };
    if (seAprende(a.regla)) pie.append(boton(di('aprende'), guarda(ac.aprende), true));
    pie.append(
      boton(di('ignora'), guarda(ac.ignora), true),
      boton(di('apaga'), guarda(ac.apaga), true),
    );
    this.tarjeta.replaceChildren(cabeza, ...(a.propuestas.length ? [props] : []), pie);
    this.alCerrar = () => { ac.cierra(true); };
    this.tarjeta.hidden = false;
    this.desde = performance.now();
    this.situa();
    if (foco) this.tarjeta.querySelector('button')?.focus({ preventScroll: true });
  }

  /** Debajo de la palabra; encima, si no cabe. */
  situa(): void {
    const p = this.pintadas.find((q) => q.aviso === this.abierto && !q.elegida);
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

/** Una propuesta como se lee en el botón: un signo solo casi no se vería. */
export function visible(p: string, i: Idioma): string {
  if (!/^[.,;:?!¿¡(—«»“”‘’-]{1,2} ?$|^[»”’)]\.$/.test(p) || (i === 'es' && /[«»]/.test(p))) return p;
  const s = p.replace(' ', '␣');
  return i === 'en' ? `“${s}”` : `«${s}»`;
}
