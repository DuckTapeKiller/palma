import { CAMBIAN_LOS_AVISOS, botonEn, cambia, idioma, lee, pon, sitio, type Ajustes } from './ajustes';
import { campo, decora, por, teclaAyuda, traduce } from './dom';
import { ext } from './ext';
import { pide } from './pide';
import { cuantosIgnorados, DIALECTOS as NOMBRE_DIALECTO, GRUPOS, noArranca, NOMBRE_COMILLAS, quita as quitar, texto, tituloDe, VARIEDADES as NOMBRE_VARIEDAD, type Idioma } from './textos';
import { COMILLAS, DIALECTOS, inglesasApagadas, nombreInglesa, VARIEDADES, type Comillas, type Dialecto, type Regla, type Variedad } from './tipos';
import { Vigila } from './pagina/vigila';

const EJEMPLO = 'Hola, Ana. Ayer hable con tu hermano y me dijo que vendra el sabado. No se si el tren llega a tiempo, haber si hay suerte. La problema es que aun no tengo el billete, y hubieron muchas personas en la estacion.\n\nI recieved your message yesterday, and I would of answered sooner. She have a apple in the kitchen.';

let reglas: Regla[] = [];
let vigila: Vigila | null = null;
/** El idioma en que está pintada la página. */
let habla: Idioma | null = null;

const lista = (id: string): HTMLSelectElement => por(id) as HTMLSelectElement;

/** Todo lo que depende del idioma y no de lo demás. */
function ponIdioma(i: Idioma): void {
  if (i === habla) return;
  habla = i;
  traduce(i);
  document.title = texto(i, 'titulo');
  por('reglas').replaceChildren();
  lista('dialecto').replaceChildren(...DIALECTOS.map((v) => new Option(NOMBRE_DIALECTO[i][v], v)));
  lista('variedad').replaceChildren(...VARIEDADES.map((v) => new Option(NOMBRE_VARIEDAD[i][v], v)));
  lista('comillas').replaceChildren(...COMILLAS.map((v) => new Option(NOMBRE_COMILLAS[i][v], v)));
}

function pintaReglas(a: Ajustes, i: Idioma): void {
  const caja = por('reglas');
  if (!caja.childElementCount) {
    for (const [clase, nombre] of Object.entries(GRUPOS[i])) {
      const h = document.createElement('h3');
      h.textContent = nombre;
      const g = document.createElement('div');
      g.className = 'grupo';
      g.append(h, ...reglas.filter((r) => r.clase === clase).map((r) => fila(r, i)));
      caja.append(g);
    }
  }
  for (const r of reglas) campo(`r-${r.id}`).checked = a.reglas[r.id] ?? r.encendida;
}

function fila(r: Regla, i: Idioma): HTMLElement {
  const l = document.createElement('label');
  l.className = 'regla';
  const t = document.createElement('span');
  t.textContent = tituloDe(r, i);
  const e = document.createElement('span');
  e.className = 'suave';
  e.textContent = r.ejemplo;
  const c = document.createElement('input');
  c.type = 'checkbox';
  c.id = `r-${r.id}`;
  c.setAttribute('role', 'switch');
  c.addEventListener('change', () => void pon(r.id, c.checked));
  l.append(c, t, e);
  return l;
}

function pintaLista(id: string, xs: string[], quita: (x: string) => Promise<void>): void {
  por(id).replaceChildren(
    ...xs.map((x) => {
      const li = document.createElement('li');
      const b = document.createElement('button');
      b.type = 'button';
      b.textContent = '×';
      b.setAttribute('aria-label', quitar(habla ?? 'es', x));
      b.addEventListener('click', () => void quita(x));
      li.append(x, b);
      return li;
    }),
  );
  por(`sin-${id}`).hidden = xs.length > 0;
}

async function pinta(): Promise<void> {
  const a = await lee();
  const i = idioma(a);
  ponIdioma(i);
  pintaReglas(a, i);
  pintaLista('palabras', a.palabras, (x) => cambia((b) => ({ palabras: b.palabras.filter((y) => y !== x) })));
  pintaLista('sitios', a.sitios, (x) => sitio(x, true));
  // Dos reglas que dicen lo mismo pueden llamarse igual: van juntas.
  const apagadas = inglesasApagadas(a.reglas);
  const nombres = [...new Set(apagadas.map(nombreInglesa))];
  pintaLista('inglesas', nombres, async (x) => { for (const r of apagadas) if (nombreInglesa(r) === x) await pon(r, true); });
  por('caja-inglesas').hidden = apagadas.length === 0;
  campo('es').checked = a.es;
  campo('en').checked = a.en;
  lista('dialecto').value = a.dialecto;
  lista('dialecto').disabled = !a.en;
  lista('variedad').value = a.variedad;
  lista('variedad').disabled = !a.es;
  lista('comillas').value = a.comillas;
  lista('comillas').disabled = !a.es || a.reglas.comillas === false;
  const n = a.ignorados.length;
  por('ignorados').textContent = cuantosIgnorados(i, n);
  por('recupera').hidden = n === 0;
  vigila?.ponIgnorados(a.ignorados);
  vigila?.ponChapa(a.boton, i, null);
  campo('boton').checked = a.boton;
  pintaLista('sin-boton', a.sinBoton, (x) => botonEn(x, true));
  por('caja-sin-boton').hidden = a.sinBoton.length === 0;
}

async function empieza(): Promise<void> {
  por('tecla').textContent = teclaAyuda();
  decora();
  const a = await lee();
  ponIdioma(idioma(a));
  try {
    reglas = await pide<Regla[]>({ tipo: 'reglas' });
  } catch (e) {
    const f = por('fallo');
    f.textContent = noArranca(idioma(a), e instanceof Error ? e.message : 'error');
    f.hidden = false;
    return;
  }
  for (const l of ['es', 'en'] as const) campo(l).addEventListener('change', () => void cambia(() => ({ [l]: campo(l).checked })));
  campo('boton').addEventListener('change', () => void cambia(() => ({ boton: campo('boton').checked })));
  lista('dialecto').addEventListener('change', () => void cambia(() => ({ dialecto: lista('dialecto').value as Dialecto })));
  lista('variedad').addEventListener('change', () => void cambia(() => ({ variedad: lista('variedad').value as Variedad })));
  lista('comillas').addEventListener('change', () => void cambia(() => ({ comillas: lista('comillas').value as Comillas })));
  const prueba = por('prueba') as HTMLTextAreaElement;
  prueba.value = EJEMPLO;
  vigila = new Vigila(document, pide);
  await pinta();
  prueba.focus({ preventScroll: true });
  prueba.setSelectionRange(EJEMPLO.length, EJEMPLO.length);

  por('nueva').addEventListener('submit', (e) => {
    e.preventDefault();
    const c = campo('palabra');
    const xs = c.value.split(/[,;\s]+/).map((x) => x.trim().toLowerCase()).filter(Boolean);
    c.value = '';
    if (xs.length) void cambia((a) => ({ palabras: [...new Set([...a.palabras, ...xs])].sort((x, y) => x.localeCompare(y, 'es')) }));
  });
  por('recupera').addEventListener('click', () => void cambia(() => ({ ignorados: [] })));
  ext.storage.onChanged.addListener((c) => {
    void pinta();
    if (CAMBIAN_LOS_AVISOS.some((k) => k in c)) setTimeout(() => vigila?.otraVez(), 200);
  });
}

void empieza();
