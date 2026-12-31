import { type App, ButtonComponent, Modal, PluginSettingTab, type SettingDefinitionItem, Setting } from 'obsidian';
import reglas from 'incrustado:reglas';
import { todasLasApagadas, type Lenguas } from '../../extension/src/bilingue';
import { cuantosIgnorados, DIALECTOS as NOMBRE_DIALECTO, GRUPOS, IDIOMAS, tituloDe, VARIEDADES as NOMBRE_VARIEDAD, type Clave, type Idioma } from '../../extension/src/textos';
import { DIALECTOS, inglesasApagadas, nombreInglesa, VARIEDADES, type Dialecto, type Variedad } from '../../extension/src/tipos';
import type PalmaPlugin from './main';

export interface Ajustes extends Lenguas {
  encendido: boolean;
  /** El idioma de los menús; `null` si no se ha elegido: el de Obsidian. */
  interfaz: Idioma | null;
  /** Reglas cuyo estado ha cambiado la persona. */
  reglas: Record<string, boolean>;
  palabras: string[];
  ignorados: string[];
}

export const DE_FABRICA: Ajustes = { encendido: true, es: true, en: true, dialecto: 'GB', variedad: 'ES', interfaz: null, reglas: {}, palabras: [], ignorados: [] };

/** Solo entra lo que tiene la forma debida: el archivo puede venir de otra versión o a medias. */
export function limpia(x: unknown): Ajustes {
  const o = (typeof x === 'object' && x !== null ? x : {}) as Record<string, unknown>;
  const textos = (y: unknown): string[] => (Array.isArray(y) ? y.filter((z): z is string => typeof z === 'string') : []);
  const r = typeof o.reglas === 'object' && o.reglas !== null ? Object.entries(o.reglas).filter((e): e is [string, boolean] => typeof e[1] === 'boolean') : [];
  const d = DIALECTOS.find((x) => x === o.dialecto) ?? 'GB';
  const v = VARIEDADES.find((x) => x === o.variedad) ?? 'ES';
  const i = o.interfaz === 'es' || o.interfaz === 'en' ? o.interfaz : null;
  return { encendido: o.encendido !== false, es: o.es !== false, en: o.en !== false, dialecto: d, variedad: v, interfaz: i, reglas: Object.fromEntries(r), palabras: textos(o.palabras), ignorados: textos(o.ignorados) };
}

export class PaginaDeAjustes extends PluginSettingTab {
  constructor(
    app: App,
    private readonly palma: PalmaPlugin,
  ) {
    super(app, palma);
  }

  getSettingDefinitions(): SettingDefinitionItem[] {
    const a = this.palma.ajustes;
    const i = this.palma.idioma;
    const di = (k: Clave): string => this.palma.di(k);
    const sueltas = inglesasApagadas(a.reglas);
    return [
      { name: di('revisa'), desc: di('revisaNota'), control: { type: 'toggle', key: 'encendido' } },
      {
        type: 'group',
        heading: di('lenguas'),
        items: [
          { name: di('corrigeEs'), desc: di('reconoce'), control: { type: 'toggle', key: 'es' } },
          { name: di('corrigeEn'), desc: di('otrasLenguas'), control: { type: 'toggle', key: 'en' } },
          { name: di('variedad'), desc: di('variedadAyuda'), control: { type: 'dropdown', key: 'variedad', options: NOMBRE_VARIEDAD[i] } },
          { name: di('dialecto'), control: { type: 'dropdown', key: 'dialecto', options: NOMBRE_DIALECTO[i] } },
          { name: di('interfaz'), desc: di('interfazAyuda'), control: { type: 'dropdown', key: 'interfaz', options: IDIOMAS } },
        ],
      },
      ...Object.entries(GRUPOS[i]).map(([clase, heading]): SettingDefinitionItem => ({
        type: 'group',
        heading,
        items: reglas.filter((r) => r.clase === clase).map((r) => ({ name: tituloDe(r, i), desc: r.ejemplo, control: { type: 'toggle' as const, key: `regla:${r.id}` } })),
      })),
      ...(sueltas.length
        ? [
            {
              type: 'list',
              heading: di('inglesas'),
              items: sueltas.map((r) => ({ name: nombreInglesa(r), searchable: false })),
              onDelete: (n) => {
                void this.palma.cambia({ reglas: Object.fromEntries(Object.entries(this.palma.ajustes.reglas).filter(([r]) => r !== sueltas[n])) }).then(() => {
                  this.update();
                });
              },
            } satisfies SettingDefinitionItem,
          ]
        : []),
      {
        type: 'list',
        heading: di('diccionario'),
        emptyState: di('sinPalabra'),
        items: a.palabras.map((p) => ({ name: p, searchable: false })),
        onDelete: (n) => {
          void this.palma.cambia({ palabras: a.palabras.filter((_, j) => j !== n) }).then(() => {
            this.update();
          });
        },
        addItem: {
          name: di('anadePalabras'),
          action: () => {
            new PidePalabras(this.app, di, (ps) => {
              void this.palma.cambia({ palabras: orden([...a.palabras, ...ps]) }).then(() => {
                this.update();
              });
            }).open();
          },
        },
      },
      {
        name: di('ignorados'),
        desc: cuantosIgnorados(i, a.ignorados.length),
        render: (s) => {
          s.addButton((b) => {
            b.setButtonText(di('recupera'))
              .setDisabled(this.palma.ajustes.ignorados.length === 0)
              .onClick(() => {
                void this.palma.cambia({ ignorados: [] }).then(() => {
                  this.update();
                });
              });
          });
        },
      },
    ];
  }

  getControlValue(key: string): unknown {
    const a = this.palma.ajustes;
    if (key === 'encendido' || key === 'es' || key === 'en' || key === 'dialecto' || key === 'variedad') return a[key];
    if (key === 'interfaz') return this.palma.idioma;
    const id = key.replace('regla:', '');
    return a.reglas[id] ?? reglas.find((r) => r.id === id)?.encendida ?? true;
  }

  async setControlValue(key: string, value: unknown): Promise<void> {
    const v = value === true;
    if (key === 'dialecto') {
      const dialecto = DIALECTOS.find((x): x is Dialecto => x === value);
      if (dialecto) await this.palma.cambia({ dialecto });
      return;
    }
    if (key === 'variedad') {
      const variedad = VARIEDADES.find((x): x is Variedad => x === value);
      if (variedad) await this.palma.cambia({ variedad });
      return;
    }
    if (key === 'interfaz') {
      if (value === 'es' || value === 'en') await this.palma.cambia({ interfaz: value });
      this.update();
      return;
    }
    await this.palma.cambia(key === 'encendido' || key === 'es' || key === 'en' ? { [key]: v } : { reglas: { ...this.palma.ajustes.reglas, [key.replace('regla:', '')]: v } });
  }
}

export const orden = (xs: string[]): string[] => [...new Set(xs.map((x) => x.trim().toLowerCase()).filter(Boolean))].sort((x, y) => x.localeCompare(y, 'es'));

export const apagadas = (a: Ajustes): string =>
  todasLasApagadas(
    reglas.filter((r) => !(a.reglas[r.id] ?? r.encendida)).map((r) => r.id),
    a.reglas,
  );

class PidePalabras extends Modal {
  constructor(
    app: App,
    private readonly di: (k: Clave) => string,
    private readonly hecho: (ps: string[]) => void,
  ) {
    super(app);
  }

  onOpen(): void {
    this.setTitle(this.di('anadePalabras'));
    let texto = '';
    const acaba = (): void => {
      const ps = texto.split(/[,;\s]+/).filter(Boolean);
      this.close();
      if (ps.length) this.hecho(ps);
    };
    new Setting(this.contentEl).setName(this.di('palabras')).setDesc(this.di('palabrasAyuda')).addText((t) => {
      t.onChange((v) => {
        texto = v;
      });
      t.inputEl.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' && !e.isComposing) acaba();
      });
    });
    new ButtonComponent(this.contentEl.createDiv({ cls: 'modal-button-container' })).setButtonText(this.di('anade')).setCta().onClick(acaba);
  }

  onClose(): void {
    this.contentEl.empty();
  }
}
