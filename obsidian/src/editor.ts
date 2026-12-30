import { type Extension, Prec, type Range, StateEffect, StateField, type Text } from '@codemirror/state';
import { Decoration, type DecorationSet, EditorView, keymap, showTooltip, type Tooltip, ViewPlugin, type ViewUpdate } from '@codemirror/view';
import { claveDe, recoloca } from '../../extension/src/edicion';
import { NOMBRES, type Aviso, type Clase } from '../../extension/src/tipos';

/** Lo que el editor necesita del plugin. */
export interface Casa {
  revisa(texto: string): Promise<Aviso[] | null>;
  activo(): boolean;
  ignorado(clave: string): boolean;
  aprende(palabra: string): void;
  ignora(clave: string): void;
  apaga(regla: string): void;
  cuenta(vista: EditorView, cuantos: number): void;
  /** Este editor se ha cerrado. */
  olvida(vista: EditorView): void;
}

const PAUSA = 350;
/** Lo que se espera antes de señalar la palabra que se está escribiendo. */
const CALMA = 1200;
const TRAZO: Record<Clase, string> = { ortografia: 'grafia', tildes: 'grafia', confusiones: 'frase', gramatica: 'frase', puntuacion: 'signo' };

const pon = StateEffect.define<Aviso[]>();
const abre = StateEffect.define<{ aviso: Aviso; foco: boolean } | null>();
/** Pide otra revisión sin que haya cambiado el texto. */
export const otraVez = StateEffect.define<null>();

const lineas = (d: Text): string => d.toString();

/** Los avisos y sus subrayados, que viajan con el texto. */
const campo = StateField.define<{ avisos: Aviso[]; marcas: DecorationSet }>({
  create: () => ({ avisos: [], marcas: Decoration.none }),
  update(v, tr) {
    let avisos = v.avisos;
    if (tr.docChanged && avisos.length) {
      avisos = avisos.flatMap((a) => {
        if (tr.changes.touchesRange(a.ini, a.fin)) return [];
        const ini = tr.changes.mapPos(a.ini, 1);
        return ini === a.ini ? [a] : [{ ...a, ini, fin: ini + a.fin - a.ini }];
      });
    }
    for (const e of tr.effects) if (e.is(pon)) avisos = e.value;
    if (avisos === v.avisos) return v;
    const rs: Range<Decoration>[] = avisos.map((a) => Decoration.mark({ class: `lucio-marca lucio-${TRAZO[a.clase]}` }).range(a.ini, a.fin));
    return { avisos, marcas: Decoration.set(rs, true) };
  },
  provide: (f) => EditorView.decorations.from(f, (v) => v.marcas),
});

function tarjetas(casa: Casa): StateField<Tooltip | null> {
  return StateField.define<Tooltip | null>({
    create: () => null,
    update(v, tr) {
      for (const e of tr.effects) if (e.is(abre)) return e.value && tarjeta(casa, e.value.aviso, e.value.foco);
      if (!v || tr.docChanged) return null;
      // Al soltar el ratón, el editor repite la selección: la tarjeta solo se va si el cursor sale de la palabra.
      const { head, empty } = tr.newSelection.main;
      return empty && head >= v.pos && head <= (v.end ?? v.pos) ? v : null;
    },
    provide: (f) => showTooltip.from(f),
  });
}

function tarjeta(casa: Casa, a: Aviso, foco: boolean): Tooltip {
  return {
    pos: a.ini,
    end: a.fin,
    above: false,
    create: (vista) => {
      const dom = createDiv({ cls: 'lucio-tarjeta', attr: { role: 'dialog', 'aria-label': a.mensaje } });
      const cierra = (): void => {
        vista.dispatch({ effects: abre.of(null) });
        vista.focus();
      };
      const boton = (en: HTMLElement, texto: string, cls: string, f: () => void): void => {
        en.createEl('button', { text: texto, cls }).addEventListener('click', f);
      };
      dom.createDiv({ cls: `lucio-clase lucio-de-${TRAZO[a.clase]}`, text: NOMBRES[a.clase] });
      dom.createDiv({ cls: 'lucio-mensaje', text: a.mensaje });
      if (a.propuestas.length) {
        const ps = dom.createDiv({ cls: 'lucio-propuestas' });
        a.propuestas.forEach((p, i) => {
          boton(ps, p.trim() === '' ? 'un solo espacio' : p, i ? 'lucio-otra' : 'mod-cta', () => {
            if (vista.state.sliceDoc(a.ini, a.fin) !== a.escrito) return;
            vista.dispatch({ changes: { from: a.ini, to: a.fin, insert: p }, selection: { anchor: a.ini + p.length }, userEvent: 'input.complete', effects: abre.of(null) });
            vista.focus();
          });
        });
      }
      const pie = dom.createDiv({ cls: 'lucio-pie' });
      if (['palabra', 'nombre', 'pegadas', 'tilde'].includes(a.regla)) {
        boton(pie, 'Añadir al diccionario', 'clickable-icon', () => {
          cierra();
          casa.aprende(a.escrito);
        });
      }
      boton(pie, 'Ignorar', 'clickable-icon', () => {
        cierra();
        casa.ignora(claveDe(lineas(vista.state.doc), a));
      });
      boton(pie, 'Apagar esta regla', 'clickable-icon', () => {
        cierra();
        casa.apaga(a.regla);
      });
      // Pulsar en la tarjeta no quita el cursor del texto.
      dom.addEventListener('mousedown', (e) => {
        e.preventDefault();
      });
      dom.addEventListener('keydown', (e) => {
        const bs = Array.from(dom.querySelectorAll('button'));
        const i = bs.indexOf(dom.ownerDocument.activeElement as HTMLButtonElement);
        const paso = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1, Tab: e.shiftKey ? -1 : 1 }[e.key];
        if (e.key === 'Escape') cierra();
        else if (paso) bs[(i + paso + bs.length) % bs.length]?.focus();
        else return;
        e.preventDefault();
        e.stopPropagation();
      });
      return {
        dom,
        overlap: true,
        // Que no se salga del panel, que la cortaría.
        getCoords: (pos) => {
          const c = vista.coordsAtPos(pos) ?? vista.dom.getBoundingClientRect();
          const e = vista.dom.getBoundingClientRect();
          const left = Math.max(e.left + 4, Math.min(c.left, e.right - dom.offsetWidth - 12));
          return { left, right: left, top: c.top, bottom: c.bottom };
        },
        mount: () => {
          if (foco) dom.querySelector('button')?.focus();
        },
      };
    },
  };
}

function revisor(casa: Casa): Extension {
  return ViewPlugin.fromClass(
    class {
      private reloj: number | null = null;
      private vivo = true;
      private tecla = 0;
      /** Hay una revisión en marcha; si el texto cambia mientras tanto, se hace otra al acabar. */
      private ocupado = false;
      private otra = false;

      constructor(private readonly vista: EditorView) {
        // Desde ya, para que se le avise si el motor se cae antes de la primera revisión.
        casa.cuenta(vista, 0);
        this.luego(50);
      }

      update(u: ViewUpdate): void {
        if (u.docChanged && u.transactions.some((t) => t.isUserEvent('input') || t.isUserEvent('delete'))) this.tecla = Date.now();
        if (u.docChanged || u.transactions.some((t) => t.effects.some((e) => e.is(otraVez)))) this.luego(PAUSA);
      }

      destroy(): void {
        this.vivo = false;
        if (this.reloj !== null) window.clearTimeout(this.reloj);
        casa.olvida(this.vista);
      }

      private luego(ms: number): void {
        if (this.reloj !== null) window.clearTimeout(this.reloj);
        this.reloj = window.setTimeout(() => {
          this.reloj = null;
          void this.revisa();
        }, ms);
      }

      private async revisa(): Promise<void> {
        if (this.ocupado) {
          this.otra = true;
          return;
        }
        const texto = lineas(this.vista.state.doc);
        const calla = !casa.activo() || /^---\n(?:(?!---).*\n)*?lucio: *(?:false|no)\s*\n/.test(texto.slice(0, 4000));
        this.ocupado = true;
        const todos = calla ? [] : await casa.revisa(texto);
        this.ocupado = false;
        // Si el motor se ha caído, los avisos se quedan como estaban hasta que haya otro.
        if (!this.vivo || !todos) return;
        if (this.otra) {
          this.otra = false;
          this.luego(0);
        }
        const ahora = lineas(this.vista.state.doc);
        const { head, empty } = this.vista.state.selection.main;
        const pronto = Date.now() - this.tecla < CALMA;
        let falta = false;
        const avisos = recoloca(todos, texto, ahora).filter((a) => {
          if (pronto && empty && a.fin === head) {
            falta = true;
            return false;
          }
          return !casa.ignorado(claveDe(ahora, a));
        });
        if (falta && this.reloj === null) this.luego(CALMA);
        this.vista.dispatch({ effects: pon.of(avisos) });
        casa.cuenta(this.vista, avisos.length);
      }
    },
  );
}

export function extension(casa: Casa): Extension {
  const t = tarjetas(casa);
  return [
    campo,
    t,
    revisor(casa),
    EditorView.domEventHandlers({
      click: (e, vista) => {
        if (e.button !== 0 || e.detail > 1 || !vista.state.selection.main.empty) return false;
        const p = vista.posAtCoords({ x: e.clientX, y: e.clientY });
        const a = p === null ? undefined : vista.state.field(campo).avisos.find((x) => x.ini <= p && p <= x.fin);
        if (a) vista.dispatch({ effects: abre.of({ aviso: a, foco: false }) });
        return false;
      },
    }),
    Prec.highest(
      keymap.of([
        {
          key: 'Escape',
          run: (vista) => {
            if (!vista.state.field(t)) return false;
            vista.dispatch({ effects: abre.of(null) });
            return true;
          },
        },
      ]),
    ),
  ];
}

/** Lleva al aviso siguiente al cursor, o al primero, y abre su tarjeta. Dice si había alguno. */
export function siguiente(vista: EditorView): boolean {
  const { avisos } = vista.state.field(campo);
  const c = vista.state.selection.main.head;
  const a = avisos.find((x) => x.fin >= c) ?? avisos[0];
  if (!a) return false;
  vista.dispatch({ selection: { anchor: a.fin }, scrollIntoView: true });
  vista.dispatch({ effects: abre.of({ aviso: a, foco: true }) });
  return true;
}
