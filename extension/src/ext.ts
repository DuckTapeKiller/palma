/** La misma interfaz en Chrome y en Firefox. */
const g = globalThis as unknown as { browser?: typeof chrome; chrome: typeof chrome };
export const ext: typeof chrome = g.browser ?? g.chrome;
