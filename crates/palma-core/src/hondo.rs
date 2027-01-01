//! La revisión a fondo con el modelo pequeño. El modelo corre aparte: aquí se le preparan las frases y se entiende lo que contesta.
use crate::avisos::*;
use crate::cambios::{CAMBIOS, Cambio, FALTAN, FIJAS, aplica, grupo, viste};
use crate::letras::{empieza_mayuscula, mayuscula, sin_tilde};
use crate::lexico::{Lexico, Origen};

/// Números por palabra en la respuesta del modelo: el cambio y cuánto, el segundo y cuánto, lo que falta delante y cuánto.
pub const POR_PALABRA: usize = 6;

/// Una frase que espera al modelo.
#[derive(Clone, Debug, Default)]
pub struct Frase {
    /// Lo que se le enseña: con lo que Palma ya sabe corregir, corregido.
    pub palabras: Vec<String>,
    /// Lo que está escrito.
    pub escrito: Vec<String>,
    /// Dónde está, en unidades UTF-16.
    pub sitios: Vec<(u32, u32)>,
    /// De qué palabras se puede decir algo.
    pub mira: Vec<bool>,
    /// Si entre la palabra de antes y esta no hay más que un espacio: solo entonces se pueden cambiar las dos de una vez.
    pub junto: Vec<bool>,
    /// Si es parte de un nombre conocido: «Juego de tronos».
    pub nombre: Vec<bool>,
}

impl Frase {
    /// Pone lo que Palma ya sabe que va: así el modelo lee la frase sin esas faltas, y de esas palabras no dice nada.
    pub fn arregla(&mut self, avisos: &[(Aviso, bool)]) {
        for i in 0..self.palabras.len() {
            for (a, dudoso) in avisos {
                let (ini, fin) = self.sitios[i];
                if ini < a.fin && a.ini < fin {
                    self.mira[i] = false;
                    if !dudoso && (ini, fin) == (a.ini, a.fin) && let Some(p) = a.propuestas.first().filter(|p| p.chars().all(char::is_alphabetic)) {
                        self.palabras[i] = p.clone();
                    }
                }
            }
        }
    }
}

/// Lo seguro que tiene que estar el modelo para decirlo. Por debajo, se equivoca más de lo que acierta.
const SEGURO: f32 = 0.6;

struct Idea {
    de: usize,
    a: usize,
    regla: &'static str,
    mensaje: String,
    propuestas: Vec<String>,
    p: f32,
}

fn parece(w: &str) -> String {
    format!("Por la frase, aquí parece que va «{w}».")
}

/// Lo que dice el modelo de una frase. `cerca`: palabras que existen y se parecen a otra.
pub fn avisos(lx: &Lexico, f: &Frase, r: &[f32], cerca: impl Fn(&str) -> Vec<String>) -> Vec<(Aviso, f32)> {
    let n = f.palabras.len();
    if r.len() != n * POR_PALABRA {
        return vec![];
    }
    let palabra = |i: usize| f.palabras.get(i).is_some_and(|w| w.starts_with(char::is_alphabetic));
    let mut ideas: Vec<Idea> = vec![];
    for i in (0..n).filter(|i| f.mira[*i]) {
        let x = &r[i * POR_PALABRA..][..POR_PALABRA];
        let (c, p, falta, pf) = (x[0] as usize, x[1], x[4] as usize, x[5]);
        let w = f.palabras[i].as_str();
        let b = w.to_lowercase();
        // «No sabes lo amigos que son»: ese «lo» está bien.
        if b == "lo" && f.palabras.get(i + 1).is_some_and(|x| x.ends_with('s')) && let Some(q) = (i + 2..n.min(i + 7)).find(|q| f.palabras[*q] == "que") && f.palabras[q + 1..n.min(q + 4)].iter().any(|x| matches!(x.as_str(), "son" | "sois" | "somos" | "eran" | "éramos" | "fueron" | "sean" | "están" | "estaban" | "estamos" | "estáis" | "parecen" | "parecían" | "iban" | "van" | "quedan" | "quedaron" | "resultan" | "se")) {
            continue;
        }
        let uno = |l: Vec<String>| l.into_iter().filter(|q| *q != w).collect::<Vec<_>>();
        let mut pon = |de: usize, a: usize, regla: &'static str, mensaje: String, propuestas: Vec<String>, p: f32| {
            if !propuestas.is_empty() {
                ideas.push(Idea { de, a, regla, mensaje, propuestas, p });
            }
        };
        // «Leeento»: las letras alargadas son queriendo.
        let alargada = b.chars().zip(b.chars().skip(1)).zip(b.chars().skip(2)).any(|((x, y), z)| x == y && y == z);
        if p >= SEGURO && palabra(i) && !alargada {
            match CAMBIOS.get(c) {
                Some(Cambio::Deja) => {}
                Some(Cambio::Quita) => {
                    // Se señala con la de al lado, que es la que se queda.
                    let sube = |q: &str| if empieza_mayuscula(w) { mayuscula(q) } else { q.to_string() };
                    if palabra(i + 1) && f.mira[i + 1] && f.junto[i + 1] {
                        pon(i, i + 1, FALTA_O_SOBRA, format!("Parece que sobra «{w}»."), vec![sube(&f.palabras[i + 1])], p);
                    } else if i > 0 && palabra(i - 1) && f.mira[i - 1] && f.junto[i] {
                        pon(i - 1, i, FALTA_O_SOBRA, format!("Parece que sobra «{w}»."), vec![f.palabras[i - 1].clone()], p);
                    }
                }
                Some(Cambio::Tilde | Cambio::AltaTilde) => {
                    let mut l = grupo(lx, &b, true);
                    l.sort_by_key(|q| std::cmp::Reverse(lx.busca(q).map_or(0, |e| e.frec)));
                    // «Cardiaco» y «cardíaco»: si dicen lo mismo, valen las dos.
                    let clase = lx.clase(&b).map(|c| &c.nombre);
                    l.retain(|q| clase.is_none() || lx.clase(q).map(|c| &c.nombre) != clase);
                    let l = uno(l.iter().map(|q| viste(c, w, q)).collect());
                    // «Una cara tan seria».
                    let grado = i > 0 && matches!(f.palabras[i - 1].as_str(), "tan" | "muy" | "más") && lx.clase(&b).is_some_and(|c| c.tiene("A"));
                    if let Some(q) = l.first().filter(|_| !grado) {
                        pon(i, i, TILDE_CONTEXTO, parece(q), l.clone(), p);
                    }
                }
                Some(Cambio::Alta) if !empieza_mayuscula(w) && !f.palabras[..i].iter().any(|x| x.contains(char::is_alphanumeric)) => pon(i, i, MAYUSCULA, "La frase empieza con mayúscula.".into(), vec![mayuscula(w)], p),
                // Un nombre propio, si no sale de una palabra desconocida, sale de un nombre o un adjetivo: «Así» o «Habían» no lo son.
                Some(Cambio::Alta) if !empieza_mayuscula(w) && (lx.busca(&b).is_none_or(|e| !matches!(e.origen, Origen::Diccionario)) || lx.clase(&b).is_some_and(|c| c.tiene("N") || c.tiene("A")) && !FALTAN.contains(&b.as_str()) && !FIJAS.contains(&b.as_str())) => pon(i, i, NOMBRE, "Los nombres propios se escriben con mayúscula.".into(), vec![mayuscula(w)], p),
                // «Juego de tronos», «Casa con dos puertas»: en medio de la frase, así empieza un título.
                Some(Cambio::Baja) if b != w && !f.nombre[i] && !f.palabras.get(i + 1).is_some_and(|x| matches!(x.as_str(), "de" | "del" | "con" | "sin" | "en" | "y" | "para" | "al")) => pon(i, i, MAYUSCULA_SOBRA, "Aquí parece que va en minúscula.".into(), vec![b.clone()], p),
                Some(k @ (Cambio::Plural | Cambio::Singular | Cambio::Femenino | Cambio::Masculino | Cambio::Verbo3P | Cambio::Verbo3S)) => {
                    if let Some(q) = aplica(lx, *k, &b) {
                        let q = viste(c, w, &q);
                        pon(i, i, CONCORDANCIA, parece(&q), vec![q], p);
                    }
                }
                Some(Cambio::Parecida) => {
                    let l = uno(grupo(lx, &b, false).iter().map(|q| viste(c, w, q)).collect());
                    if let Some(q) = l.first() {
                        pon(i, i, PARECIDA, format!("Suenan igual, pero por la frase aquí parece que va «{q}»."), l.clone(), p);
                    }
                }
                Some(Cambio::Otra) => {
                    let l = uno(cerca(&b).iter().map(|q| viste(c, w, q)).collect());
                    pon(i, i, PARECIDA, format!("«{w}» existe, pero no encaja en esta frase."), l.into_iter().take(4).collect(), p);
                }
                Some(_) => {}
                None => {
                    // «No supo qué decir».
                    let decir = b == "qué" && f.palabras.get(i + 1).is_some_and(|x| lx.clase(&x.to_lowercase()).is_some_and(|c| c.tiene("VINF")) || x.ends_with("rnos") || x.ends_with("rme") || x.ends_with("rle"));
                    if let Some(q) = FIJAS.get(c - CAMBIOS.len()).filter(|_| !decir) {
                        let q = viste(0, w, q);
                        // «que» y «qué» se tratan como las demás tildes.
                        let regla = if sin_tilde(&q.to_lowercase()) == sin_tilde(&b) { TILDE_CONTEXTO } else { PARECIDA };
                        pon(i, i, regla, parece(&q), uno(vec![q.clone()]), p);
                    }
                }
            }
        }
        if falta > 0 && pf >= SEGURO && let Some(q) = FALTAN.get(falta) {
            // Al empezar la frase, la mayúscula pasa a la palabra que se añade, salvo que la otra sea un nombre.
            let primera = empieza_mayuscula(w) && !f.palabras[..i].iter().any(|x| x.contains(char::is_alphanumeric));
            let sigue = |q: &str| if primera { format!("{} {}", mayuscula(q), if f.nombre[i] || lx.busca(&b).is_none_or(|e| e.origen == Origen::Nombre) { w } else { &b }) } else { format!("{q} {w}") };
            match *q {
                "+" => {
                    if i > 0 && palabra(i - 1) && f.mira[i - 1] && f.junto[i] && let junta = format!("{}{b}", f.palabras[i - 1]) && lx.busca(&junta.to_lowercase()).is_some_and(|e| e.origen != Origen::Vista) {
                        pon(i - 1, i, PEGADAS, "Parece que es una sola palabra.".into(), vec![junta], pf);
                    }
                }
                "¿" | "¡" => pon(i, i, APERTURA, format!("Falta el signo de apertura «{q}»."), vec![format!("{q}{w}")], pf),
                q => pon(i, i, FALTA_O_SOBRA, format!("Parece que falta «{q}»."), vec![sigue(q)], pf),
            }
        }
    }
    // Donde chocan dos, la que más segura está.
    ideas.sort_by(|a, b| b.p.total_cmp(&a.p));
    let mut o: Vec<(Aviso, f32)> = vec![];
    for x in ideas {
        let (ini, fin) = (f.sitios[x.de].0, f.sitios[x.a].1);
        if !o.iter().any(|a| ini < a.0.fin && a.0.ini < fin) {
            let escrito = f.escrito[x.de..=x.a].join(" ");
            o.push((Aviso { ini, fin, regla: x.regla, mensaje: x.mensaje, propuestas: x.propuestas, escrito }, x.p));
        }
    }
    o.sort_by_key(|a| a.0.ini);
    o
}
