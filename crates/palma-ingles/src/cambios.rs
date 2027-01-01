//! Los cambios que sabe proponer en inglés el revisor a fondo. Los mismos sirven para estropear frases al entrenarlo y para arreglarlas después.
use palma_core::letras::{como, mayuscula};
use palma_core::patrones::Patrones;
use std::collections::HashSet;

/// Lo que se le puede hacer a una palabra. Detrás van las palabras fijas de `FIJAS`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Cambio {
    Deja,
    Quita,
    /// Plural de un nombre o tercera persona de un verbo: «dog» → «dogs», «go» → «goes».
    ConS,
    SinS,
    Pasado,
    Participio,
    Ing,
    Base,
    Adverbio,
    Adjetivo,
    Alta,
    Baja,
    Sigla,
    /// «Johns» → «John's».
    Apostrofo,
    /// «apple's» → «apples».
    SinApostrofo,
    /// «alot» → «a lot», «everyday» → «every day».
    Parte,
    /// Otra con la que se confunde: *lose* / *loose*.
    Parecida,
    /// Está mal, pero no se sabe qué va.
    Otra,
}
pub const CAMBIOS: [Cambio; 18] = {
    use Cambio::*;
    [Deja, Quita, ConS, SinS, Pasado, Participio, Ing, Base, Adverbio, Adjetivo, Alta, Baja, Sigla, Apostrofo, SinApostrofo, Parte, Parecida, Otra]
};

/// Palabras que se ponen tal cual en lugar de lo escrito.
pub const FIJAS: [&str; 113] = [
    "the", "a", "an", "in", "on", "at", "to", "for", "of", "from", "with", "by", "about", "into", "as", "than", "then", "their", "there", "they're", "its", "it's", "your", "you're", "whose", "who's", "too", "two", "is", "are", "was", "were", "be", "been", "being", "am", "have", "has", "had", "having", "do", "does", "did", "done", "this", "that", "these", "those", "much", "many", "few", "little", "fewer", "less", "who", "which", "what", "he", "him", "she", "her", "they", "them", "we", "us", "I", "me", "my",
    "his", "our", "it", "and", "but", "or", "so", "if", "some", "any", "no", "not", "will", "would", "can", "could", "other", "another", "others", "where", "when", "while", "because", "since", "during", "between", "through", "over", "after", "before", "very", "every", "each", "all", "until", "off", "up", "out", "how", "why", "more", "most", "well", "good", "we're",
];
/// Lo que puede faltar delante de una palabra. La 0 es nada; la 1, que va unida a la anterior.
pub const FALTAN: [&str; 30] = ["", "+", "the", "a", "an", "to", "of", "in", "on", "at", "for", "with", "by", "from", "is", "are", "was", "were", "be", "been", "have", "has", "had", "do", "did", "it", "as", "about", "than", "who"];

pub const ETIQUETAS: usize = CAMBIOS.len() + FIJAS.len();

/// De un verbo cuyo pasado es también otro verbo, el que casi siempre se quiere decir.
pub(crate) const LEMAS: &[(&str, &str)] = &[("found", "find"), ("left", "leave"), ("felt", "feel"), ("fell", "fall"), ("saw", "see"), ("lay", "lie"), ("wound", "wind"), ("ground", "grind"), ("bore", "bear"), ("thought", "think"), ("rose", "rise"), ("lives", "live"), ("leaves", "leave"), ("does", "do"), ("being", "be"), ("putting", "put"), ("sung", "sing"), ("bound", "bind"), ("shot", "shoot"), ("stove", "stave")];

/// Nombres de grupo: en inglés británico pueden llevar el verbo en plural. Con «data» valen los dos.
pub const COLECTIVOS: &str = "team teams government governments police staff family families committee committees company companies council councils crew audience band class club couple crowd data majority minority group groups party parties public board press army navy army parliament commission cabinet opposition management union firm bank department ministry agency media jury enemy squad side generation community population youth pair number lot rest half percent per cent none faculty university school association authority authorities england scotland wales ireland britain arsenal chelsea liverpool manchester united city people folk cattle politics economics statistics series species headquarters means variety range";

fn es_nombre(e: &str) -> bool {
    e == "NN" || e.starts_with("NN:")
}

/// Las formas de la palabra (en minúsculas) después del cambio, la más probable primero.
pub fn aplica(d: &Patrones, c: Cambio, w: &str) -> Vec<String> {
    let mut l = d.lee_palabra(w);
    if let Some(x) = LEMAS.iter().find(|x| x.0 == w) {
        l.sort_by_key(|y| y.0 != x.1);
    }
    let mut o: Vec<String> = vec![];
    let mut pon = |de: &dyn Fn(&str) -> bool, a: &str| {
        for (lema, e) in &l {
            if de(e) {
                for x in d.forma(lema, a) {
                    if x != w && !o.contains(&x) {
                        o.push(x);
                    }
                }
            }
        }
    };
    match c {
        Cambio::ConS => {
            pon(&es_nombre, "NNS");
            pon(&|e| matches!(e, "VB" | "VBP"), "VBZ");
        }
        Cambio::SinS => {
            for a in ["NN", "NN:UN"] {
                pon(&|e| e == "NNS", a);
            }
            pon(&|e| e == "VBZ", "VB");
        }
        Cambio::Pasado => pon(&|e| e.starts_with("VB") && e != "VBD", "VBD"),
        Cambio::Participio => pon(&|e| e.starts_with("VB") && e != "VBN", "VBN"),
        Cambio::Ing => pon(&|e| e.starts_with("VB") && e != "VBG", "VBG"),
        Cambio::Base => pon(&|e| matches!(e, "VBD" | "VBN" | "VBG"), "VB"),
        Cambio::Adverbio if l.iter().any(|x| x.1 == "JJ") => {
            let r = |a: &str, b: &str| w.strip_suffix(a).map(|r| format!("{r}{b}"));
            o = [r("y", "ily"), r("le", "ly"), r("ic", "ically"), Some(format!("{w}ly")), r("ll", "lly")].into_iter().flatten().filter(|x| d.lee_palabra(x).iter().any(|x| x.1 == "RB")).take(1).collect();
        }
        Cambio::Adjetivo if l.iter().any(|x| x.1 == "RB") && w.ends_with("ly") => {
            let r = |a: &str, b: &str| w.strip_suffix(a).map(|r| format!("{r}{b}"));
            o = [r("ily", "y"), r("ically", "ic"), r("ly", ""), r("ly", "le"), r("ly", "l")].into_iter().flatten().filter(|x| x.len() > 2 && d.lee_palabra(x).iter().any(|x| x.1 == "JJ")).take(1).collect();
        }
        Cambio::Apostrofo => {
            if let Some(r) = w.strip_suffix('s').filter(|r| r.len() > 1 && !r.ends_with(['\'', 's'])) {
                o = vec![format!("{r}'s")];
                if d.lee_palabra(w).iter().any(|x| x.1 == "NNS") {
                    // «My parents house»: de varios, el apóstrofo va detrás. «Women's», «people's», no.
                    o.push(format!("{w}'"));
                }
            }
        }
        Cambio::SinApostrofo => {
            if let Some(r) = w.strip_suffix("'s").filter(|r| !r.is_empty()) {
                o = aplica(d, Cambio::ConS, r);
                if o.is_empty() {
                    o.push(format!("{r}s"));
                }
            }
        }
        _ => {}
    }
    o
}

/// Las palabras con las que se confunde.
pub fn grupo(w: &str) -> Vec<&'static str> {
    let mut o: Vec<&str> = vec![];
    for l in include_str!("confusiones.txt").lines() {
        if l.split(' ').any(|x| x == w) {
            for x in l.split(' ') {
                if x != w && !o.contains(&x) {
                    o.push(x);
                }
            }
        }
    }
    o
}

/// Las dos palabras que hay dentro de una, si las dos son muy corrientes.
pub fn parte(w: &str, corrientes: &HashSet<&str>) -> Option<String> {
    (1..w.len()).filter(|i| w.is_char_boundary(*i)).filter_map(|i| {
        let (a, b) = w.split_at(i);
        let vale = |x: &str| corrientes.contains(x) && (x.len() > 2 || matches!(x, "a" | "in" | "on" | "up" | "to" | "no" | "of" | "it" | "be" | "is" | "as" | "at"));
        (vale(a) && vale(b)).then(|| format!("{a} {b}"))
    }).max_by_key(|x| x.find(' ').map(|i| i.min(x.len() - i)))
}

/// Qué etiqueta lleva de lo escrito a lo bueno.
pub fn etiqueta(d: &Patrones, corrientes: &HashSet<&str>, mal: &str, bien: &str) -> usize {
    if mal == bien {
        return 0;
    }
    let (m, b) = (mal.to_lowercase(), bien.to_lowercase());
    if m == b {
        let sigla = bien.chars().filter(|c| c.is_uppercase()).count() > 1 || bien.starts_with(char::is_lowercase) && bien.chars().any(char::is_uppercase);
        return if bien == b { Cambio::Baja } else if sigla { Cambio::Sigla } else { Cambio::Alta } as usize;
    }
    if let Some(i) = FIJAS.iter().position(|f| *f == b || *f == "I" && b == "i") {
        return CAMBIOS.len() + i;
    }
    if let Some((x, y)) = b.split_once(' ') && parte(&m, corrientes).is_some_and(|p| p.split_once(' ') == Some((x, y))) {
        return Cambio::Parte as usize;
    }
    use Cambio::*;
    for c in [Apostrofo, SinApostrofo, ConS, SinS, Pasado, Participio, Ing, Base, Adverbio, Adjetivo] {
        if aplica(d, c, &m).iter().take(3).any(|x| *x == b) {
            return c as usize;
        }
    }
    if grupo(&m).contains(&b.as_str()) { Parecida as usize } else { Otra as usize }
}

/// Pone a `nueva` las mayúsculas que le tocan.
pub fn viste(c: usize, escrita: &str, nueva: &str) -> String {
    if c == Cambio::Alta as usize { mayuscula(nueva) } else if nueva == "I" || nueva.starts_with("I'") { nueva.into() } else if escrita.chars().count() == 1 && escrita == "I" { nueva.into() } else { como(escrita, nueva) }
}
