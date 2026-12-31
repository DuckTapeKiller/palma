import { cambia, idioma, lee, sitio } from './ajustes';
import { campo, decora, por, teclaAyuda, traduce } from './dom';
import { ext } from './ext';
import { pide } from './pide';
import { enLoQueEscribes, texto } from './textos';

async function empieza(): Promise<void> {
  const encendido = campo('encendido');
  const aqui = campo('sitio');
  const [t] = await ext.tabs.query({ active: true, currentWindow: true });
  const url = t?.url ? new URL(t.url) : null;
  const dominio = url && /^https?:$/.test(url.protocol) ? url.hostname : null;
  por('tecla').textContent = teclaAyuda();

  const pinta = async (): Promise<void> => {
    const a = await lee();
    const i = idioma(a);
    traduce(i);
    por('dominio').textContent = dominio ?? texto(i, 'sinPagina');
    const si = dominio !== null && !a.sitios.includes(dominio);
    (por('fondo') as HTMLButtonElement).disabled = !si || !a.encendido;
    encendido.checked = a.encendido;
    aqui.checked = si;
    aqui.disabled = dominio === null || !a.encendido;
    const n = t?.id === undefined ? '' : await ext.action.getBadgeText({ tabId: t.id });
    por('estado').textContent = !a.encendido ? texto(i, 'apagada') : dominio === null ? texto(i, 'encendida') : !si ? texto(i, 'callada') : enLoQueEscribes(i, n);
  };
  encendido.addEventListener('change', () => void cambia(() => ({ encendido: encendido.checked })).then(pinta));
  aqui.addEventListener('change', () => {
    if (dominio) void sitio(dominio, aqui.checked).then(pinta);
  });
  por('fondo').addEventListener('click', () => {
    if (t?.id === undefined) return;
    void pide<boolean>({ tipo: 'a-fondo', tab: t.id })
      .catch(() => false)
      .then(async (abierto) => {
        if (abierto) {
          window.close();
          return;
        }
        por('falla').textContent = texto(idioma(await lee()), 'sinCampo');
        por('falla').hidden = false;
      });
  });
  por('ajustes').addEventListener('click', () => {
    void ext.runtime.openOptionsPage();
    window.close();
  });
  await pinta();
  decora(() => void pinta());
}

void empieza();
