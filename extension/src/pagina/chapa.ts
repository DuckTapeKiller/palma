import { logo } from './logo';
import { TRAZO, conTeclas, visible } from './capa';
import { cuantosAvisos, idiomaDelAviso, sinonimosDe, texto, type Clave, type Idioma } from '../textos';
import type { Opcion, Sentidos } from '../sinonimos';
import type { Aviso } from '../tipos';

export interface AccionesDeLaChapa {
  /** Se ha pulsado la chapa. */
  pulsa(): void;
  corrige(a: Aviso, nuevo: string): Promise<boolean>;
  /** Lleva a la palabra y abre su tarjeta. */
  muestra(a: Aviso): void;
  cambia(s: Sentidos, o: Opcion): Promise<boolean>;
  aFondo(): void;
  /** No sacar más la chapa en esta página. */
  oculta(): Promise<void>;
  puedeOcultar(): boolean;
  cierra(devuelve: boolean): void;
  /** Si la capa se ve de verdad. */
  aLaVista(): boolean;
}

/** Lo que se sabe de la palabra del cursor. */
export type Palabra = Sentidos | { titulo: string; busca: boolean } | null;

/** Con más, la lista no se acabaría nunca: para eso está el panel. */
const FILAS = 40;

/** La chapa de la esquina del texto, roja con el número de avisos o verde, y lo que se abre al pulsarla: las correcciones y los sinónimos. */
export class Chapa {
  private readonly boton: HTMLButtonElement;
  private readonly cifra: HTMLSpanElement;
  private readonly caja: HTMLDivElement;
  private readonly cabeza: HTMLDivElement;
  private readonly avisos: HTMLDivElement;
  private readonly palabra: HTMLDivElement;
  private readonly pie: HTMLDivElement;
  private idioma: Idioma = 'es';
  private firma = '';
  private sitio: DOMRect | null = null;
  /** Cuándo se ha movido la ventanita por última vez: lo que se pulsa justo entonces no es lo que se quería pulsar. */
  private movida = -Infinity;
  private alto = NaN;
  private ultima: Palabra = null;
  /** Si se han abierto los sinónimos. Siguen abiertos al pulsar otra palabra, hasta que se cierra la ventanita. */
  private desplegada = false;
  /** De dónde cuelga la ventanita: de la chapa, o de una palabra. */
  modo: 'chapa' | 'palabra' | null = null;

  constructor(
    private readonly d: Document,
    private readonly huesped: HTMLElement,
    raiz: ShadowRoot,
    private readonly ac: AccionesDeLaChapa,
  ) {
    this.boton = d.createElement('button');
    this.boton.type = 'button';
    this.boton.className = 'chapa';
    this.boton.hidden = true;
    // Está al final de la página: con el teclado se llega con Ctrl + punto.
    this.boton.tabIndex = -1;
    this.boton.setAttribute('aria-haspopup', 'dialog');
    this.cifra = d.createElement('span');
    this.boton.append(this.cifra);
    this.boton.addEventListener('click', (e) => {
      if (e.isTrusted) ac.pulsa();
    });
    this.caja = this.el('div', 'tarjeta ventanita');
    this.caja.hidden = true;
    this.caja.setAttribute('role', 'dialog');
    this.cabeza = this.el('div', 'cabeza');
    this.avisos = this.el('div', 'avisos');
    this.palabra = this.el('div', 'sentidos');
    this.pie = this.el('div', 'pie');
    const rueda = this.el('div', 'rueda');
    rueda.append(this.avisos, this.palabra);
    this.caja.append(this.cabeza, rueda, this.pie);
    conTeclas(this.caja, raiz, () => { ac.cierra(true); });
    for (const e of [this.boton, this.caja]) {
      // Pulsar aquí no debe quitar el cursor del texto, ni cerrar la ventana de la página donde está el campo.
      e.addEventListener('mousedown', (x) => { x.preventDefault(); });
      for (const s of ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click', 'touchstart', 'touchend']) e.addEventListener(s, (x) => { x.stopPropagation(); }, { passive: s !== 'mousedown' });
    }
    // Debajo de la tarjeta y del panel: si su resplandor los rozara, parecería que la página los tapa.
    raiz.querySelector('.marcas')?.after(this.boton, this.caja);
  }

  private el<K extends keyof HTMLElementTagNameMap>(t: K, clase: string, dice = ''): HTMLElementTagNameMap[K] {
    const e = this.d.createElement(t);
    if (clase) e.className = clase;
    e.textContent = dice;
    return e;
  }

  private di(k: Clave): string {
    return texto(this.idioma, k);
  }

  private pulsable(clase: string, dice: string, f: () => void): HTMLButtonElement {
    const b = this.el('button', clase, dice);
    b.type = 'button';
    b.addEventListener('click', (e) => {
      if (!e.isTrusted || performance.now() - this.movida < 300) return;
      if (this.ac.aLaVista()) f();
      else this.nota('tapada');
    });
    return b;
  }

  nota(k: Clave): void {
    this.caja.querySelector('.nota')?.remove();
    this.pie.before(this.el('p', 'nota', this.di(k)));
  }

  /** Coloca la chapa, o la quita si no hay sitio. */
  pinta(sitio: DOMRect | null, n: number, idioma: Idioma): void {
    this.sitio = sitio;
    this.boton.hidden = !sitio;
    if (!sitio) return;
    const dice = n > 99 ? '99+' : n ? String(n) : '';
    const clase = `chapa ${n ? 'con' : 'sin'}`;
    if (this.cifra.textContent !== dice || this.boton.className !== clase) {
      this.cifra.textContent = dice;
      // Quitar y poner la clase vuelve a empezar el destello: se ve que la cuenta ha cambiado.
      this.boton.className = 'chapa';
      this.boton.getBoundingClientRect();
      this.boton.className = clase;
    }
    const rotulo = `Palma: ${n ? cuantosAvisos(idioma, n) : texto(idioma, 'nadaAFondo')}`;
    if (this.boton.title !== rotulo) {
      this.boton.title = rotulo;
      this.boton.setAttribute('aria-label', rotulo);
    }
    const o = this.huesped.getBoundingClientRect();
    const s = this.boton.style;
    s.left = `${sitio.left - o.left}px`;
    s.top = `${sitio.top - o.top}px`;
    s.width = `${sitio.width}px`;
    s.height = `${sitio.height}px`;
  }

  /** El ancho que pide esa cuenta, para una chapa de ese alto. */
  static ancho(n: number, alto: number): number {
    return n > 99 ? alto + 12 : n > 9 ? alto + 4 : alto;
  }

  abre(modo: 'chapa' | 'palabra', idioma: Idioma, foco: boolean): void {
    this.modo = modo;
    this.idioma = idioma;
    this.firma = '';
    this.alto = NaN;
    this.desplegada = false;
    this.caja.querySelector('.nota')?.remove();
    this.caja.lang = idioma;
    this.caja.classList.toggle('suelta', modo === 'palabra');
    this.boton.setAttribute('aria-expanded', String(modo === 'chapa'));
    this.caja.setAttribute('aria-label', modo === 'chapa' ? 'Palma' : this.di('sinonimos'));
    this.cabeza.hidden = this.avisos.hidden = this.pie.hidden = modo === 'palabra';
    this.avisos.replaceChildren();
    this.palabra.replaceChildren();
    this.pie.replaceChildren();
    if (modo === 'chapa') {
      this.pie.append(this.pulsable('', this.di('aFondo'), () => { this.ac.aFondo(); }));
      if (this.ac.puedeOcultar()) this.pie.append(this.pulsable('', this.di('ocultaBoton'), () => { this.ac.oculta().catch(() => { this.nota('noGuarda'); }); }));
    }
    this.caja.hidden = false;
    if (foco) queueMicrotask(() => this.caja.querySelector('button')?.focus({ preventScroll: true }));
  }

  /** La lista de correcciones, si ha cambiado. */
  pintaAvisos(as: Aviso[]): void {
    if (this.modo !== 'chapa') return;
    const firma = JSON.stringify(as.map((a) => [a.ini, a.escrito, a.regla, a.propuestas]));
    if (firma === this.firma) return;
    this.firma = firma;
    const dibujo = this.el('div', 'logo');
    dibujo.append(logo(this.d, 16));
    this.cabeza.replaceChildren(this.el('p', 'cuantos', as.length ? cuantosAvisos(this.idioma, as.length) : this.di('nadaAFondo')), dibujo);
    const con = [...this.avisos.children].findIndex((f) => f.matches(':focus-within'));
    this.avisos.replaceChildren(...as.slice(0, FILAS).map((a) => this.fila(a)));
    if (con >= 0) (this.avisos.children[Math.min(con, this.avisos.children.length - 1)] ?? this.caja).querySelector('button')?.focus({ preventScroll: true });
  }

  /** Una corrección: lo escrito, que lleva a su tarjeta, y lo que se propone, que lo cambia. */
  private fila(a: Aviso): HTMLDivElement {
    const i = idiomaDelAviso(a);
    const f = this.el('div', 'fila');
    f.lang = i;
    const mal = this.pulsable('mal', '', () => { this.ac.muestra(a); });
    mal.title = a.mensaje;
    mal.append(this.el('span', TRAZO[a.clase], a.escrito.trim() === '' ? '␣' : a.escrito.length > 40 ? `${a.escrito.slice(0, 40)}…` : a.escrito));
    f.append(mal);
    const [p] = a.propuestas;
    if (p !== undefined) {
      f.append(this.pulsable('bien', p.trim() === '' ? texto(i, 'espacio') : visible(p, i), () => {
        void this.ac.corrige(a, p).then((bien) => {
          if (!bien) this.nota('noCambia');
        });
      }));
    }
    return f;
  }

  /** Los sinónimos de la palabra del cursor, una franja por sentido. En la ventanita de la chapa son un renglón que se abre al pulsarlo, y solo si los hay. */
  pintaPalabra(p: Palabra): void {
    if (!this.modo) return;
    this.ultima = p;
    const abierta = this.modo === 'palabra' || this.desplegada;
    if (!p || !('grupos' in p)) {
      // Plegada, no se dice nada: nadie ha preguntado por esa palabra.
      if (!abierta) this.palabra.replaceChildren();
      else if (!p) this.palabra.replaceChildren(this.el('p', 'mensaje', this.di('ponCursor')));
      // Mientras se buscan se ve ya la palabra, para que nada salte.
      else this.palabra.replaceChildren(this.el('p', 'titulo', sinonimosDe(this.idioma, p.titulo)), this.el('p', 'mensaje', p.busca ? '…' : this.di('sinSinonimos')));
      return;
    }
    const foco = this.palabra.querySelector('.titulo')?.matches(':focus');
    const dice = sinonimosDe(this.idioma, p.titulo);
    const titulo = this.modo === 'palabra' ? this.el('p', 'titulo', dice) : this.pulsable('titulo', dice, () => {
      this.desplegada = !this.desplegada;
      this.pintaPalabra(this.ultima);
      this.situa(null);
    });
    if (this.modo === 'chapa') titulo.setAttribute('aria-expanded', String(abierta));
    const grupos = abierta ? p.grupos : [];
    this.palabra.replaceChildren(
      titulo,
      ...grupos.map((g) => {
        const f = this.el('div', 'propuestas');
        f.lang = p.idioma;
        f.append(...g.map((o) => this.pulsable('', o.ve, () => {
          void this.ac.cambia(p, o).then((bien) => {
            if (!bien) this.nota('noCambia');
          });
        })));
        return f;
      }),
    );
    if (foco) titulo.focus({ preventScroll: true });
  }

  /** Debajo de la chapa o de la palabra; encima, si ahí hay poco sitio. Lo que mida la lista no cambia el lado: al llegar los sinónimos saltaría. */
  situa(palabra: DOMRect | null): void {
    const p = this.modo === 'chapa' ? this.sitio : palabra;
    if (!p || this.caja.hidden) return;
    const o = this.huesped.getBoundingClientRect();
    const [W, H] = [this.d.documentElement.clientWidth, this.d.defaultView?.innerHeight ?? 0];
    const [abajo, arriba] = [H - p.bottom - 16, p.top - 16];
    const debajo = abajo >= Math.min(300, arriba);
    const cabe = `${Math.min(440, Math.max(160, debajo ? abajo : arriba))}px`;
    this.caja.style.maxHeight = cabe;
    this.caja.style.setProperty('--alto', cabe);
    const t = this.caja.getBoundingClientRect();
    const x = this.modo === 'chapa' ? p.right - t.width : p.left;
    const y = Math.max(8, Math.min(debajo ? p.bottom + 8 : p.top - 8 - t.height, H - t.height - 8));
    this.caja.style.left = `${Math.max(8, Math.min(x, W - t.width - 8)) - o.left}px`;
    this.caja.style.top = `${y - o.top}px`;
    // La primera vez no cuenta: acaba de salir.
    if (Math.abs(y - this.alto) > 4) this.movida = performance.now();
    this.alto = y;
  }

  cierra(): void {
    this.modo = null;
    this.caja.hidden = true;
    for (const e of [this.avisos, this.palabra, this.pie]) e.replaceChildren();
    this.boton.setAttribute('aria-expanded', 'false');
  }
}
