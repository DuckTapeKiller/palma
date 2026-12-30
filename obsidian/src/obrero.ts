// El motor corre aquí, en su propio hilo: por larga que sea la nota, Obsidian no se para.
import { initSync, Lucio } from '../../motor/lucio_wasm.js';

export type Orden = { tipo: 'arranca'; wasm: string; datos: string } | { tipo: 'ajusta'; apagadas: string; propias: string } | { tipo: 'revisa'; n: number; texto: string };
export type Respuesta = { tipo: 'listo' } | { tipo: 'fallo'; que: string } | { tipo: 'avisos'; n: number; avisos: string };

const hilo = self as unknown as { postMessage(r: Respuesta): void; onmessage: ((e: MessageEvent<Orden>) => void) | null };
let lucio: Lucio | null = null;

async function abre(b64: string): Promise<Uint8Array> {
  const crudo = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
  const s = new Blob([crudo]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Uint8Array(await new Response(s).arrayBuffer());
}

/** Las órdenes se atienden por turno: lo que llega mientras se arranca, espera. */
let turno: Promise<void> = Promise.resolve();
hilo.onmessage = (e) => {
  turno = turno.then(() => atiende(e.data)).catch((x: unknown) => {
    hilo.postMessage({ tipo: 'fallo', que: x instanceof Error ? x.message : 'error' });
  });
};

async function atiende(o: Orden): Promise<void> {
  if (o.tipo === 'arranca') {
    const [wasm, datos] = await Promise.all([abre(o.wasm), abre(o.datos)]);
    initSync({ module: wasm as Uint8Array<ArrayBuffer> });
    lucio = new Lucio(datos);
    hilo.postMessage({ tipo: 'listo' });
  } else if (o.tipo === 'ajusta') {
    lucio?.ajusta(o.apagadas, o.propias);
  } else {
    hilo.postMessage({ tipo: 'avisos', n: o.n, avisos: lucio?.revisa(o.texto, true) ?? '[]' });
  }
}
