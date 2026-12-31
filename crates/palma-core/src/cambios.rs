//! Los cambios que sabe proponer el revisor a fondo: cada uno lleva de la palabra escrita a la buena.
//! Los mismos sirven para estropear frases al entrenarlo y para arreglarlas después.
use crate::letras::{con_tilde, mayuscula, sin_tilde};
use crate::lexico::Lexico;

/// Lo que se le puede hacer a una palabra. Detrás van las palabras fijas de `FIJAS`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Cambio {
    Deja,
    Quita,
    Tilde,
    Alta,
    AltaTilde,
    Baja,
    Sigla,
    Plural,
    Singular,
    Femenino,
    Masculino,
    Verbo3P,
    Verbo3S,
    /// Otra que suena igual: *echo* / *hecho*.
    Parecida,
    /// Está mal, pero no se sabe qué va.
    Otra,
}
pub const CAMBIOS: [Cambio; 15] = [Cambio::Deja, Cambio::Quita, Cambio::Tilde, Cambio::Alta, Cambio::AltaTilde, Cambio::Baja, Cambio::Sigla, Cambio::Plural, Cambio::Singular, Cambio::Femenino, Cambio::Masculino, Cambio::Verbo3P, Cambio::Verbo3S, Cambio::Parecida, Cambio::Otra];

/// Palabras que se ponen tal cual en lugar de lo escrito.
pub const FIJAS: [&str; 78] = [
    "que", "qué", "de", "del", "a", "al", "en", "el", "la", "los", "las", "lo", "un", "una", "unos", "unas", "le", "les", "se", "me", "te", "nos", "por", "para", "con", "sin", "y", "e", "o", "u", "es", "son", "está", "están", "ha", "han", "he", "has", "hay", "ahí", "haz", "haber", "a ver", "si", "si no", "sino", "no", "pero", "más", "mi", "tu", "su", "sus", "este", "esta", "esto", "eso", "porque", "por qué", "por que", "porqué", "como", "cuando", "muy", "mucho", "también",
    "tan", "bien", "haya", "va", "aparte", "a parte", "sobre todo", "demás", "de más", "era", "ser", "ya",
];
/// Lo que puede faltar delante de una palabra. La 0 es nada; la 1, que va unida a la anterior.
pub const FALTAN: [&str; 24] = ["", "+", "¿", "¡", "a", "de", "que", "en", "el", "la", "los", "las", "un", "una", "lo", "se", "me", "te", "le", "por", "con", "para", "al", "del"];

/// Cuántas etiquetas de palabra hay en total.
pub const ETIQUETAS: usize = CAMBIOS.len() + FIJAS.len();

fn vale(lx: &Lexico, de: &str, a: &str, si: impl Fn(&str, &str) -> bool) -> bool {
    a != de && lx.clase(de).zip(lx.clase(a)).is_some_and(|(x, y)| x.nombre.split('/').any(|p| y.nombre.split('/').any(|q| si(p, q))))
}

/// Partes de un nombre, un adjetivo, un artículo o un participio: lo que no cambia, el género y el número.
fn nominal(p: &str) -> Option<(&str, char, char)> {
    if !(p.starts_with('N') || p.starts_with('A') && p != "ADV" && p != "ADP" || p.starts_with("DET") || p.starts_with("PInd") || p.starts_with("PDem") || p.starts_with("VPTC")) || p == "NUM" {
        return None;
    }
    let mut c = p.chars().rev();
    let (n, g) = (c.next()?, c.next()?);
    matches!(n, 'S' | 'P').then(|| (&p[..p.len() - 2], g, n))
}

fn numero(lx: &Lexico, w: &str, a: char, l: Vec<String>) -> Option<String> {
    l.into_iter().find(|c| vale(lx, w, c, |p, q| nominal(p).zip(nominal(q)).is_some_and(|(x, y)| x.0 == y.0 && x.2 != a && y.2 == a && (x.1 == y.1 || x.1 == 'C' || y.1 == 'C'))))
}
fn genero(lx: &Lexico, w: &str, a: char, l: Vec<String>) -> Option<String> {
    l.into_iter().find(|c| vale(lx, w, c, |p, q| nominal(p).zip(nominal(q)).is_some_and(|(x, y)| x.0 == y.0 && x.2 == y.2 && x.1 != a && y.1 == a && x.0 != "N")))
}
fn verbo(lx: &Lexico, w: &str, a: &str, l: Vec<String>) -> Option<String> {
    let de = if a == "3P" { "3S" } else { "3P" };
    l.into_iter().find(|c| vale(lx, w, c, |p, q| p.starts_with('V') && p.ends_with(de) && q.ends_with(a) && (p[..p.len() - 2] == q[..q.len() - 2])))
}
/// La palabra y sus variantes de tilde.
fn tildes(w: String) -> Vec<String> {
    let k = sin_tilde(&w);
    let mut o = vec![w.clone(), k.clone()];
    o.extend(con_tilde(&k));
    o.dedup();
    o
}
fn quita<'a>(w: &'a str, f: &str) -> Option<&'a str> {
    w.strip_suffix(f).filter(|r| !r.is_empty())
}

/// La palabra que resulta del cambio, en minúsculas. `None` si no tiene.
pub fn aplica(lx: &Lexico, c: Cambio, w: &str) -> Option<String> {
    let k = sin_tilde(w);
    match c {
        Cambio::Plural => {
            let mut l = vec![format!("{w}s")];
            if let Some(r) = quita(&k, "z") {
                l.extend(tildes(format!("{r}ces")));
            }
            l.extend(tildes(format!("{k}es")));
            numero(lx, w, 'P', l)
        }
        Cambio::Singular => {
            let mut l = vec![];
            if let Some(r) = quita(w, "s") {
                l.push(r.to_string());
            }
            if let Some(r) = quita(&k, "ces") {
                l.extend(tildes(format!("{r}z")));
            }
            if let Some(r) = quita(&k, "es") {
                l.extend(tildes(r.to_string()));
            }
            numero(lx, w, 'S', l)
        }
        Cambio::Femenino | Cambio::Masculino => {
            let fem = c == Cambio::Femenino;
            let (x, y) = if fem { ("o", "a") } else { ("a", "o") };
            let mut l = vec![];
            for s in ["", "s"] {
                if let Some(r) = quita(w, &format!("{x}{s}")) {
                    l.push(format!("{r}{y}{s}"));
                }
            }
            if fem {
                l.push(format!("{k}a"));
                if let Some(r) = quita(&k, "es") {
                    l.push(format!("{r}as"));
                }
                if k == "un" { l.push("una".into()) } else if k == "el" { l.push("la".into()) } else if k == "este" || k == "ese" { l.push(format!("{}a", &k[..k.len() - 1])) }
            } else {
                if let Some(r) = quita(&k, "as") {
                    l.push(format!("{r}es"));
                }
                if let Some(r) = quita(&k, "a") {
                    l.extend(tildes(r.to_string()));
                    l.push(format!("{r}e"));
                }
            }
            genero(lx, w, if fem { 'F' } else { 'M' }, l)
        }
        Cambio::Verbo3P => {
            let mut l = vec![format!("{w}n")];
            if let Some(r) = quita(w, "ió") {
                l.push(format!("{r}ieron"));
            }
            if let Some(r) = quita(w, "yó") {
                l.push(format!("{r}yeron"));
            }
            if let Some(r) = quita(w, "ó") {
                l.extend([format!("{r}aron"), format!("{r}eron")]);
            }
            if let Some(r) = quita(w, "o") {
                l.extend([format!("{r}ieron"), format!("{r}eron")]);
            }
            l.extend([w.replace("hizo", "hicieron"), format!("{w}ron")]);
            verbo(lx, w, "3P", l)
        }
        Cambio::Verbo3S => {
            let mut l = vec![];
            for (a, b) in [("n", ""), ("ieron", "ió"), ("yeron", "yó"), ("aron", "ó"), ("eron", "ó"), ("ieron", "o"), ("eron", "o"), ("ron", ""), ("hicieron", "hizo")] {
                if let Some(r) = if a == "hicieron" { w.strip_suffix(a) } else { quita(w, a) } {
                    l.push(format!("{r}{b}"));
                }
            }
            verbo(lx, w, "3S", l)
        }
        _ => None,
    }
}

/// Las formas de su grupo que solo cambian en la tilde, o las que suenan igual.
pub fn grupo(lx: &Lexico, w: &str, tilde: bool) -> Vec<String> {
    let k = sin_tilde(w);
    let mut l: Vec<String> = if tilde { lx.gemelas(&k) } else { lx.grupo(&k) };
    if tilde && l.len() < 2 {
        l.extend(lx.grupo(&k));
    }
    l.retain(|x| x != w && (sin_tilde(x) == k) == tilde);
    l.sort();
    l.dedup();
    l
}

/// Qué etiqueta lleva de lo escrito a lo bueno.
pub fn etiqueta(lx: &Lexico, mal: &str, bien: &str) -> usize {
    if mal == bien {
        return 0;
    }
    let (m, b) = (mal.to_lowercase(), bien.to_lowercase());
    let sigla = bien.chars().filter(|c| c.is_uppercase()).count() > 1 || bien.starts_with(char::is_lowercase) && bien.chars().any(char::is_uppercase);
    if m == b {
        return if bien == b { Cambio::Baja } else if sigla { Cambio::Sigla } else { Cambio::Alta } as usize;
    }
    let sube = bien != b && mal == m;
    if sin_tilde(&m) == sin_tilde(&b) {
        return if sube && !sigla { Cambio::AltaTilde } else if sube { Cambio::Sigla } else { Cambio::Tilde } as usize;
    }
    if let Some(i) = FIJAS.iter().position(|f| *f == b) {
        return CAMBIOS.len() + i;
    }
    for c in [Cambio::Plural, Cambio::Singular, Cambio::Femenino, Cambio::Masculino, Cambio::Verbo3P, Cambio::Verbo3S] {
        if aplica(lx, c, &m).is_some_and(|x| x == b) {
            return c as usize;
        }
    }
    if grupo(lx, &m, false).contains(&b) { Cambio::Parecida as usize } else { Cambio::Otra as usize }
}

/// Pone a `nueva` las mayúsculas que le tocan por el cambio.
pub fn viste(c: usize, escrita: &str, nueva: &str) -> String {
    if c == Cambio::Alta as usize || c == Cambio::AltaTilde as usize { mayuscula(nueva) } else { crate::letras::como(escrita, nueva) }
}
