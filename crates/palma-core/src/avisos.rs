//! Lo que Palma dice de un texto.

/// Los grupos que se pueden apagar en los ajustes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clase {
    Ortografia,
    Tildes,
    Confusiones,
    Gramatica,
    Puntuacion,
    /// Los grupos del inglés, que revisa otro motor.
    Ingles,
}

impl Clase {
    pub fn nombre(self) -> &'static str {
        match self {
            Clase::Ortografia => "ortografia",
            Clase::Tildes => "tildes",
            Clase::Confusiones => "confusiones",
            Clase::Gramatica => "gramatica",
            Clase::Puntuacion => "puntuacion",
            Clase::Ingles => "ingles",
        }
    }
}

/// Una regla: su nombre, su grupo y lo que hace, para la página de ajustes.
pub struct Regla {
    pub id: &'static str,
    pub clase: Clase,
    pub titulo: &'static str,
    pub ejemplo: &'static str,
    /// Las que discuten una costumbre extendida vienen apagadas.
    pub encendida: bool,
}

macro_rules! reglas {
    ($($id:ident $n:literal $c:ident $on:literal $t:literal $e:literal;)*) => {
        $(pub const $id: &str = $n;)*
        pub const REGLAS: &[Regla] = &[$(Regla { id: $n, clase: Clase::$c, titulo: $t, ejemplo: $e, encendida: $on },)*];
    };
}

reglas! {
    PALABRA "palabra" Ortografia true "Palabras mal escritas" "haver → haber";
    NOMBRE "nombre" Ortografia true "Nombres propios en minúscula" "españa → España";
    PEGADAS "pegadas" Ortografia true "Palabras pegadas o partidas por error" "aveces → a veces";
    VARIEDAD "variedad" Ortografia true "Formas de otros países" "un video → un vídeo";
    LUGAR "lugar" Ortografia true "Lugares con nombre español" "New York → Nueva York";
    EXTRANJERISMO "extranjerismo" Ortografia false "Palabras extranjeras con equivalente español" "el password → la contraseña";
    TILDE "tilde" Tildes true "Tildes que faltan o sobran" "cancion → canción";
    TILDE_CONTEXTO "tilde-contexto" Tildes true "Tildes que dependen de la frase" "ayer hablo → ayer habló";
    SOLO "solo" Tildes false "«Sólo» y «éste» con tilde" "sólo vino éste → solo vino este";
    PARECIDA "parecida" Confusiones true "Palabras que suenan igual" "lo a echo → lo ha hecho";
    LOCUCION "locucion" Confusiones true "Expresiones mal construidas" "contra más → cuanto más";
    ARTICULO "articulo" Gramatica true "Concordancia del artículo y el nombre" "la problema → el problema";
    ADJETIVO "adjetivo" Gramatica true "Concordancia del nombre y el adjetivo" "las casas blanco → las casas blancas";
    SUJETO "sujeto" Gramatica true "Concordancia del sujeto y el verbo" "la gente que vinieron → la gente que vino";
    CONCORDANCIA "concordancia" Gramatica true "Otras concordancias, al revisar a fondo" "el resultado de las pruebas llegaron → el resultado de las pruebas llegó";
    FALTA_O_SOBRA "falta-o-sobra" Gramatica true "Palabras que faltan o sobran, al revisar a fondo" "voy ir → voy a ir";
    HABER "haber" Gramatica true "«Haber» y «hacer» impersonales" "habían muchas personas → había muchas personas";
    DEQUE "deque" Gramatica true "«Que» y «de que»" "pienso de que → pienso que";
    LE_LA "le-la" Gramatica true "«La» por «le»" "la dije que no → le dije que no";
    LE_LES "le-les" Gramatica true "«Le» y «les»" "le dije a mis padres → les dije a mis padres";
    MODO "modo" Gramatica true "Tiempos y modos del verbo" "quiero que vienes → quiero que vengas";
    CONTRACCION "contraccion" Gramatica true "Contracciones «al» y «del»" "de el coche → del coche";
    ENLACE "enlace" Gramatica true "«E» y «u» delante de i y o" "padre y hijo → padre e hijo";
    ORDINAL "ordinal" Gramatica true "«Primera» y «tercera» delante de nombre femenino" "la primer vez → la primera vez";
    APERTURA "apertura" Puntuacion true "Signos de apertura" "Vienes? → ¿Vienes?";
    ESPACIOS "espacios" Puntuacion true "Espacios junto a los signos" "hola ,Ana → hola, Ana";
    REPETIDA "repetida" Puntuacion true "Palabras repetidas" "de de → de";
    SIGNO_DOBLE "signo-doble" Puntuacion true "Punto detrás de ? o !" "¿Vienes?. → ¿Vienes?";
    PREGUNTA_SIN_SIGNOS "pregunta" Puntuacion true "Preguntas sin signos" "cual es tu nombre → ¿Cuál es tu nombre?";
    COMA_SALUDO "saludo" Puntuacion true "Signos del saludo" "Hola Ana → Hola, Ana";
    SIGNO_SUELTO "signo-suelto" Puntuacion true "Signos que se cuelan" "¿Te vienes= ? → ¿Te vienes?";
    COMILLAS "comillas" Puntuacion true "Comillas" "\"hola\" → «hola»";
    PUNTO_DENTRO "punto-dentro" Puntuacion true "Punto antes de cerrar comillas o paréntesis" "(Eso creo.) → (Eso creo).";
    PUNTO_FINAL "punto-final" Puntuacion true "Punto que falta al final del párrafo" "No vino nadie más → No vino nadie más.";
    ABREVIATURA "abreviatura" Puntuacion true "Abreviaturas sin punto" "el Sr Pérez → el Sr. Pérez";
    RAYA "raya" Puntuacion true "Rayas y guiones" "el libro — el tercero — gustó → el libro —el tercero— gustó";
    DIALOGO "dialogo" Puntuacion true "Rayas en los diálogos" "—Me voy. —dijo Ana → —Me voy —dijo Ana";
    COMA "coma" Puntuacion true "Comas con «pero», «sino» y «así que»" "quise ir pero llovía → quise ir, pero llovía";
    CIFRAS "cifras" Puntuacion true "Fechas, horas y cifras" "los 80's → los 80";
    UNIDADES "unidades" Puntuacion false "Espacio entre la cifra y el símbolo" "el 50% → el 50 %";
    MINUSCULA "minuscula" Puntuacion true "Idiomas y cargos en minúscula" "hablo Inglés → hablo inglés";
    MAYUSCULA "mayuscula" Puntuacion true "Mayúscula al empezar la frase" "Llegó. luego → Llegó. Luego";
    MAYUSCULA_SOBRA "mayuscula-sobra" Puntuacion true "Mayúsculas que sobran en mitad de frase" "hoy hay Comida casera → hoy hay comida casera";
    MESES "meses" Puntuacion true "Meses y días en minúscula" "15 de Enero → 15 de enero";
    DOBLE_ESPACIO "doble-espacio" Puntuacion false "Dos espacios seguidos" "la  casa → la casa";
    PATRON_TILDE "patron-tilde" Tildes true "Más tildes que dependen de la frase" "si estas enfermo → si estás enfermo";
    PATRON_CONFUSION "patron-confusion" Confusiones true "Más palabras y expresiones que se confunden" "se ha rompido → se ha roto";
    PATRON_ORTOGRAFIA "patron-ortografia" Ortografia true "Más palabras mal escritas" "un dato metereológico → un dato meteorológico";
    PATRON_GRAMATICA "patron-gramatica" Gramatica true "Más preposiciones y concordancias" "depende en si vienes → depende de si vienes";
    EN_ORTOGRAFIA "en-ortografia" Ingles true "Palabras mal escritas" "tomorow → tomorrow";
    EN_CONFUSIONES "en-confusiones" Ingles true "Palabras que se confunden" "She would of gone → She would have gone";
    EN_GRAMATICA "en-gramatica" Ingles true "Gramática" "She have a apple → She has an apple";
    EN_SIGNOS "en-signos" Ingles true "Mayúsculas, signos y espacios" "What do you mean= ? → What do you mean?";
    EN_MAYUSCULA "en-mayuscula" Ingles true "Mayúscula al empezar la frase" "It rained. they left. → It rained. They left.";
    EN_ESTILO "en-estilo" Ingles false "Consejos de estilo" "my web site → my website";
    POSESIVO "posesivo" Gramatica true "«Detrás mío» y parecidos" "detrás mío → detrás de mí";
}

pub fn regla(id: &str) -> &'static Regla {
    REGLAS.iter().find(|r| r.id == id).unwrap_or(&REGLAS[0])
}

/// Un aviso, con su lugar en el texto en unidades UTF-16.
#[derive(Clone, Debug, PartialEq)]
pub struct Aviso {
    pub ini: u32,
    pub fin: u32,
    pub regla: &'static str,
    pub mensaje: String,
    pub propuestas: Vec<String>,
    /// Lo escrito en ese lugar.
    pub escrito: String,
}
