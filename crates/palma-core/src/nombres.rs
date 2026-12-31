//! Mayúsculas en mitad de frase: los nombres propios que se escriben sin ella («juego de tronos», «iphone») y las palabras
//! corrientes que la llevan sin motivo («me gusta la Comida»). Las dos tablas salen de contar cómo se escribe cada palabra en Wikipedia.
use crate::avisos::{MAYUSCULA_SOBRA, NOMBRE};
use crate::letras::{empieza_mayuscula, es_sigla, sin_tilde};
use crate::reglas::Hallazgo;
use crate::texto::{Ficha, Tipo};
use fst::Set;
use std::collections::HashMap;

/// El nombre más largo de la tabla, en palabras.
const LARGO: usize = 5;

/// Países que en minúscula y con artículo son otra cosa.
const PAISES: [(&str, &str); 2] = [("ecuador", "Ecuador"), ("chile", "Chile")];

/// Detrás de estas palabras, una mayúscula suele abrir un título: «la novela Los enemigos».
const FECHAS: [&str; 20] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "setiembre", "octubre", "noviembre", "diciembre", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];
const OBRA: [&str; 40] = ["obra", "libro", "novela", "pelicula", "programa", "serie", "revista", "tragedia", "drama", "comedia", "verso", "cuento", "cancion", "disco", "album", "single", "sencillo", "titulo", "titulado", "titulada", "titulos", "poema", "ensayo", "articulo", "episodio", "capitulo", "videojuego", "juego", "proyecto", "documental", "tema", "exposicion", "campaña", "coleccion", "columna", "diario", "periodico", "llamado", "llamada", "trabajo"];

pub struct Nombres {
    /// De la forma en minúsculas y sin tildes a la buena.
    formas: HashMap<String, String>,
    /// Palabras corrientes que en mitad de frase casi nunca llevan mayúscula.
    bajas: Set<Vec<u8>>,
}

fn llano(w: &str) -> String {
    sin_tilde(&w.to_lowercase())
}

impl Nombres {
    /// `formas`: un nombre por línea, bien escrito.
    pub fn nuevo(formas: &str, bajas: Vec<u8>) -> Result<Self, String> {
        Ok(Nombres { formas: formas.lines().filter(|l| !l.is_empty()).map(|l| (llano(l), l.to_string())).collect(), bajas: Set::new(bajas).map_err(|e| e.to_string())? })
    }

    /// Mira una frase. `propias`: si la persona ha dado por buena esa forma.
    pub fn frase(&self, fondo: bool, lx: &crate::lexico::Lexico, f: &[Ficha], muda: &[bool], propias: impl Fn(&str) -> bool, o: &mut Vec<Hallazgo>) {
        let b: Vec<String> = f.iter().map(|x| if x.palabra() { llano(&x.txt) } else { String::new() }).collect();
        let suelta = |i: usize| f[i].palabra() && f[i].tipo != Tipo::Intocable && !b[i].is_empty();
        // Pegada a un signo de dirección, de etiqueta o de archivo no es una palabra de la frase.
        let pegada = |i: usize| i > 0 && !f[i].sep && matches!(f[i - 1].txt.as_str(), "@" | "#" | "/" | "\\" | "." | "_" | "-" | "&" | "=" | ":") || f.get(i + 1).is_some_and(|x| !x.sep && matches!(x.txt.as_str(), "/" | "\\" | "_" | "@" | "=" | "&") || !x.sep && x.es(".") && f.get(i + 2).is_some_and(|y| !y.sep && y.palabra()));
        let mut i = 0;
        while i < f.len() {
            let mut salto = 1;
            if suelta(i) && !pegada(i) {
                let mut s = String::new();
                let mut mejor = None;
                for j in i..f.len().min(i + LARGO) {
                    if !suelta(j) || pegada(j) || j > i && !f[j].sep {
                        break;
                    }
                    if j > i {
                        s.push(' ');
                    }
                    s.push_str(&b[j]);
                    if let Some(w) = self.formas.get(&s) {
                        mejor = Some((j, w));
                    }
                }
                // «El ecuador» es una línea y «el chile», un pimiento; «soy de Ecuador» y «en Chile» son países.
                if mejor.is_none() && let Some(p) = PAISES.iter().find(|p| p.0 == b[i]) && i > 0 && matches!(b[i - 1].as_str(), "de" | "en" | "a" | "desde" | "para" | "hacia" | "hasta" | "por") && (p.0 != "chile" || matches!(b[i - 1].as_str(), "en" | "desde" | "hacia" | "hasta") || i > 1 && matches!(b[i - 2].as_str(), "soy" | "eres" | "es" | "somos" | "son" | "vengo" | "viene" | "norte" | "sur" | "presidente" | "gobierno" | "universidad")) {
                    self.nombre(&f[i..=i], &muda[i..=i], p.1, &propias, o);
                }
                if let Some((j, bien)) = mejor {
                    salto = j + 1 - i;
                    self.nombre(&f[i..=j], &muda[i..=j], bien, &propias, o);
                }
            }
            i += salto;
        }
        self.sobran(fondo, lx, f, muda, o);
    }

    /// Qué palabras son de un nombre de la tabla que empieza, como debe, con mayúscula.
    pub fn conocidos(&self, f: &[Ficha]) -> Vec<bool> {
        let b: Vec<String> = f.iter().map(|x| llano(&x.txt)).collect();
        let mut o = vec![false; f.len()];
        for i in 0..f.len() {
            for j in (i..f.len().min(i + LARGO)).rev() {
                if self.formas.get(&b[i..=j].join(" ")).is_some_and(|w| empieza_mayuscula(w) && empieza_mayuscula(&f[i].txt)) {
                    o[i..=j].fill(true);
                    break;
                }
            }
        }
        o
    }

    /// Un nombre de la tabla. Solo se dice algo si alguna palabra ha perdido la mayúscula; escrito todo en mayúsculas, vale.
    fn nombre(&self, f: &[Ficha], muda: &[bool], bien: &str, propias: &impl Fn(&str) -> bool, o: &mut Vec<Hallazgo>) {
        let w: Vec<&str> = bien.split(' ').collect();
        if w.len() != f.len() || f.iter().any(|x| propias(&x.txt.to_lowercase())) || muda.iter().all(|m| *m) {
            return;
        }
        let falta = f.iter().zip(&w).any(|(x, w)| x.txt.chars().all(|c| !c.is_uppercase()) && w.chars().any(char::is_uppercase));
        // «La universidad de Lieja», «la marca España»: el nombre genérico de delante puede ir con minúscula.
        let solo_generico = w.len() > 1 && f[1..].iter().zip(&w[1..]).all(|(x, w)| empieza_mayuscula(&x.txt) == w.starts_with(char::is_uppercase)) && f[1..].iter().any(|x| empieza_mayuscula(&x.txt)) && self.bajas.contains(w[0].to_lowercase());
        let solo_nexo = f.iter().zip(&w).all(|(x, w)| empieza_mayuscula(&x.txt) || !w.starts_with(char::is_uppercase) || matches!(x.txt.as_str(), "de" | "del" | "la" | "el" | "los" | "las" | "van" | "von" | "y"));
        let grita = f.iter().any(|x| es_sigla(&x.txt)) && w.iter().zip(f).any(|(w, x)| es_sigla(&x.txt) && !es_sigla(w));
        if !falta || grita || solo_generico || solo_nexo {
            return;
        }
        let mensaje = if w.len() == 1 && es_sigla(bien) { "Las siglas se escriben con mayúsculas." } else { "Los nombres propios se escriben con mayúscula." };
        o.push(Hallazgo { ini: f[0].ini, fin: f[f.len() - 1].fin, regla: NOMBRE, mensaje: mensaje.into(), propuestas: vec![bien.into()] });
    }

    /// «Hola a Todos», «me gusta la Comida». Un rótulo, una cita o un nombre que no conocemos no se tocan.
    fn sobran(&self, fondo: bool, lx: &crate::lexico::Lexico, f: &[Ficha], muda: &[bool], o: &mut Vec<Hallazgo>) {
        let palabras = f.iter().filter(|x| x.palabra()).count();
        let altas = f.iter().filter(|x| x.palabra() && empieza_mayuscula(&x.txt)).count();
        let alta = |i: usize| f.get(i).is_some_and(|x| x.palabra() && empieza_mayuscula(&x.txt));
        // Las que van seguidas son un nombre («Metal Gear Solid»); muchas sueltas son un rótulo.
        let sueltas = (1..f.len()).filter(|i| alta(*i) && !alta(i - 1) && !alta(i + 1)).count();
        if palabras < 4 || altas * 2 > palabras || sueltas * 3 > palabras + 1 {
            return;
        }
        let baja = |i: usize| f.get(i).is_some_and(|x| x.palabra() && x.sep && !empieza_mayuscula(&x.txt));
        for i in 1..f.len() {
            let x = &f[i];
            if !x.palabra() || muda[i] || !x.sep || !empieza_mayuscula(&x.txt) || es_sigla(&x.txt) || !baja(i - 1) && !(i == 1 && f[0].palabra() && (f[0].txt.chars().count() < 4 || self.bajas.contains(f[0].txt.to_lowercase()))) && !(i > 1 && f[i - 1].es(",") && baja(i - 2)) {
                continue;
            }
            // Detrás va una palabra en minúscula o se acaba la frase; con otra mayúscula al lado es un nombre.
            let sigue = f.get(i + 1).is_none_or(|y| y.palabra() && !empieza_mayuscula(&y.txt) || y.tipo == Tipo::Signo && !matches!(y.txt.as_str(), "-" | "'" | "’" | "&" | "/" | "\"" | "»" | "”"));
            // «El Origen de las Especies»: dos mayúsculas unidas por un nexo son un título.
            let titulo = (i.saturating_sub(4)..i).chain(i + 1..f.len().min(i + 5)).any(|j| j > 0 && f[j].palabra() && empieza_mayuscula(&f[j].txt) && (j.min(i) + 1..j.max(i)).all(|k| matches!(f[k].txt.as_str(), "de" | "del" | "la" | "las" | "los" | "el" | "y" | "e" | "en" | "a" | "al" | "con" | "para" | "por")));
            let b = x.txt.to_lowercase();
            let obra = f[i.saturating_sub(4)..i].iter().any(|y| OBRA.contains(&llano(&y.txt).as_str()));
            // Un artículo con mayúscula en medio de la frase casi siempre abre un título: «Las mil y una noches».
            let articulo = matches!(b.as_str(), "los" | "las" | "una" | "unos" | "unas" | "aquel" | "aquella" | "tal");
            // «Le dieron el premio al Alemán»: con artículo, un gentilicio en singular puede ser un apodo.
            let apodo = matches!(f[i - 1].txt.to_lowercase().as_str(), "el" | "al" | "del" | "la") && lx.clase(&b).is_some_and(|c| c.tiene("N") && c.tiene("A") && c.nombre.contains('S') && !c.nombre.ends_with('P'));
            // «El Nombre», «la Creación»: con artículo delante, la mayúscula puede ser queriendo. Solo se dice al revisar a fondo.
            let querida = !fondo && !FECHAS.contains(&b.as_str()) && matches!(f[i - 1].txt.to_lowercase().as_str(), "el" | "al" | "del" | "la" | "los" | "las") && lx.clase(&b).is_some_and(|c| c.tiene("N") && !c.tiene("A"));
            if sigue && !querida && !titulo && !obra && !articulo && !apodo && b.chars().count() > 2 && x.txt.chars().skip(1).all(|c| c.is_lowercase()) && self.bajas.contains(&b) {
                o.push(Hallazgo { ini: x.ini, fin: x.fin, regla: MAYUSCULA_SOBRA, mensaje: "En mitad de la frase, una palabra corriente va con minúscula.".into(), propuestas: vec![b] });
            }
        }
    }
}
