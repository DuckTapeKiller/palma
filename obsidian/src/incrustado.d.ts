/** Lo que construye.mjs mete dentro de main.js. */
declare module 'incrustado:obrero' {
  const codigo: string;
  export default codigo;
}
declare module 'incrustado:motor' {
  /** El motor y los datos, comprimidos con gzip y en base64. */
  export const wasm: string;
  export const datos: string;
}
declare module 'incrustado:reglas' {
  const reglas: { id: string; clase: 'ortografia' | 'tildes' | 'confusiones' | 'gramatica' | 'puntuacion'; titulo: string; ejemplo: string; encendida: boolean }[];
  export default reglas;
}
