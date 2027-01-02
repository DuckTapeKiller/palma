// Las páginas de prueba, servidas en este ordenador.
import { build } from 'esbuild';
import { createServer } from 'node:http';
import { fileURLToPath } from 'node:url';

export const TEXTO = 'Hola, Ana, manana ire a la estacion con mi hermano.';
const cab = (t) => `<!doctype html><html lang="es"><head><meta charset="utf-8"><title>${t}</title><style>
body{font:16px/1.5 system-ui;margin:20px;max-width:760px;background:#fff;color:#222}textarea,input,[contenteditable]{font:16px/1.5 Georgia;width:100%;box-sizing:border-box;padding:8px;border:1px solid #999;margin:0 0 10px}p{margin:0}</style></head><body>`;

const PAGINAS = {
  '/campos': `${cab('Campos')}
<textarea id="area" rows="3">${TEXTO}</textarea>
<input id="titulo" type="text" name="post_title" value="El arbol de mi jardin">
<input id="usuario" type="text" name="username" value="arbol jardin estacion">
<input id="busca" type="text" name="q" placeholder="Buscar" value="arbol jardin estacion">
<input id="clave" type="password" value="estacion">
<textarea id="lectura" readonly>estacion</textarea>
<div id="simple" contenteditable="true">${TEXTO}</div>
<div id="gmail" contenteditable="true" role="textbox"><div>Hola, Ana:</div><div><br></div><div>Manana ire a la <b>esta</b>cion con mi hermano.</div><div>Un <code>camion</code> grande y un arbol.</div><div contenteditable="false">Firma: camion</div></div>
<div id="sombra"></div><script>const s=document.getElementById('sombra').attachShadow({mode:'open'});s.innerHTML='<textarea id="dentro" rows="2" style="width:100%">Una cancion.</textarea>'</script>
<div style="height:120px;overflow:auto;border:1px solid #999"><div id="largo" contenteditable="true">${'<p>Todo va bien.</p>'.repeat(20)}<p>Otra cancion.</p></div></div>
<dialog id="dialogo"><textarea id="en-dialogo" rows="2">Una cancion.</textarea></dialog>
<div style="height:1200px"></div></body></html>`,
  '/editores': `${cab('Editores')}<script>window.TEXTO=${JSON.stringify(TEXTO)}</script>
<div id="prosemirror"></div><div id="lexical" contenteditable="true" data-lexical-editor="true" spellcheck="false"></div><div id="quill"></div><div id="slate"></div><div id="react"></div><div id="ckeditor"></div><textarea id="tinymce"></textarea>
<script type="module" src="/editores.js"></script></body></html>`,
  // Una ventanita de mensajes con su botón de enviar encima del texto, que se cierra al pulsar fuera.
  '/chat': `${cab('Chat')}<div id="ventana" style="position:relative;width:500px;margin-top:260px"><div id="chat" contenteditable="true" style="min-height:44px;padding:10px 50px 10px 12px;border-radius:12px;margin:0">Nos vemos manana en el cafe</div><button id="envia" style="position:absolute;right:6px;bottom:6px;width:36px;height:34px">➤</button></div>
<script>window.enviados=0;document.getElementById('envia').onclick=()=>{window.enviados++};document.addEventListener('mousedown',(e)=>{if(!document.getElementById('ventana').contains(e.target))document.getElementById('ventana').hidden=true})</script></body></html>`,
  '/marcos': `${cab('Marcos')}<iframe id="vacio" style="width:100%;height:90px"></iframe><iframe id="blob" style="width:100%;height:90px"></iframe>
<script>const h='<p contenteditable="true" id="p">Una cancion.</p>';const v=document.getElementById('vacio');v.contentDocument.body.innerHTML=h;document.getElementById('blob').src=URL.createObjectURL(new Blob(['<!doctype html><body>'+h],{type:'text/html'}));</script></body></html>`,
};

export async function servidor() {
  const js = (await build({ entryPoints: [fileURLToPath(new URL('paginas/editores.js', import.meta.url))], bundle: true, write: false, format: 'esm', define: { 'process.env.NODE_ENV': '"production"' }, loader: { '.css': 'text' }, logLevel: 'error' })).outputFiles[0].contents;
  const s = createServer((q, r) => {
    const u = new URL(q.url, 'http://x');
    if (u.pathname === '/editores.js') return r.writeHead(200, { 'content-type': 'text/javascript' }).end(js);
    const p = PAGINAS[u.pathname];
    const h = { 'content-type': 'text/html; charset=utf-8' };
    // Una página con las normas más estrictas que se ven por ahí.
    if (u.searchParams.has('estricta')) h['content-security-policy'] = "default-src 'none'; script-src 'self' 'unsafe-inline'";
    r.writeHead(p ? 200 : 404, h).end(p ?? '');
  });
  await new Promise((f) => s.listen(0, '127.0.0.1', f));
  return { url: `http://127.0.0.1:${s.address().port}`, cierra: () => s.close() };
}
