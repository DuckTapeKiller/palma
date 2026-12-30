import { cambia, lee, sitio } from './ajustes';
import { campo, por, teclaAyuda } from './dom';
import { ext } from './ext';

async function empieza(): Promise<void> {
  const encendido = campo('encendido');
  const aqui = campo('sitio');
  const [t] = await ext.tabs.query({ active: true, currentWindow: true });
  const url = t?.url ? new URL(t.url) : null;
  const dominio = url && /^https?:$/.test(url.protocol) ? url.hostname : null;
  por('tecla').textContent = teclaAyuda();
  por('dominio').textContent = dominio ?? 'El navegador no deja revisar aquí';

  const pinta = async (): Promise<void> => {
    const a = await lee();
    const si = dominio !== null && !a.sitios.includes(dominio);
    encendido.checked = a.encendido;
    aqui.checked = si;
    aqui.disabled = dominio === null || !a.encendido;
    const n = t?.id === undefined ? '' : await ext.action.getBadgeText({ tabId: t.id });
    por('estado').textContent = !a.encendido ? 'Apagado' : dominio === null ? 'Encendido' : !si ? 'Callado en esta página' : n === '' ? 'Sin avisos en lo que estás escribiendo' : n === '1' ? '1 aviso en lo que estás escribiendo' : `${n} avisos en lo que estás escribiendo`;
  };
  encendido.addEventListener('change', () => void cambia(() => ({ encendido: encendido.checked })).then(pinta));
  aqui.addEventListener('change', () => {
    if (dominio) void sitio(dominio, aqui.checked).then(pinta);
  });
  por('ajustes').addEventListener('click', () => {
    void ext.runtime.openOptionsPage();
    window.close();
  });
  await pinta();
}

void empieza();
