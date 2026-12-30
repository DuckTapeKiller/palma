import type { EditorView } from '@codemirror/view';
import { type Editor, MarkdownView, Menu, Notice, Plugin, type TFile } from 'obsidian';
import { apagadas, DE_FABRICA, limpia, orden, PaginaDeAjustes, type Ajustes } from './ajustes';
import { extension, otraVez, siguiente, type Casa } from './editor';
import { Motor } from './motor';

const TOPE_IGNORADOS = 2000;

export default class LucioPlugin extends Plugin implements Casa {
  ajustes: Ajustes = DE_FABRICA;
  private motor: Motor | null = null;
  private caidas = 0;
  private ultima = 0;
  private barra: HTMLElement | null = null;
  private readonly cuentas = new Map<EditorView, number>();
  private pagina: PaginaDeAjustes | null = null;

  async onload(): Promise<void> {
    this.ajustes = limpia(await this.loadData());
    this.registerEditorExtension(extension(this));
    this.pagina = new PaginaDeAjustes(this.app, this);
    this.addSettingTab(this.pagina);

    this.barra = this.addStatusBarItem();
    this.barra.addClass('mod-clickable');
    this.barra.setAttribute('aria-label', 'Lucio, corrector de español');
    this.registerDomEvent(this.barra, 'click', (e) => {
      this.menu(e);
    });
    this.registerEvent(
      this.app.workspace.on('active-leaf-change', () => {
        this.pintaBarra();
      }),
    );
    this.pintaBarra();

    this.addCommand({
      id: 'siguiente',
      name: 'Corregir el siguiente aviso',
      editorCallback: (editor) => {
        this.siguiente(editor);
      },
    });
    this.addCommand({
      id: 'nota',
      name: 'Revisar o callar esta nota',
      checkCallback: (mira) => {
        const f = this.app.workspace.getActiveFile();
        if (f?.extension !== 'md') return false;
        if (!mira) void this.cambiaNota(f);
        return true;
      },
    });
    this.addCommand({
      id: 'encender',
      name: 'Encender o apagar en todas las notas',
      callback: () => {
        void this.cambia({ encendido: !this.ajustes.encendido }).then(() => new Notice(this.ajustes.encendido ? 'Lucio está encendido.' : 'Lucio está apagado.'));
      },
    });

    // Los datos del motor pesan: se abren cuando Obsidian ya se ve.
    this.app.workspace.onLayoutReady(() => {
      if (this.ajustes.encendido) this.arranca();
    });
  }

  onunload(): void {
    this.motor?.termina();
    this.motor = null;
  }

  async onExternalSettingsChange(): Promise<void> {
    this.ajustes = limpia(await this.loadData());
    this.aplica();
    this.pagina?.update();
  }

  private arranca(): Motor {
    if (!this.motor) {
      const m = new Motor(() => {
        // Si el hilo se cae, la próxima revisión abre otro, pero no sin fin.
        if (Date.now() - this.ultima > 600_000) this.caidas = 0;
        this.ultima = Date.now();
        this.caidas++;
        if (this.caidas <= 3) {
          this.motor = null;
          this.repite();
        }
        else new Notice('Lucio se ha parado. Apágalo y vuelve a encenderlo.');
      });
      m.listo.catch((e: unknown) => {
        new Notice(`Lucio no ha podido arrancar: ${e instanceof Error ? e.message : 'error'}`);
      });
      m.ajusta(apagadas(this.ajustes), this.ajustes.palabras);
      this.motor = m;
    }
    return this.motor;
  }

  async cambia(c: Partial<Ajustes>): Promise<void> {
    this.ajustes = { ...this.ajustes, ...c };
    if (c.encendido && this.caidas > 3) {
      this.caidas = 0;
      this.motor = null;
    }
    this.aplica();
    await this.saveData(this.ajustes);
  }

  private repite(): void {
    for (const v of this.cuentas.keys()) v.dispatch({ effects: otraVez.of(null) });
  }

  private aplica(): void {
    this.motor?.ajusta(apagadas(this.ajustes), this.ajustes.palabras);
    this.repite();
    this.pintaBarra();
  }

  // ─── lo que pide el editor ───

  activo(): boolean {
    return this.ajustes.encendido;
  }

  revisa(texto: string): ReturnType<Motor['revisa']> {
    return this.arranca().revisa(texto);
  }

  ignorado(clave: string): boolean {
    return this.ajustes.ignorados.includes(clave);
  }

  aprende(palabra: string): void {
    void this.cambia({ palabras: orden([...this.ajustes.palabras, palabra]) });
  }

  ignora(clave: string): void {
    void this.cambia({ ignorados: [...this.ajustes.ignorados, clave].slice(-TOPE_IGNORADOS) });
  }

  apaga(regla: string): void {
    void this.cambia({ reglas: { ...this.ajustes.reglas, [regla]: false } });
  }

  cuenta(vista: EditorView, cuantos: number): void {
    this.cuentas.set(vista, cuantos);
    this.pintaBarra();
  }

  olvida(vista: EditorView): void {
    this.cuentas.delete(vista);
    this.pintaBarra();
  }

  // ─── la barra y las órdenes ───

  private vista(editor?: Editor): EditorView | undefined {
    const e = editor ?? this.app.workspace.getActiveViewOfType(MarkdownView)?.editor;
    // Obsidian no publica el tipo de este campo, pero es la vía que enseña su documentación.
    return (e as unknown as { cm?: EditorView } | undefined)?.cm;
  }

  private pintaBarra(): void {
    const v = this.vista();
    const n = v ? (this.cuentas.get(v) ?? 0) : 0;
    this.barra?.setText(!this.ajustes.encendido ? 'Lucio apagado' : n === 0 ? 'Lucio' : n === 1 ? 'Lucio: 1 aviso' : `Lucio: ${n} avisos`);
  }

  private siguiente(editor?: Editor): void {
    const v = this.vista(editor);
    if (v && !siguiente(v)) new Notice('No hay avisos en esta nota.');
  }

  private async cambiaNota(f: TFile): Promise<void> {
    let calla = false;
    try {
      await this.app.fileManager.processFrontMatter(f, (p: Record<string, unknown>) => {
        if (p.lucio === false) delete p.lucio;
        else {
          p.lucio = false;
          calla = true;
        }
      });
    } catch {
      new Notice('No se han podido cambiar las propiedades de esta nota: están mal escritas.');
      return;
    }
    new Notice(calla ? 'Lucio no revisará esta nota.' : 'Lucio revisa esta nota.');
  }

  private menu(e: MouseEvent): void {
    const m = new Menu();
    const f = this.app.workspace.getActiveFile();
    if (this.ajustes.encendido && f?.extension === 'md') {
      m.addItem((i) => i.setTitle('Corregir el siguiente aviso').setIcon('arrow-down').onClick(() => { this.siguiente(); }));
      const calla: unknown = this.app.metadataCache.getFileCache(f)?.frontmatter?.lucio;
      m.addItem((i) => i.setTitle(calla === false ? 'Revisar esta nota' : 'Callar en esta nota').setIcon('file-text').onClick(() => void this.cambiaNota(f)));
      m.addSeparator();
    }
    m.addItem((i) => i.setTitle(this.ajustes.encendido ? 'Apagar en todas las notas' : 'Encender').setIcon('power').onClick(() => void this.cambia({ encendido: !this.ajustes.encendido })));
    m.showAtMouseEvent(e);
  }
}
