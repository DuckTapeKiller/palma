import { trazos } from '../logo';

/** El logo como elemento, para la tarjeta de la página. */
export function logo(d: Document, lado: number): SVGSVGElement {
  const n = 'http://www.w3.org/2000/svg';
  const s = d.createElementNS(n, 'svg');
  for (const [k, v] of Object.entries({ viewBox: '0 0 16 16', width: lado, height: lado, 'shape-rendering': 'crispEdges', 'aria-hidden': 'true' })) s.setAttribute(k, String(v));
  for (const t of trazos()) {
    const r = d.createElementNS(n, 'rect');
    for (const [k, v] of Object.entries({ ...t, height: 1 })) r.setAttribute(k, String(v));
    s.append(r);
  }
  return s;
}
