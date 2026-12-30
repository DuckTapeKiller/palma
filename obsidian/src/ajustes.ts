import { type App, ButtonComponent, Modal, PluginSettingTab, type SettingDefinitionItem, Setting } from 'obsidian';
import reglas from 'incrustado:reglas';
import type { Clase } from '../../extension/src/tipos';
import type LucioPlugin from './main';

export interface Ajustes {
  encendido: boolean;
  /** Reglas cuyo estado ha cambiado la persona. */
  reglas: Record<string, boolean>;
  palabras: string[];
  ignorados: string[];
}

export const DE_FABRICA: Ajustes = { encendido: true, reglas: {}, palabras: [], ignorados: [] };

/** Solo entra lo que tiene la forma debida: el archivo puede venir de otra versión o a medias. */
export function limpia(x: unknown): Ajustes {
  const o = (typeof x === 'object' && x !== null ? x : {}) as Record<string, unknown>;
  const textos = (y: unknown): string[] => (Array.isArray(y) ? y.filter((z): z is string => typeof z === 'string') : []);
  const r = typeof o.reglas === 'object' && o.reglas !== null ? Object.entries(o.reglas).filter((e): e is [string, boolean] => typeof e[1] === 'boolean') : [];
  return { encendido: o.encendido !== false, reglas: Object.fromEntries(r), palabras: textos(o.palabras), ignorados: textos(o.ignorados) };
}

const GRUPOS: Record<Clase, string> = { ortografia: 'Ortografía', tildes: 'Tildes', confusiones: 'Confusiones', gramatica: 'Gramática', puntuacion: 'Puntuación y mayúsculas' };

export class PaginaDeAjustes extends PluginSettingTab {
  constructor(
    app: App,
    private readonly lucio: LucioPlugin,
  ) {
    super(app, lucio);
  }

  getSettingDefinitions(): SettingDefinitionItem[] {
    const a = this.lucio.ajustes;
    return [
      { name: 'Revisar lo que escribo', desc: 'Para callar una sola nota, usa la orden «Revisar o callar esta nota».', control: { type: 'toggle', key: 'encendido' } },
      ...Object.entries(GRUPOS).map(([clase, heading]): SettingDefinitionItem => ({
        type: 'group',
        heading,
        items: reglas.filter((r) => r.clase === clase).map((r) => ({ name: r.titulo, desc: r.ejemplo, control: { type: 'toggle' as const, key: `regla:${r.id}` } })),
      })),
      {
        type: 'list',
        heading: 'Tu diccionario',
        emptyState: 'Todavía no has añadido ninguna palabra.',
        items: a.palabras.map((p) => ({ name: p, searchable: false })),
        onDelete: (i) => {
          void this.lucio.cambia({ palabras: a.palabras.filter((_, j) => j !== i) }).then(() => {
            this.update();
          });
        },
        addItem: {
          name: 'Añadir palabras',
          action: () => {
            new PidePalabras(this.app, (ps) => {
              void this.lucio.cambia({ palabras: orden([...a.palabras, ...ps]) }).then(() => {
                this.update();
              });
            }).open();
          },
        },
      },
      {
        name: 'Avisos ignorados',
        desc: a.ignorados.length === 1 ? 'Has ignorado un aviso.' : `Has ignorado ${a.ignorados.length} avisos.`,
        render: (s) => {
          s.addButton((b) => {
            b.setButtonText('Volver a mostrarlos')
              .setDisabled(this.lucio.ajustes.ignorados.length === 0)
              .onClick(() => {
                void this.lucio.cambia({ ignorados: [] }).then(() => {
                  this.update();
                });
              });
          });
        },
      },
    ];
  }

  getControlValue(key: string): unknown {
    const a = this.lucio.ajustes;
    if (key === 'encendido') return a.encendido;
    const id = key.replace('regla:', '');
    return a.reglas[id] ?? reglas.find((r) => r.id === id)?.encendida ?? true;
  }

  async setControlValue(key: string, value: unknown): Promise<void> {
    const v = value === true;
    await this.lucio.cambia(key === 'encendido' ? { encendido: v } : { reglas: { ...this.lucio.ajustes.reglas, [key.replace('regla:', '')]: v } });
  }
}

export const orden = (xs: string[]): string[] => [...new Set(xs.map((x) => x.trim().toLowerCase()).filter(Boolean))].sort((x, y) => x.localeCompare(y, 'es'));

export const apagadas = (a: Ajustes): string[] => reglas.filter((r) => !(a.reglas[r.id] ?? r.encendida)).map((r) => r.id);

class PidePalabras extends Modal {
  constructor(
    app: App,
    private readonly hecho: (ps: string[]) => void,
  ) {
    super(app);
  }

  onOpen(): void {
    this.setTitle('Añadir palabras');
    let texto = '';
    const acaba = (): void => {
      const ps = texto.split(/[,;\s]+/).filter(Boolean);
      this.close();
      if (ps.length) this.hecho(ps);
    };
    new Setting(this.contentEl).setName('Palabras').setDesc('Puedes poner varias, separadas por comas.').addText((t) => {
      t.onChange((v) => {
        texto = v;
      });
      t.inputEl.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' && !e.isComposing) acaba();
      });
    });
    new ButtonComponent(this.contentEl.createDiv({ cls: 'modal-button-container' })).setButtonText('Añadir').setCta().onClick(acaba);
  }

  onClose(): void {
    this.contentEl.empty();
  }
}
