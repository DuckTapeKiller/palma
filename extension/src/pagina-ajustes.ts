import { cambia, lee, pon, sitio, type Ajustes } from './ajustes';
import { campo, por, teclaAyuda } from './dom';
import { ext } from './ext';
import { pide } from './pide';
import type { Clase, Regla } from './tipos';
import { Vigila } from './pagina/vigila';

const GRUPOS: Record<Clase, string> = { ortografia: 'Ortografía', tildes: 'Tildes', confusiones: 'Confusiones', gramatica: 'Gramática', puntuacion: 'Puntuación y mayúsculas' };
const EJEMPLO = 'Hola, Ana. Ayer hable con tu hermano y me dijo que vendra el sabado. No se si el tren llega a tiempo, haber si hay suerte. La problema es que aun no tengo el billete, y hubieron muchas personas en la estacion.';

let reglas: Regla[] = [];
let vigila: Vigila | null = null;

function pintaReglas(a: Ajustes): void {
  const caja = por('reglas');
  if (!caja.childElementCount) {
    for (const [clase, nombre] of Object.entries(GRUPOS)) {
      const h = document.createElement('h3');
      h.textContent = nombre;
      const g = document.createElement('div');
      g.className = 'grupo';
      g.append(h, ...reglas.filter((r) => r.clase === clase).map(fila));
      caja.append(g);
    }
  }
  for (const r of reglas) campo(`r-${r.id}`).checked = a.reglas[r.id] ?? r.encendida;
}

function fila(r: Regla): HTMLElement {
  const l = document.createElement('label');
  l.className = 'regla';
  const t = document.createElement('span');
  t.textContent = r.titulo;
  const e = document.createElement('span');
  e.className = 'suave';
  e.textContent = r.ejemplo;
  const c = document.createElement('input');
  c.type = 'checkbox';
  c.id = `r-${r.id}`;
  c.setAttribute('role', 'switch');
  c.addEventListener('change', () => void pon(r.id, c.checked));
  l.append(t, e, c);
  return l;
}

function pintaLista(id: string, xs: string[], quita: (x: string) => Promise<void>): void {
  por(id).replaceChildren(
    ...xs.map((x) => {
      const li = document.createElement('li');
      const b = document.createElement('button');
      b.type = 'button';
      b.textContent = '×';
      b.setAttribute('aria-label', `Quitar ${x}`);
      b.addEventListener('click', () => void quita(x));
      li.append(x, b);
      return li;
    }),
  );
  por(`sin-${id}`).hidden = xs.length > 0;
}

async function pinta(): Promise<void> {
  const a = await lee();
  pintaReglas(a);
  pintaLista('palabras', a.palabras, (x) => cambia((b) => ({ palabras: b.palabras.filter((y) => y !== x) })));
  pintaLista('sitios', a.sitios, (x) => sitio(x, true));
  const n = a.ignorados.length;
  por('ignorados').textContent = n === 0 ? 'No has ignorado ninguno.' : n === 1 ? 'Has ignorado un aviso.' : `Has ignorado ${n} avisos.`;
  por('recupera').hidden = n === 0;
  vigila?.ponIgnorados(a.ignorados);
}

async function empieza(): Promise<void> {
  por('tecla').textContent = teclaAyuda();
  try {
    reglas = await pide<Regla[]>({ tipo: 'reglas' });
  } catch (e) {
    const f = por('fallo');
    f.textContent = `El motor de Lucio no ha arrancado (${e instanceof Error ? e.message : 'sin detalle'}). Recarga la página; si sigue igual, vuelve a instalar la extensión.`;
    f.hidden = false;
    return;
  }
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
    if ('reglas' in c || 'palabras' in c) setTimeout(() => vigila?.otraVez(), 200);
  });
}

void empieza();
