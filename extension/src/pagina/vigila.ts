import { claveDe, iguales, pareja, recoloca, une } from '../edicion';
import { palabraEn, sentidosDe, sentidosEn, type Busca, type Opcion, type Sentidos } from '../sinonimos';
import type { Aviso, Peticion, Sinonimos } from '../tipos';
import { ext } from '../ext';
import { apuntaContrasenas, CampoEditable, CampoForma, editable, type Campo } from './campo';
import type { Idioma } from '../textos';
import { Capa, type Marca } from './capa';
import { Chapa } from './chapa';
import { Panel } from './panel';
import type { Lectura } from '../modelo';

interface Estado {
  campo: Campo;
  /** El texto al que corresponden los avisos. */
  texto: string;
  avisos: Aviso[];
  pedido: string | null;
  /** Si hay una petición sin contestar: hasta que vuelva no se manda otra. */
  espera: boolean;
  fallos: number;
  /** Si lo que dicen los avisos es de verdad: se ha revisado alguna vez, y el texto no es demasiado largo. */
  listo: boolean;
  tecla: number;
  reloj: number | undefined;
  mira: ResizeObserver;
}

interface Hondo {
  campo: Estado;
  texto: string;
  avisos: Aviso[];
  elegido: Aviso | null;
  reloj: number | undefined;
  vuelta: number;
  desde: number;
  /** Si ya se ha revisado alguna vez: hasta entonces no se dice cuántos hay. */
  listo: boolean;
}

/** Si la extensión que puso este guion sigue ahí. Al actualizarla, Chrome vacía `runtime`, aunque sus tipos no lo digan. */
const viva = (): boolean => Boolean((ext as { runtime?: { id?: string } }).runtime?.id);

export type Pide = <T>(p: Peticion) => Promise<T>;

const PAUSA = 350;
/** Cuánto se espera para señalar la palabra que se está escribiendo. */
const CALMA = 1200;
/** Unas 170.000 palabras: más que casi cualquier libro. */
const TOPE = 1_000_000;

/** Con muchos avisos no se miden todos en cada cuadro: se busca el primero que se ve, que van de arriba abajo, y se para al salir. */
const MUCHOS = 150;
/** Los que se miden de más por cada lado: en una tabla, el orden del texto no es del todo el de la pantalla. */
const MARGEN = 40;
function aLaVista(as: Aviso[], campo: Campo, hueco: { top: number; bottom: number }): Aviso[] {
  if (as.length <= MUCHOS) return as;
  const busca = (vale: (r: DOMRect) => boolean, sinSitio: boolean): number => {
    let [a, b] = [0, as.length];
    while (a < b) {
      const m = (a + b) >> 1;
      const x = as[m];
      const r = x && campo.rects(x.ini, x.fin)[0];
      if (r ? vale(r) : sinSitio) a = m + 1;
      else b = m;
    }
    return a;
  };
  return as.slice(Math.max(0, busca((r) => r.bottom < hueco.top, false) - MARGEN), busca((r) => r.top <= hueco.bottom, true) + MARGEN);
}

/** Vigila los campos de una página: pide la revisión, pinta los avisos y atiende la tarjeta. */
export class Vigila {
  private readonly capa: Capa;
  private readonly campos = new Map<HTMLElement, Estado>();
  private activo: Estado | null = null;
  private ignorados = new Set<string>();
  private cuadro = false;
  private vivo = true;
  private latido: number | undefined;
  private readonly fin = new AbortController();
  private readonly panel: Panel;
  /** Lo que enseña el panel: de qué campo es, con qué texto se revisó y qué se ha elegido. */
  private hondo: Hondo | null = null;
  private readonly chapa: Chapa;
  private conChapa = false;
  private idioma: Idioma = 'es';
  private oculta: (() => Promise<void>) | null = null;
  /** La palabra de la que se enseñan los sinónimos, y el campo donde está. */
  private palabra: { campo: Estado; ini: number; fin: number; escrito: string } | null = null;
  private relojPalabra: number | undefined;
  private vueltaPalabra = 0;
  /** Palma está cambiando el texto: no es que la persona escriba. */
  private mano = 0;
  /** Dónde se pulsó el botón derecho: el menú del navegador no lo dice. */
  private derecho: { campo: Estado; sitio: number | null } | null = null;

  constructor(
    private readonly d: Document,
    private readonly pide: Pide,
  ) {
    this.capa = new Capa(d);
    this.panel = new Panel(d, this.capa.raiz);
    this.chapa = this.haceChapa();
    apuntaContrasenas(d);
    const o = { capture: true, signal: this.fin.signal };
    for (const s of ['pointerdown', 'keydown']) d.addEventListener(s, () => { apuntaContrasenas(d); }, o);
    d.addEventListener('focusin', (e) => { this.enfoca(e.composedPath()[0] ?? e.target); }, o);
    d.addEventListener('input', (e) => { this.escribe(e.composedPath()[0] ?? e.target); }, o);
    d.addEventListener('keyup', () => { this.pinta(); }, o);
    d.addEventListener('mousedown', (e) => { 
      if (this.capa.dentro(e)) return;
      if (this.capa.actual) this.cierra(false);
      // Pulsar otra palabra del mismo texto cambia los sinónimos; fuera de él, se cierra.
      const el = editable(e.composedPath()[0] ?? null);
      if (this.chapa.modo === 'palabra' || (this.chapa.modo && el !== this.activo?.campo.el)) this.cierraChapa(false);
    }, o);
    d.addEventListener('contextmenu', (e) => { this.apuntaDerecho(e); }, o);
    d.addEventListener('click', (e) => { this.pulsa(e); }, o);
    d.addEventListener('keydown', (e) => { this.teclea(e); }, o);
    d.addEventListener('selectionchange', () => { this.pinta(); this.luegoPalabra(); }, o);
    d.addEventListener('focusout', () => { this.pinta(); }, o);
    d.addEventListener('scroll', () => { this.pinta(); }, { ...o, passive: true });
    d.defaultView?.addEventListener('resize', () => { this.pinta(); }, { signal: this.fin.signal });
    this.enfoca(profundo(d));
  }

  ponIgnorados(xs: string[]): void {
    this.ignorados = new Set(xs);
    this.pintaPanel();
    this.pinta();
  }

  /** Vuelve a pedirlo todo: han cambiado las reglas o el diccionario. */
  otraVez(): void {
    for (const e of this.campos.values()) {
      e.pedido = null;
      void this.revisa(e, true);
    }
    void this.revisaHondo();
  }

  para(): void {
    if (this.ultima > 0 && viva()) this.pide({ tipo: 'cuenta', cuantos: 0 }).catch(() => undefined);
    this.vivo = false;
    this.fin.abort();
    clearInterval(this.latido);
    this.cierraPanel();
    this.cierraChapa(false);
    for (const e of this.campos.values()) this.olvida(e);
    this.capa.quita();
  }

  private enfoca(t: EventTarget | null): void {
    if (this.capa.huesped === t) return;
    const el = editable(t);
    if (!el) return;
    let e = this.campos.get(el);
    if (!e) {
      for (const x of this.campos.keys()) {
        if (el.contains(x) || x.contains(el)) queueMicrotask(() => { if (this.vivo) this.limpia(); });
      }
      const campo = el instanceof HTMLTextAreaElement || el instanceof HTMLInputElement ? new CampoForma(el, this.capa.raiz) : new CampoEditable(el);
      const mira = new ResizeObserver(() => { this.pinta(); });
      mira.observe(el);
      e = { campo, texto: '', avisos: [], pedido: null, espera: false, fallos: 0, listo: false, tecla: 0, reloj: undefined, mira };
      this.campos.set(el, e);
    }
    // Quizá otro marco ha cambiado la cuenta de la pestaña: se vuelve a decir.
    this.ultima = -1;
    if (this.activo !== e) this.cierraChapa(false);
    this.activo = e;
    this.capa.coloca(el);
    void this.revisa(e, false);
    // Hay cambios que no avisan: el editor pone el texto, la página se mueve. Un vistazo de vez en cuando basta.
    this.latido ??= this.d.defaultView?.setInterval(() => { this.repasa(); }, 700);
  }

  private escribe(t: EventTarget | null): void {
    const el = editable(t);
    const e = el && this.campos.get(el);
    if (!e) {
      this.enfoca(t);
      return;
    }
    this.activo = e;
    e.tecla = Date.now();
    if (this.capa.actual) this.cierra(false);
    if (this.chapa.modo && !this.mano) this.cierraChapa(false);
    clearTimeout(e.reloj);
    e.reloj = setTimeout(() => {
      if (e.campo.lento()) this.pinta();
      void this.revisa(e, false);
    }, PAUSA);
    this.pinta();
  }

  private repasa(): void {
    if (this.d.hidden) return;
    this.limpia();
    for (const e of this.campos.values()) {
      e.campo.refresca();
      if (Date.now() - e.tecla > PAUSA) void this.revisa(e, false);
    }
    if (this.campos.size === 0) {
      clearInterval(this.latido);
      this.latido = undefined;
    }
    this.pinta();
  }

  /** Suelta los campos que ya no están o que ya no son el editor: WordPress pasa de editar un párrafo a editar la página entera. */
  private limpia(): void {
    let otro = false;
    for (const [el, e] of this.campos) {
      if (el.isConnected && editable(el) === el) continue;
      otro ||= el.isConnected;
      this.olvida(e);
      this.campos.delete(el);
      if (this.activo === e) this.activo = null;
    }
    if (otro) this.enfoca(profundo(this.d));
  }

  private olvida(e: Estado): void {
    if (this.hondo?.campo === e) this.cierraPanel();
    if (this.palabra?.campo === e || (this.chapa.modo && this.activo === e)) this.cierraChapa(false);
    if (this.derecho?.campo === e) this.derecho = null;
    clearTimeout(e.reloj);
    e.mira.disconnect();
    e.campo.suelta();
  }

  private async revisa(e: Estado, fuerza: boolean): Promise<void> {
    if (e.espera) {
      if (fuerza) e.pedido = null;
      return;
    }
    const texto = e.campo.texto();
    if (!fuerza && (texto === e.pedido || (e.pedido === null && texto === ''))) return;
    e.pedido = texto;
    let avisos: Aviso[] = [];
    if (texto.length > 1 && texto.length <= TOPE) {
      e.espera = true;
      try {
        avisos = await this.pide<Aviso[]>({ tipo: 'revisa', texto, markdown: esMarkdown(e.campo, texto) });
      } catch {
        // El fondo de la extensión estaba despertando: se volverá a pedir en el próximo repaso.
        // Si falla una y otra vez con el mismo texto, se deja hasta que cambie.
        e.fallos++;
        if (e.pedido === texto && e.fallos < 5) e.pedido = null;
        this.compruebaVida();
        return;
      } finally {
        e.espera = false;
      }
    }
    if (!this.vivo || !this.campos.has(e.campo.el)) return;
    // Mientras tanto han cambiado las reglas.
    if (e.pedido !== texto) {
      void this.revisa(e, false);
      return;
    }
    e.fallos = 0;
    e.listo = texto.length <= TOPE;
    const viejos = this.mueve(e, texto);
    e.texto = texto;
    // Los que siguen igual conservan su objeto: si uno tiene la tarjeta abierta, no se cierra.
    e.avisos = avisos.map((a) => viejos.find((v) => v.ini === a.ini && v.fin === a.fin && v.regla === a.regla && v.escrito === a.escrito && v.mensaje === a.mensaje && v.propuestas.join() === a.propuestas.join()) ?? a);
    this.pinta();
    // Y si lo que ha cambiado es el texto, otra vez, salvo que se esté tecleando: de eso se encarga la pausa.
    if (e.campo.texto() !== texto && Date.now() - e.tecla > PAUSA) void this.revisa(e, false);
  }

  /** Al actualizar la extensión, lo que quedó en las páginas abiertas ya no tiene con quién hablar: se retira. */
  private compruebaVida(): void {
    if (!viva()) this.para();
  }

  private pinta(): void {
    if (this.cuadro || !this.vivo) return;
    this.cuadro = true;
    (this.d.defaultView ?? window).requestAnimationFrame(() => {
      this.cuadro = false;
      if (this.vivo) this.dibuja();
    });
  }

  /** En un documento enorme, mientras se teclea no se pinta: habría que leerlo entero en cada tecla. */
  private aguarda(e: Estado): boolean {
    return e.campo.lento() && Date.now() - e.tecla < PAUSA;
  }

  /** Los avisos en el texto de ahora. El que tiene la tarjeta abierta sigue siendo el mismo objeto: si no, se cerraría sola. */
  private mueve(e: Estado, ahora: string): Aviso[] {
    const as = recoloca(e.avisos, e.texto, ahora);
    const abierto = this.capa.actual;
    const [q] = abierto && e.avisos.includes(abierto) ? recoloca([abierto], e.texto, ahora) : [];
    if (!abierto || !q || q === abierto) return as;
    return as.map((a) => (a.ini === q.ini && a.fin === q.fin && a.regla === q.regla ? Object.assign(abierto, q) : a));
  }

  private visibles(e: Estado): Aviso[] {
    const ahora = e.campo.texto();
    if (ahora !== e.texto) {
      e.avisos = this.mueve(e, ahora);
      e.texto = ahora;
    }
    // La palabra a medio escribir no se señala hasta que la persona se para.
    const c = e === this.activo && Date.now() - e.tecla < CALMA ? e.campo.cursor() : null;
    return e.avisos.filter((a) => (a.fin !== c || a === this.capa.actual) && (this.ignorados.size === 0 || !this.ignorados.has(claveDe(ahora, a))));
  }

  private dibuja(): void {
    const ms: Marca[] = [];
    // Con un diálogo abierto, lo de detrás no se toca.
    const modal = [...this.d.querySelectorAll(':modal')].pop();
    for (const [el, e] of this.campos) {
      if (!el.isConnected || e.avisos.length === 0 || this.aguarda(e)) continue;
      const hueco = ventana(el);
      if (!hueco || (modal && !contiene(modal, el))) continue;
      for (const aviso of aLaVista(this.visibles(e), e.campo, hueco)) {
        const rects = e.campo.rects(aviso.ini, aviso.fin).flatMap((r) => {
          const q = corta(r, hueco);
          if (!q) return [];
          return alAire(el, q.left + q.width / 2, q.top + q.height / 2, this.capa.huesped) ? [q] : [];
        });
        if (rects.length) ms.push({ aviso, rects });
      }
    }
    this.sigueAlTexto();
    const h = this.hondo;
    if (h?.elegido && h.campo.campo.el.isConnected) {
      const hueco = ventana(h.campo.campo.el);
      const rects = hueco ? h.campo.campo.rects(h.elegido.ini, h.elegido.fin).flatMap((r) => corta(r, hueco) ?? []) : [];
      if (rects.length) ms.push({ aviso: h.elegido, rects, elegida: true });
    }
    this.capa.pinta(ms);
    if (this.capa.actual) {
      if (ms.some((m) => m.aviso === this.capa.actual)) this.capa.situa();
      else this.cierra(false);
    }
    this.pintaChapa(ms, modal);
    this.cuenta();
  }

  // ─── la chapa de la esquina y los sinónimos ───

  /** Si sale la chapa, en qué idioma habla y cómo se quita de esta página. */
  ponChapa(si: boolean, idioma: Idioma, oculta: (() => Promise<void>) | null): void {
    this.conChapa = si;
    this.idioma = idioma;
    this.oculta = oculta;
    if (!si && this.chapa.modo === 'chapa') this.cierraChapa(true);
    this.pinta();
  }

  private haceChapa(): Chapa {
    const conActivo = (f: (st: Estado) => void): void => {
      if (this.activo) f(this.activo);
    };
    return new Chapa(this.d, this.capa.huesped, this.capa.raiz, {
      pulsa: () => {
        if (this.chapa.modo === 'chapa') this.cierraChapa(true);
        else this.abreChapa(false);
      },
      corrige: async (a, nuevo) => (this.activo ? this.corrige(this.activo, this.activo.avisos, a, nuevo) : false),
      muestra: (a) => {
        conActivo((st) => {
          this.cierraChapa(false);
          acerca(st.campo, a);
          this.abre(st, a, false);
        });
      },
      cambia: (s, o) => this.cambia(s, o),
      aFondo: () => {
        this.cierraChapa(false);
        this.abrePanel(this.idioma);
      },
      oculta: () => this.oculta?.() ?? Promise.resolve(),
      puedeOcultar: () => this.oculta !== null,
      cierra: (devuelve) => { this.cierraChapa(devuelve); },
      aLaVista: () => this.capa.aLaVista(false),
    });
  }

  private abreChapa(foco: boolean): void {
    const st = this.activo;
    if (!st) return;
    this.cierra(false);
    this.capa.coloca(st.campo.el);
    this.chapa.abre('chapa', this.idioma, foco);
    this.palabra = null;
    this.miraPalabra(true);
    // Ahora, y no en el cuadro siguiente: si no, se vería un instante vacía y fuera de su sitio.
    this.dibuja();
  }

  private cierraChapa(devuelve: boolean): void {
    if (devuelve && this.activo && this.capa.raiz.activeElement) this.activo.campo.el.focus({ preventScroll: true });
    clearTimeout(this.relojPalabra);
    this.vueltaPalabra++;
    this.palabra = null;
    if (!this.chapa.modo) return;
    this.chapa.cierra();
    this.pinta();
  }

  private pintaChapa(ms: Marca[], modal: Element | undefined): void {
    const e = this.activo;
    // En un documento enorme, mientras se teclea se queda como está.
    if (e && this.aguarda(e)) return;
    const foco = profundo(this.d);
    const dentro = e && this.d.hasFocus() && foco && (contiene(e.campo.el, foco) || foco === this.capa.huesped);
    // Con el panel abierto sobra: ya lo dice todo.
    const sale = this.conChapa && !this.panel.abierto && e?.listo && e.campo.el.isConnected && [dentro, this.chapa.modo === 'chapa'].includes(true) && (!modal || contiene(modal, e.campo.el)) && e.campo.texto().trim().length > 1;
    const as = sale ? this.visibles(e) : [];
    const hueco = sale ? ventana(e.campo.el) : null;
    const sitio = sale && hueco ? sitioDeLaChapa(e.campo, hueco, as.length, ms, this.capa.huesped) : null;
    // Con la ventanita abierta, la chapa no desaparece porque el texto se mueva un poco.
    if (!sitio && this.chapa.modo === 'chapa') this.cierraChapa(true);
    this.chapa.pinta(sitio, as.length, this.idioma);
    this.chapa.pintaAvisos(as);
    const p = this.palabra;
    if (this.chapa.modo !== 'palabra') this.chapa.situa(null);
    else {
      const r = p?.campo.campo.el.isConnected ? p.campo.campo.rects(p.ini, p.fin)[0] : undefined;
      if (r) this.chapa.situa(r);
      else this.cierraChapa(false);
    }
  }

  private luegoPalabra(): void {
    if (this.chapa.modo !== 'chapa') return;
    clearTimeout(this.relojPalabra);
    this.relojPalabra = setTimeout(() => { this.miraPalabra(false); }, 120);
  }

  /** La palabra del cursor, para la ventanita de la chapa. */
  private miraPalabra(siempre: boolean): void {
    const st = this.activo;
    // Si el foco está en la ventanita, la selección que se ve no es la del texto.
    if (!st || this.chapa.modo !== 'chapa') return;
    const texto = st.campo.texto();
    const sel = st.campo.seleccion();
    const w = sel && palabraEn(texto, ...sel);
    if (!w) {
      if (!siempre && !this.palabra) return;
      this.palabra = null;
      this.vueltaPalabra++;
      this.chapa.pintaPalabra(null);
      this.pinta();
      return;
    }
    const escrito = texto.slice(w.ini, w.fin);
    const p = this.palabra;
    if (p?.campo === st && p.ini === w.ini && p.escrito === escrito) return;
    this.palabra = { campo: st, ...w, escrito };
    void this.buscaSinonimos(st, texto, w.ini);
  }

  private busca(c: Campo): Busca {
    return (texto, sitio) => this.pide<Sinonimos | null>({ tipo: 'sinonimos', texto, markdown: esMarkdown(c, texto), sitio });
  }

  /** Los de la palabra que hay en `sitio`; si está mal escrita, los de la buena. */
  private async buscaSinonimos(st: Estado, texto: string, sitio: number): Promise<void> {
    const vuelta = ++this.vueltaPalabra;
    const titulo = this.palabra?.escrito ?? '';
    this.chapa.pintaPalabra({ titulo, busca: true });
    this.dibuja();
    let s: Sentidos | null = null;
    try {
      const b = this.busca(st.campo);
      const a = st.avisos.find((x) => x.ini <= sitio && sitio < x.fin);
      s = (await sentidosEn(b, texto, sitio)) ?? (a ? await sentidosDe(b, texto, a) : null);
    } catch {
      this.compruebaVida();
    }
    if (vuelta !== this.vueltaPalabra || !this.vivo) return;
    // Si mientras tanto ha cambiado el texto, lo encontrado ya no sirve.
    if (st.campo.texto() !== texto) {
      this.palabra = null;
      this.miraPalabra(true);
      return;
    }
    this.chapa.pintaPalabra(s ?? { titulo, busca: false });
    this.dibuja();
  }

  private async cambia(s: Sentidos, o: Opcion): Promise<boolean> {
    const st = this.palabra?.campo;
    if (st?.campo.texto().slice(s.ini, s.fin) !== s.escrito) return false;
    this.mano++;
    try {
      if (!(await st.campo.cambia(o.ini, o.fin, o.pone))) return false;
    } finally {
      this.mano--;
    }
    this.cierraChapa(false);
    void this.revisa(st, false);
    return true;
  }

  /** La ventanita solo con los sinónimos, debajo de la palabra. */
  private abrePalabra(st: Estado, w: { ini: number; fin: number }): void {
    this.cierra(false);
    this.cierraChapa(false);
    this.capa.coloca(st.campo.el);
    this.palabra = { campo: st, ...w, escrito: st.campo.texto().slice(w.ini, w.fin) };
    this.chapa.abre('palabra', this.idioma, false);
  }

  private apuntaDerecho(e: MouseEvent): void {
    this.derecho = null;
    if (!e.isTrusted || this.capa.dentro(e)) return;
    const el = editable(e.composedPath()[0] ?? null);
    const campo = el && this.campos.get(el);
    // Con el teclado no hay un punto: vale el cursor.
    if (campo) this.derecho = { campo, sitio: e.button === 2 || e.ctrlKey ? campo.campo.en(e.clientX, e.clientY) : null };
  }

  /** Del menú del botón derecho: los sinónimos de la palabra pulsada o, si no se sabe, la del cursor. */
  sinonimosAqui(): void {
    const st = this.derecho?.campo ?? this.activo;
    if (!st?.campo.el.isConnected) return;
    const texto = st.campo.texto();
    const sitio = this.derecho?.sitio ?? null;
    const sel = st.campo.seleccion();
    const w = (sitio === null ? null : palabraEn(texto, sitio, sitio)) ?? (sel && palabraEn(texto, ...sel));
    if (!w) return;
    this.abrePalabra(st, w);
    void this.buscaSinonimos(st, texto, w.ini);
  }

  /** Para el botón «Sinónimos» de la tarjeta: los de la palabra que propone. */
  private async sinonimosDeAviso(st: Estado, a: Aviso): Promise<(() => void) | null> {
    const s = await sentidosDe(this.busca(st.campo), st.campo.texto(), a);
    if (!s) return null;
    return () => {
      this.abrePalabra(st, { ini: s.ini, fin: s.fin });
      this.chapa.pintaPalabra(s);
      this.dibuja();
    };
  }

  private ultima = -1;
  private cuenta(): void {
    // Solo cuenta el marco donde se escribe.
    if (!this.d.hasFocus() || this.d.activeElement instanceof HTMLIFrameElement || (!this.activo && this.ultima < 0) || (this.activo && this.aguarda(this.activo))) return;
    const n = this.activo ? this.visibles(this.activo).length : 0;
    if (n === this.ultima) return;
    this.ultima = n;
    this.pide({ tipo: 'cuenta', cuantos: n }).catch(() => undefined);
  }

  private pulsa(e: MouseEvent): void {
    // Un clic o una tecla fingidos por la página servirían para averiguar qué palabras hay en el diccionario de la persona.
    if (!e.isTrusted) return;
    if (this.capa.dentro(e) || e.button !== 0 || e.detail > 1) return;
    const el = editable(e.composedPath()[0] ?? null);
    const st = el && this.campos.get(el);
    const a = st && this.capa.en(e.clientX, e.clientY);
    if (a && st.avisos.includes(a)) this.abre(st, a, false);
  }

  private teclea(e: KeyboardEvent): void {
    if (!e.isTrusted) return;
    if (this.capa.dentro(e)) return;
    if (e.key === 'Escape' && !this.capa.actual && this.panel.abierto) {
      this.cierraPanel();
      return;
    }
    if (e.key === 'Escape' && !this.capa.actual && this.chapa.modo) {
      e.preventDefault();
      e.stopPropagation();
      this.cierraChapa(true);
      return;
    }
    if (e.key === 'Escape' && this.capa.actual) {
      e.preventDefault();
      e.stopPropagation();
      this.cierra(true);
      return;
    }
    // Ctrl + punto (o Cmd + punto): el aviso donde está el cursor, o el siguiente.
    if (e.key === '.' && (e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && this.activo) {
      const st = this.activo;
      const foco = profundo(this.d);
      if (!foco || !contiene(st.campo.el, foco)) return;
      const v = this.visibles(st);
      const c = st.campo.cursor() ?? 0;
      const a = v.find((x) => x.fin >= c) ?? v[0];
      if (!a) {
        // Sin nada que corregir, los sinónimos.
        if (!this.conChapa || !st.listo) return;
        e.preventDefault();
        e.stopPropagation();
        this.abreChapa(true);
        return;
      }
      e.preventDefault();
      e.stopPropagation();
      this.abre(st, a, true);
    }
  }

  private abre(st: Estado, a: Aviso, foco: boolean): void {
    this.cierraChapa(false);
    this.capa.coloca(st.campo.el);
    // Mientras se guarda o se corrige, la persona puede haber abierto otra tarjeta: esa no se cierra.
    const suya = (x: Aviso, devuelve: boolean): void => {
      if (this.capa.actual === x) this.cierra(devuelve);
    };
    this.capa.abre(
      a,
      {
        corrige: async (x, nuevo) => {
          const antes = st.campo.texto();
          const bien = await this.corrige(st, st.avisos, x, nuevo);
          if (st.campo.texto() !== antes && bien) suya(x, false);
          return bien;
        },
        aprende: async (x) => {
          await this.pide({ tipo: 'aprende', palabra: x.escrito });
          suya(x, true);
          this.otraVez();
        },
        ignora: async (x) => {
          await this.ignora(st, st.avisos, x);
          suya(x, true);
        },
        apaga: async (x) => {
          await this.pide({ tipo: 'apaga', reglas: [x.regla, ...(x.tambien ?? [])] });
          suya(x, true);
          this.otraVez();
        },
        sinonimos: (x) => this.sinonimosDeAviso(st, x),
        cierra: (devuelve) => { this.cierra(devuelve); },
      },
      foco,
    );
    this.pinta();
  }

  private async corrige(st: Estado, avisos: Aviso[], x: Aviso, nuevo: string): Promise<boolean> {
    // El texto puede haber cambiado desde que se abrió la tarjeta.
    const ahora = st.campo.texto();
    if (ahora.slice(x.ini, x.fin) !== x.escrito) return false;
    // Unas comillas o unas rayas se cambian las dos, primero la de detrás, que no mueve a la otra.
    const otro = nuevo === x.propuestas[0] ? pareja(avisos, x) : null;
    const y = otro?.escrito === ahora.slice(otro?.ini, otro?.fin) ? otro : null;
    this.mano++;
    let bien = false;
    try {
      if (y && y.ini > x.ini) await st.campo.cambia(y.ini, y.fin, y.propuestas[0] ?? '');
      bien = await st.campo.cambia(x.ini, x.fin, nuevo);
      if (y && y.ini < x.ini) await st.campo.cambia(y.ini, y.fin, y.propuestas[0] ?? '');
    } finally {
      this.mano--;
    }
    if (st.campo.texto() !== ahora) void this.revisa(st, false);
    return bien;
  }

  private async ignora(st: Estado, avisos: Aviso[], x: Aviso): Promise<void> {
    for (const y of [x, pareja(avisos, x)]) {
      if (!y) continue;
      const k = claveDe(st.campo.texto(), y);
      await this.pide({ tipo: 'ignora', clave: k });
      this.ignorados.add(k);
    }
  }

  // ─── la revisión a fondo ───

  hay(): boolean {
    return [...this.campos.keys()].some((el) => el.isConnected);
  }

  /** Abre el panel con el texto en que se estaba escribiendo o, si no lo hay, con el más largo de la página. Dice si había alguno. */
  abrePanel(idioma: Idioma): boolean {
    const largo = (e: Estado): number => e.campo.texto().trim().length;
    const con = [...this.campos.values()].filter((e) => e.campo.el.isConnected && largo(e) > 1);
    const e = this.activo && con.includes(this.activo) ? this.activo : con.sort((a, b) => largo(b) - largo(a))[0];
    if (!e) return false;
    this.cierra(false);
    this.cierraPanel();
    this.capa.coloca(e.campo.el);
    const h: Hondo = { campo: e, texto: e.campo.texto(), avisos: [], elegido: null, reloj: undefined, vuelta: 0, desde: performance.now(), listo: false };
    this.hondo = h;
    this.panel.abre(idioma, {
      corrige: (a, nuevo) => this.corrige(e, this.hondo?.avisos ?? [], a, nuevo),
      ignora: async (a) => {
        await this.ignora(e, this.hondo?.avisos ?? [], a);
        this.pintaPanel();
      },
      muestra: (a) => {
        if (!this.hondo) return;
        this.hondo.elegido = a;
        acerca(e.campo, a);
        this.pinta();
      },
      cierra: () => {
        this.cierraPanel();
        e.campo.el.focus({ preventScroll: true });
      },
      aLaVista: (guarda) => this.capa.aLaVista(false) && (!guarda || performance.now() - h.desde > 350),
    });
    void this.revisaHondo();
    return true;
  }

  private async revisaHondo(): Promise<void> {
    const h = this.hondo;
    if (!h) return;
    clearTimeout(h.reloj);
    const vuelta = ++h.vuelta;
    const vale = (): boolean => this.hondo === h && h.vuelta === vuelta;
    const texto = h.campo.campo.texto();
    if (texto.length > TOPE) {
      Object.assign(h, { texto, avisos: [], elegido: null });
      this.panel.pinta(texto, []);
      this.panel.lee(null);
      h.listo = false;
      this.panel.avisa('largo');
      this.pinta();
      return;
    }
    try {
      const avisos = await this.pide<Aviso[]>({ tipo: 'revisa', texto, markdown: esMarkdown(h.campo.campo, texto), fondo: true });
      if (!vale()) return;
      // Lo que ya había dicho el modelo se queda hasta que vuelva a leer; el texto puede haber cambiado mientras tanto.
      h.avisos = une(avisos, recoloca(h.avisos, h.texto, texto).filter((a) => a.modelo));
      h.texto = texto;
      h.listo = true;
      this.pintaPanel();
      this.sigueAlTexto();
      await this.leeHondo(h, texto, avisos, vale);
    } catch {
      if (vale()) this.panel.avisa('noRevisa');
      this.compruebaVida();
    }
  }

  /** El modelo pequeño lee el texto a ratos, y lo que encuentra se va añadiendo. */
  private async leeHondo(h: Hondo, texto: string, avisos: Aviso[], vale: () => boolean): Promise<void> {
    try {
      for (let leido = 0; leido < 1; ) {
        const l = await this.pide<Lectura>({ tipo: 'lee', texto, markdown: esMarkdown(h.campo.campo, texto) });
        // Si el texto ha cambiado, se volverá a revisar cuando la persona se pare.
        if (!vale() || h.texto !== texto) return;
        this.panel.lee(l);
        leido = l.leido;
        const ahora = une(avisos, l.avisos);
        if (!iguales(ahora, h.avisos)) {
          h.avisos = ahora;
          this.pintaPanel();
        }
      }
    } catch {
      if (vale()) this.panel.lee('falla');
    }
  }

  /** Si el texto ha cambiado, los avisos se mueven con él y, cuando la persona se para, se revisa otra vez. */
  private sigueAlTexto(): void {
    const h = this.hondo;
    if (!h || this.aguarda(h.campo)) return;
    const ahora = h.campo.campo.texto();
    if (ahora === h.texto) return;
    h.elegido = null;
    h.avisos = recoloca(h.avisos, h.texto, ahora);
    h.texto = ahora;
    this.pintaPanel();
    clearTimeout(h.reloj);
    h.reloj = setTimeout(() => void this.revisaHondo(), CALMA);
  }

  private pintaPanel(): void {
    const h = this.hondo;
    if (h?.listo) this.panel.pinta(h.texto, h.avisos.filter((a) => !this.ignorados.has(claveDe(h.texto, a))));
  }

  private cierraPanel(): void {
    clearTimeout(this.hondo?.reloj);
    this.hondo = null;
    this.panel.cierra();
    this.pinta();
  }

  private cierra(devuelve: boolean): void {
    if (devuelve && this.activo && this.capa.raiz.activeElement) this.activo.campo.el.focus({ preventScroll: true });
    this.capa.cierra();
    this.pinta();
  }
}

const esMarkdown = (c: Campo, texto: string): boolean => c instanceof CampoForma && /```|\]\(|^#{1,6} |^\s*>|`[^`\n]+`/m.test(texto);

/** Mueve las cajas con desplazamiento, de dentro afuera, hasta que ese tramo se vea por el medio. */
function acerca(c: Campo, a: Aviso): void {
  for (let n: Element | null = c.el; n; n = padre(n)) {
    const raiz = n === c.el.ownerDocument.documentElement;
    if (!raiz && n !== c.el && !/auto|scroll/.test(getComputedStyle(n).overflowY)) continue;
    c.refresca();
    const r = c.rects(a.ini, a.fin)[0];
    if (!r) return;
    const caja = raiz ? { top: 0, height: n.clientHeight } : n.getBoundingClientRect();
    if (n.scrollHeight <= n.clientHeight) continue;
    if (r.top < caja.top + 20 || r.bottom > caja.top + caja.height - 20) n.scrollTop += r.top - caja.top - caja.height / 3;
  }
}

function profundo(d: Document): Element | null {
  let a = d.activeElement;
  while (a?.shadowRoot?.activeElement) a = a.shadowRoot.activeElement;
  return a;
}

/** Como `contains`, pero cruza los árboles aparte. */
function contiene(a: Node, b: Node): boolean {
  for (let n: Node | null = b; n; n = n instanceof ShadowRoot ? n.host : n.parentNode) if (n === a) return true;
  return false;
}

/** Si en ese punto se ve el campo, y no un menú o una ventana de la página que lo tapa. */
function alAire(el: HTMLElement, x: number, y: number, capa: Element): boolean {
  let e = el.ownerDocument.elementFromPoint(x, y);
  if (e === capa) return true;
  while (e?.shadowRoot) {
    const d: Element | null = e.shadowRoot.elementFromPoint(x, y);
    if (!d || d === e) break;
    e = d;
  }
  return e !== null && (contiene(el, e) || contiene(e, el));
}

const PULSABLE = 'a[href], button, input, select, textarea, summary, label, [role="button"], [role="link"], [role="menuitem"], [role="checkbox"], [role="switch"], [role="tab"], [contenteditable="false"]';

/** Si en ese círculo se ve el campo y nada suyo que se pulse: un botón de la página, un archivo adjunto. */
function libre(el: HTMLElement, r: DOMRect, capa: Element): boolean {
  const d = el.ownerDocument;
  const [x, y] = [r.left + r.width / 2, r.top + r.height / 2];
  return [[x, y], [r.left + 1, y], [r.right - 1, y], [x, r.top + 1], [x, r.bottom - 1]].every(([a = 0, b = 0]) => {
    // Lo primero que no sea de Palma.
    let e = d.elementsFromPoint(a, b).find((n) => n !== capa);
    while (e?.shadowRoot) {
      const s: Element | undefined = e.shadowRoot.elementsFromPoint(a, b).find((n) => n !== capa);
      if (!s || s === e) break;
      e = s;
    }
    if (!e) return false;
    if (e === el) return true;
    if (!contiene(el, e)) return contiene(e, el) && !e.matches(PULSABLE);
    for (let n: Element | null = e; n && n !== el; n = padre(n)) if (n.matches(PULSABLE)) return false;
    return true;
  });
}

const choca = (a: DOMRect, b: DOMRect, aire: number): boolean => a.left < b.right + aire && b.left < a.right + aire && a.top < b.bottom + aire && b.top < a.bottom + aire;

/** Abajo a la derecha, dentro del campo. Si ahí hay un botón de la página, un subrayado o el cursor, se corre a la izquierda o sube. */
function sitioDeLaChapa(c: Campo, h: Hueco, n: number, ms: Marca[], capa: Element): DOMRect | null {
  const el = c.el;
  const e = getComputedStyle(el);
  const grueso = el.ownerDocument.defaultView?.matchMedia('(pointer: coarse)').matches ? 30 : 24;
  const alto = Math.min(grueso, h.bottom - h.top - 4);
  if (alto < 16 || h.right - h.left < 90) return null;
  const ancho = Chapa.ancho(n, alto);
  // La barra de desplazamiento y el tirador con que se agranda un campo.
  const barra = Math.max(0, el.offsetWidth - el.clientWidth - parseFloat(e.borderLeftWidth) - parseFloat(e.borderRightWidth));
  // El círculo es menor que el botón: con 4 píxeles aquí se ve a 8 del borde.
  const aire = h.bottom - h.top < 40 ? (h.bottom - h.top - alto) / 2 : 4;
  const x = h.right - 4 - Math.max(barra, el instanceof HTMLTextAreaElement && e.resize !== 'none' ? 10 : 0) - ancho;
  const y = h.bottom - aire - alto;
  const cursor = c.cursor();
  const letra = cursor ? c.rects(cursor - 1, cursor)[0] : undefined;
  const paso = alto + 8;
  const intentos = [...Array.from({ length: 7 }, (_, i) => [x - i * paso, y]), ...Array.from({ length: 4 }, (_, i) => [x, y - (i + 1) * paso])];
  for (const [a = 0, b = 0] of intentos) {
    const r = new DOMRect(a, b, ancho, alto);
    if (a < h.left + 4 || b < h.top + 1) continue;
    if (letra && choca(r, letra, 2)) continue;
    if (ms.some((m) => m.rects.some((q) => choca(r, q, 1)))) continue;
    if (libre(el, r, capa)) return r;
  }
  return null;
}

function padre(e: Element): Element | null {
  const r = e.parentNode;
  return r instanceof ShadowRoot ? r.host : e.parentElement;
}

interface Hueco { left: number; top: number; right: number; bottom: number }

/** La parte visible del campo, recortada por la pantalla y por las cajas con desplazamiento que lo contienen. */
function ventana(el: HTMLElement): Hueco | null {
  const v = el.ownerDocument.defaultView;
  if (!v) return null;
  let h: Hueco = { left: 0, top: 0, right: v.innerWidth, bottom: v.innerHeight };
  for (let n: Element | null = el; n && n !== el.ownerDocument.documentElement; n = padre(n)) {
    if (n !== el && n.tagName === 'BODY') break;
    if (n === el || /auto|scroll|hidden|clip/.test(getComputedStyle(n).overflow)) {
      const r = n.getBoundingClientRect();
      if (n === el && n.tagName === 'BODY') continue;
      h = { left: Math.max(h.left, r.left), top: Math.max(h.top, r.top), right: Math.min(h.right, r.right), bottom: Math.min(h.bottom, r.bottom) };
    }
  }
  return h.right > h.left && h.bottom > h.top ? h : null;
}

/** La línea de base del tramo tiene que verse; lo que se salga por los lados se recorta. */
function corta(r: DOMRect, h: Hueco): DOMRect | null {
  const [a, b] = [Math.max(r.left, h.left), Math.min(r.right, h.right)];
  return b - a < 2 || r.bottom > h.bottom + 3 || r.bottom < h.top + 4 ? null : new DOMRect(a, r.top, b - a, r.height);
}
