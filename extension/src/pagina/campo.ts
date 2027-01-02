/**
 * Un sitio donde se escribe: `<textarea>`, `<input>` o un editor con `contenteditable`. Da su texto, dice dónde está cada tramo en la
 * pantalla y cambia un tramo por otro. Qué editores hay y cómo aceptan un cambio está aprendido de Harper (`lint-framework`, Apache-2.0).
 */
export interface Campo {
  readonly el: HTMLElement;
  texto(): string;
  rects(ini: number, fin: number): DOMRect[];
  cambia(ini: number, fin: number, nuevo: string): Promise<boolean>;
  /** Posición del cursor en el texto, o null si no está en el campo o hay algo seleccionado. */
  cursor(): number | null;
  /** Lo seleccionado, o el cursor dos veces. */
  seleccion(): [number, number] | null;
  /** El sitio del texto que hay en ese punto de la pantalla, si el navegador lo sabe decir. */
  en(x: number, y: number): number | null;
  /** Vuelve a leerlo todo la próxima vez, aunque no conste que haya cambiado nada. */
  refresca(): void;
  /** Si leerlo entero se nota: entonces no se lee en cada tecla. */
  lento(): boolean;
  suelta(): void;
}

/** Ocupa el lugar de lo que no se revisa: código, imágenes, menciones. El motor lo conoce. */
const HUECO = '\uFFFC';
/** Ocupa el lugar de lo que está y no se ve ni se lee: un ancla vacía, un comentario. No estorba a la palabra de al lado. */
const NADA = '\uFFFB';

/**
 * `execCommand` está anticuado, pero no tiene sustituto: es lo único que cambia un campo respetando el «deshacer» y avisando a la
 * página como si se hubiera tecleado. Todos los navegadores lo mantienen por eso.
 */
function inserta(el: HTMLElement, texto: string): void {
  const d = el.ownerDocument as unknown as { execCommand(orden: string, ui: boolean, valor: string): boolean };
  d.execCommand('insertText', false, texto);
}

/** Qué nodo hay en un punto, y a qué altura. */
function puntoEn(el: HTMLElement, x: number, y: number): { nodo: Node; en: number } | null {
  const d = el.ownerDocument as { caretPositionFromPoint?: Document['caretPositionFromPoint'] };
  const r = el.getRootNode();
  const p = d.caretPositionFromPoint?.call(el.ownerDocument, x, y, r instanceof ShadowRoot ? { shadowRoots: [r] } : {});
  return p ? { nodo: p.offsetNode, en: p.offset } : null;
}

const espera = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

// ─── textarea e input ────────────────────────────────────────────────────────────────────────────────────────────────────

const COPIA = ['fontFamily', 'fontSize', 'fontWeight', 'fontStyle', 'fontVariant', 'fontStretch', 'letterSpacing', 'wordSpacing', 'lineHeight', 'textTransform', 'textIndent', 'textAlign', 'tabSize', 'direction', 'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft', 'borderTopWidth', 'borderRightWidth', 'borderBottomWidth', 'borderLeftWidth', 'wordBreak', 'overflowWrap'] as const;

type Forma = HTMLTextAreaElement | HTMLInputElement;

export class CampoForma implements Campo {
  /** Un doble invisible del campo, con el mismo texto y la misma letra, donde medir. */
  private readonly espejo: HTMLDivElement;
  private readonly nodo: Text;
  private estilo = '';

  constructor(
    readonly el: Forma,
    capa: ShadowRoot,
  ) {
    const d = capa.ownerDocument;
    this.espejo = d.createElement('div');
    this.espejo.className = 'espejo';
    this.nodo = d.createTextNode('');
    this.espejo.append(this.nodo);
    capa.append(this.espejo);
  }

  texto(): string {
    return this.el.value;
  }

  private medida: { x: number; y: number; ex: number; ey: number } | null = null;

  /** Dónde cae la copia. En un mismo cuadro se piden cientos de sitios: se mide una vez. */
  private copia(): { x: number; y: number; ex: number; ey: number } {
    if (!this.medida) {
      this.medida = this.mide();
      queueMicrotask(() => { this.medida = null; });
    }
    return this.medida;
  }

  private mide(): { x: number; y: number; ex: number; ey: number } {
    const c = getComputedStyle(this.el);
    const area = this.el instanceof HTMLTextAreaElement;
    const r = this.el.getBoundingClientRect();
    const [w, h] = [this.el.offsetWidth || r.width, this.el.offsetHeight || r.height];
    // La barra de desplazamiento estrecha el texto.
    const barra = area ? this.el.offsetWidth - this.el.clientWidth - parseFloat(c.borderLeftWidth) - parseFloat(c.borderRightWidth) : 0;
    const e = `${COPIA.map((k) => c[k]).join('|')}|${w}|${barra}`;
    if (e !== this.estilo) {
      this.estilo = e;
      const s = this.espejo.style;
      for (const k of COPIA) s[k] = c[k];
      s.borderStyle = 'solid';
      s.borderColor = 'transparent';
      s.boxSizing = 'border-box';
      s.whiteSpace = area ? 'pre-wrap' : 'pre';
      if (area) s.overflowWrap = 'break-word';
      s.width = area ? `${w - Math.max(0, barra)}px` : 'max-content';
    }
    if (this.nodo.data !== this.el.value) this.nodo.data = this.el.value;
    const m = this.espejo.getBoundingClientRect();
    const [ex, ey] = [w ? r.width / w : 1, h ? r.height / h : 1];
    // Un input centra el texto en su altura; el espejo, no.
    const baja = area ? 0 : (h - m.height) / 2;
    return { x: r.left - (m.left + this.el.scrollLeft) * ex, y: r.top - (m.top + this.el.scrollTop - baja) * ey, ex, ey };
  }

  rects(ini: number, fin: number): DOMRect[] {
    const { x, y, ex, ey } = this.copia();
    if (fin > this.nodo.length) return [];
    const r = this.el.ownerDocument.createRange();
    r.setStart(this.nodo, ini);
    r.setEnd(this.nodo, fin);
    return Array.from(r.getClientRects(), (q) => new DOMRect(q.left * ex + x, q.top * ey + y, q.width * ex, q.height * ey));
  }

  async cambia(ini: number, fin: number, nuevo: string): Promise<boolean> {
    const antes = this.el.value;
    const bien = antes.slice(0, ini) + nuevo + antes.slice(fin);
    // Si no cabe, el navegador recortaría la palabra.
    if (this.el.maxLength >= 0 && bien.length > this.el.maxLength) return false;
    this.el.focus({ preventScroll: true });
    this.el.setSelectionRange(ini, fin);
    // `execCommand` escribe donde esté el foco: si la página lo ha llevado a otra parte, no se toca nada.
    const raiz = this.el.getRootNode() as Document | ShadowRoot;
    if (raiz.activeElement !== this.el || this.el.value !== antes || this.el.disabled || this.el.readOnly) return false;
    inserta(this.el, nuevo);
    await espera(0);
    if (this.el.value === antes) {
      this.el.setRangeText(nuevo, ini, fin, 'end');
      this.el.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertReplacementText', data: nuevo }));
    }
    return this.el.value === bien || (this.el.value !== antes && this.el.value.startsWith(nuevo, ini));
  }

  refresca(): void {
    // El valor de un campo se lee siempre de nuevo.
  }

  lento(): boolean {
    return false;
  }

  cursor(): number | null {
    const { selectionStart: a, selectionEnd: b } = this.el;
    return a !== null && a === b ? a : null;
  }

  seleccion(): [number, number] | null {
    const { selectionStart: a, selectionEnd: b } = this.el;
    return a !== null && b !== null ? [a, b] : null;
  }

  en(x: number, y: number): number | null {
    const p = puntoEn(this.el, x, y);
    return p?.nodo === this.el ? p.en : null;
  }

  suelta(): void {
    this.espejo.remove();
  }
}

// ─── contenteditable ─────────────────────────────────────────────────────────────────────────────────────────────────────

interface Pieza {
  nodo: Text;
  ini: number;
}

const BLOQUE = /^(block|list-item|table|table-row|table-cell|flex|grid|flow-root)/;
const MUDOS = new Set(['CODE', 'PRE', 'KBD', 'SAMP', 'SCRIPT', 'STYLE', 'IMG', 'SVG', 'svg', 'VIDEO', 'AUDIO', 'IFRAME', 'CANVAS', 'BUTTON', 'SELECT', 'INPUT', 'TEXTAREA', 'MATH', 'math']);

export class CampoEditable implements Campo {
  private piezas: Pieza[] = [];
  private leido: string | null = null;
  private coste = 0;
  private cuando = 0;
  private readonly cambios: MutationObserver;

  constructor(readonly el: HTMLElement) {
    this.cambios = new MutationObserver(() => { this.leido = null; });
    this.cambios.observe(el, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ['class', 'style', 'hidden', 'contenteditable'] });
  }

  refresca(): void {
    // Lo que cuesta leer se relee menos: nunca más de una vigésima parte del tiempo.
    if (performance.now() - this.cuando > this.coste * 20) this.leido = null;
  }

  lento(): boolean {
    return this.coste > 24;
  }

  /** Recorre el editor y arma su texto: una línea por bloque, y un hueco donde hay algo que no es texto. */
  texto(): string {
    if (this.cambios.takeRecords().length) this.leido = null;
    if (this.leido === null) {
      const t = performance.now();
      this.leido = this.lee();
      this.cuando = performance.now();
      this.coste = this.cuando - t;
    }
    return this.leido;
  }

  private lee(): string {
    const p: Pieza[] = [];
    let t = '';
    const salto = (): void => {
      if (t && !t.endsWith('\n')) t += '\n';
    };
    const baja = (n: Node, pre: boolean): void => {
      if (n.nodeType === Node.TEXT_NODE) {
        const x = n as Text;
        if (x.data) {
          p.push({ nodo: x, ini: t.length });
          // Fuera de los bloques preformateados, un salto de línea en el HTML es un espacio.
          t += pre ? x.data : x.data.replace(/[\n\r\t]/g, ' ');
        }
        return;
      }
      // Un comentario del HTML no se ve, pero está: tampoco se puede pasar por encima.
      if (n.nodeType === Node.COMMENT_NODE) t += NADA;
      if (n.nodeType !== Node.ELEMENT_NODE) return;
      const e = n as HTMLElement;
      if (e.tagName === 'BR') {
        t += '\n';
        return;
      }
      const c = getComputedStyle(e);
      if (c.display === 'none' || c.visibility === 'hidden') {
        // Una marca oculta no se ve, pero una corrección que la abarcase la borraría: el hueco lo impide.
        t += HUECO;
        return;
      }
      const bloque = e !== this.el && BLOQUE.test(c.display);
      if (bloque) salto();
      // Un ancla vacía, como las que deja Word al pegar.
      const vacio = !bloque && !e.hasChildNodes() && e.tagName !== 'WBR';
      if (vacio && !MUDOS.has(e.tagName)) t += e.getClientRects().length && e.offsetWidth > 1 ? HUECO : NADA;
      else if (MUDOS.has(e.tagName) || (e !== this.el && e.getAttribute('contenteditable') === 'false')) t += HUECO;
      else for (const h of e.childNodes) baja(h, c.whiteSpace.startsWith('pre') || c.whiteSpace === 'break-spaces');
      if (bloque) salto();
    };
    baja(this.el, false);
    this.piezas = p;
    // El espacio duro lo pone el propio editor al teclear dos espacios o al final de línea.
    return t.replace(/\u00a0/g, ' ');
  }

  private punto(i: number, fin: boolean): { nodo: Text; en: number } | null {
    let [a, b] = [0, this.piezas.length - 1];
    while (a <= b) {
      const m = (a + b) >> 1;
      const p = this.piezas[m];
      if (!p) return null;
      const f = p.ini + p.nodo.length;
      if (fin ? i <= p.ini : i < p.ini) b = m - 1;
      else if (fin ? i > f : i >= f) a = m + 1;
      else return { nodo: p.nodo, en: i - p.ini };
    }
    return null;
  }

  private tramo(ini: number, fin: number): Range | null {
    const [a, b] = [this.punto(ini, false), this.punto(fin, true)];
    if (!a || !b) return null;
    if (!a.nodo.isConnected || !b.nodo.isConnected) return null;
    const r = this.el.ownerDocument.createRange();
    try {
      r.setStart(a.nodo, a.en);
      r.setEnd(b.nodo, b.en);
    } catch {
      return null;
    }
    return r;
  }

  rects(ini: number, fin: number): DOMRect[] {
    const r = this.tramo(ini, fin);
    return r ? Array.from(r.getClientRects()).filter((x) => x.width > 0) : [];
  }

  private seleccionada(): Selection | null {
    const raiz = this.el.getRootNode() as Document | (ShadowRoot & { getSelection?: () => Selection | null });
    return ('getSelection' in raiz && raiz.getSelection ? raiz.getSelection() : null) ?? this.el.ownerDocument.getSelection();
  }

  async cambia(ini: number, fin: number, nuevo: string): Promise<boolean> {
    const antes = this.texto();
    const bien = antes.slice(0, ini) + nuevo + antes.slice(fin);
    const primero = this.tramo(ini, fin);
    const s = this.seleccionada();
    if (!primero || !s) return false;
    this.el.focus({ preventScroll: true });
    s.removeAllRanges();
    s.addRange(primero);
    // Los editores se enteran de la selección por un suceso que llega después; Slate, además, se toma una décima de segundo.
    await espera(this.el.matches('[data-slate-editor]') ? 160 : 40);
    // Mientras tanto la persona ha podido seguir tecleando, o el editor mover la selección: entonces no se toca nada.
    const r = this.texto() === antes ? this.tramo(ini, fin) : null;
    const llano = (x: string): string => x.replace(/\s+/g, ' ');
    if (!r || !s.rangeCount || llano(s.getRangeAt(0).toString()) !== llano(r.toString()) || !this.enfocado()) return false;
    // Como al teclear: primero se avisa al editor de lo que va a pasar; si no lo hace él, lo hace el navegador.
    const init: InputEventInit = { bubbles: true, cancelable: true, composed: true, inputType: 'insertText', data: nuevo, targetRanges: [new StaticRange(r)] };
    // En Firefox la página no puede leer un objeto hecho por una extensión: allí va como texto tecleado, sin él.
    if (!('wrappedJSObject' in globalThis)) {
      init.inputType = 'insertReplacementText';
      init.dataTransfer = new DataTransfer();
      init.dataTransfer.setData('text/plain', nuevo);
    }
    const aviso = new InputEvent('beforeinput', init);
    this.el.dispatchEvent(aviso);
    if (!aviso.defaultPrevented) inserta(this.el, nuevo);
    for (let i = 0; i < 10 && this.texto() === antes; i++) await espera(20);
    const ya = this.texto();
    return ya === bien || (ya !== antes && ya.startsWith(nuevo, ini));
  }

  private enfocado(): boolean {
    const raiz = this.el.getRootNode() as Document | ShadowRoot;
    return this.el.contains(raiz.activeElement);
  }

  cursor(): number | null {
    const s = this.seleccionada();
    if (!s || !s.isCollapsed || !s.anchorNode || !this.el.contains(s.anchorNode)) return null;
    const p = this.piezas.find((x) => x.nodo === s.anchorNode);
    return p ? p.ini + s.anchorOffset : null;
  }

  seleccion(): [number, number] | null {
    const s = this.seleccionada();
    const r = s?.rangeCount ? s.getRangeAt(0) : null;
    if (!r || !this.el.contains(r.commonAncestorContainer)) return null;
    this.texto();
    const dentro = this.piezas.filter((p) => r.intersectsNode(p.nodo));
    const [a, b] = [dentro[0], dentro[dentro.length - 1]];
    if (!a || !b) return null;
    const ini = a.ini + (a.nodo === r.startContainer ? r.startOffset : 0);
    return [ini, Math.max(ini, b.ini + (b.nodo === r.endContainer ? r.endOffset : b.nodo.length))];
  }

  en(x: number, y: number): number | null {
    const q = puntoEn(this.el, x, y);
    if (!q) return null;
    this.texto();
    const p = this.piezas.find((z) => z.nodo === q.nodo);
    return p ? p.ini + q.en : null;
  }

  suelta(): void {
    this.cambios.disconnect();
    this.piezas = [];
  }
}

// ─── qué se vigila ───────────────────────────────────────────────────────────────────────────────────────────────────────

const PRIVADO = /user|usuario|login|mail|correo|phone|tel[eé]?f|url|web|search|buscar|busca|query|code|c[oó]digo|captcha|zip|postal|card|tarjeta|iban|cvc|address|direcci|city|ciudad|country|pa[ií]s|first.?name|last.?name|nombre|apellido|dni|nif|token|clave|pass|contrase|secret|\bpin\b|\botp\b|cvv|n[uú]mero de cuenta|frase de recuperaci/i;
/** Lo que pide un secreto, en cualquier clase de campo. */
const SECRETO = /password|passphrase|passcode|contrase[ñn]|mnemonic|(seed|recovery|secret|backup).?(phrase|words?|codes?|keys?)\b|(private|secret|api|ssh|access|encryption).?keys?\b|clave (privada|secreta|de acceso|ssh|api|de cifrado)|(frase|palabras|c[oó]digos?) (semilla|de recuperaci|de seguridad|secret)|token de acceso|(access|auth|bearer).?token\b/i;
/** Palabras que en una casilla piden un secreto y en un cuadro grande pueden ser el tema: allí han de ser toda la etiqueta. */
const CORTO = /\b(pwd|pin|nip|cvv|cvc|otp|2fa|token)\b/i;
const CORTO_SOLO = /(^|\|) *((txt|input|field|campo|el|tu|your|enter|introduce|escribe|c[oó]digo|clave|code) +)*(pwd|pin|nip|cvv|cvc|otp|2fa|token)( +(code|number))? *(\||$)/i;
/** Los campos que alguna vez fueron de contraseña siguen siéndolo aunque se pulse «mostrar». */
const contrasenas = new WeakSet<HTMLInputElement>();
export function apuntaContrasenas(d: Document): void {
  for (const e of d.querySelectorAll<HTMLInputElement>('input[type="password"]')) contrasenas.add(e);
}
const pistas = (e: HTMLElement): string => {
  const f = e instanceof HTMLInputElement || e instanceof HTMLTextAreaElement ? [e.name, e.autocomplete, e.placeholder, ...Array.from(e.labels ?? [], (l) => l.textContent)] : [];
  const d = e.getRootNode() as Document | ShadowRoot;
  const nombres = (e.getAttribute('aria-labelledby') ?? '').split(/\s+/).filter(Boolean).map((i) => d.getElementById(i)?.textContent);
  const xs = [e.id, e.title, e.getAttribute('aria-label'), e.getAttribute('data-placeholder'), ...f, ...nombres].filter((x): x is string => !!x && x !== 'off' && x !== 'on');
  // Tal cual y con las palabras separadas: «txtPin_1» → «txt Pin».
  return xs.flatMap((x) => [x, x.replace(/([a-z])([A-Z])/g, '$1 $2').replace(/[_\-.\d]+/g, ' ')]).join(' | ');
};
/** Un campo que pide un secreto, o que lo escribe con puntos. */
const secreto = (e: HTMLElement): boolean => {
  const p = pistas(e);
  return SECRETO.test(p) || (e instanceof HTMLInputElement ? CORTO : CORTO_SOLO).test(p) || !/^(none)?$/.test(getComputedStyle(e).getPropertyValue('-webkit-text-security'));
};

/** El elemento editable que hay que vigilar al enfocar `e`, o null. */
export function editable(e: EventTarget | null): HTMLElement | null {
  if (!(e instanceof HTMLElement)) return null;
  if (e.getAttribute('data-palma') === 'no' || e.closest('[data-palma="no"]')) return null;
  if (e instanceof HTMLTextAreaElement) {
    // Los editores de código esconden un textarea por donde entra el teclado.
    const codigo = e.closest('.monaco-editor, .CodeMirror, .ace_editor, .xterm');
    return e.readOnly || e.disabled || codigo || e.offsetHeight < 12 || secreto(e) ? null : e;
  }
  if (e instanceof HTMLInputElement) {
    if (e.type === 'password') contrasenas.add(e);
    if (e.type !== 'text' || contrasenas.has(e) || e.readOnly || e.disabled || e.getAttribute('spellcheck') === 'false') return null;
    if (e.getAttribute('role') === 'combobox' || e.list || e.inputMode === 'numeric' || e.inputMode === 'url' || e.inputMode === 'email') return null;
    // Un título sí; un buscador, un nombre o una contraseña, no.
    return PRIVADO.test(pistas(e)) || secreto(e) || e.offsetWidth < 160 ? null : e;
  }
  if (!e.isContentEditable) return null;
  let r = e;
  while (r.parentElement?.isContentEditable) r = r.parentElement;
  if (r.closest('.cm-editor, .monaco-editor, .ace_editor') || r.matches('[role="combobox"], [role="searchbox"]') || secreto(r)) return null;
  const terco = r.matches('[data-lexical-editor], [data-slate-editor], .ql-editor, .ProseMirror, .ck-editor__editable, .mce-content-body, .public-DraftEditor-content, .editor-styles-wrapper *') || /^(mail\.google|outlook\.)/.test(location.hostname);
  return r.getAttribute('spellcheck') === 'false' && !terco ? null : r;
}
