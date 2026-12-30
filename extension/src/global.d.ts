declare module '*.css' {
  const texto: string;
  export default texto;
}
/** Verdadero solo en la compilación que usan las pruebas. */
declare const __PRUEBAS__: boolean;
