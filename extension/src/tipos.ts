/** Un aviso del motor. Las posiciones son índices de cadena de JavaScript. */
export interface Aviso {
  ini: number;
  fin: number;
  regla: string;
  clase: Clase;
  mensaje: string;
  escrito: string;
  propuestas: string[];
}

export type Clase = 'ortografia' | 'tildes' | 'confusiones' | 'gramatica' | 'puntuacion';

export interface Regla {
  id: string;
  clase: Clase;
  titulo: string;
  ejemplo: string;
  encendida: boolean;
}

export const NOMBRES: Record<Clase, string> = {
  ortografia: 'Ortografía',
  tildes: 'Tilde',
  confusiones: 'Confusión',
  gramatica: 'Gramática',
  puntuacion: 'Puntuación',
};

/** Lo que las páginas piden al fondo de la extensión. */
export type Peticion =
  | { tipo: 'revisa'; texto: string; markdown: boolean }
  | { tipo: 'reglas' }
  | { tipo: 'aprende'; palabra: string }
  | { tipo: 'apaga'; regla: string }
  | { tipo: 'ignora'; clave: string }
  | { tipo: 'dominio' }
  | { tipo: 'cuenta'; cuantos: number }
  | { tipo: 'abre-ajustes' };
