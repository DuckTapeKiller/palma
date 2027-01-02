//! Del texto que escribe la persona a párrafos, fichas y frases.
//! La lectura de Markdown sigue la de Harper (Automattic, Apache-2.0): se apoya en pulldown-cmark y deja fuera el código,
//! las direcciones y las marcas de formato.
use pulldown_cmark::{LinkType, Event, Options, Parser, Tag, TagEnd};

/// Ocupa el lugar de algo que no se revisa: código, una fórmula, una imagen.
pub const HUECO: char = '\u{FFFC}';
/// Ocupa el lugar de algo que está en la página y no se ve ni se lee: un ancla vacía, un comentario.
pub const NADA: char = '\u{FFFB}';

/// Un párrafo: sus letras y el sitio de cada una en el texto original, en unidades UTF-16, como cuenta el navegador.
/// Dónde está un párrafo: en un texto sin formato, en un párrafo de Markdown o en un título, una lista, una tabla o un verso.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sitio {
    #[default]
    Llano,
    Prosa,
    Suelto,
}

#[derive(Clone, Debug, Default)]
pub struct Parrafo {
    pub sitio_en: Sitio,
    pub letras: Vec<char>,
    pub sitios: Vec<u32>,
    /// Qué letras, siendo aquí un espacio, eran un salto de línea en el original.
    saltos: Vec<usize>,
    /// Los trozos en cursiva, en letras.
    cursivas: Vec<std::ops::Range<usize>>,
}

impl Parrafo {
    fn pon(&mut self, c: char, sitio: u32) {
        self.letras.push(c);
        self.sitios.push(sitio);
    }
    fn salta(&mut self, sitio: u32) {
        self.saltos.push(self.letras.len());
        self.pon(' ', sitio);
    }
    /// Inicio y fin en el original de las letras `ini..fin`.
    pub fn tramo(&self, ini: usize, fin: usize) -> (u32, u32) {
        let u = fin.max(ini + 1) - 1;
        (self.sitios[ini], self.sitios[u] + self.letras[u].len_utf16() as u32)
    }
    /// El sitio de una letra en el original; si allí era un salto de línea, con `SALTO` sumado.
    pub fn sitio(&self, i: usize) -> u32 {
        self.sitios[i] | if self.saltos.contains(&i) { crate::revisa::SALTO } else { 0 }
    }
    /// Si entre esas letras no hay en el original nada más que ellas: solo entonces se puede sustituir el tramo.
    pub fn seguido(&self, ini: usize, fin: usize) -> bool {
        !self.saltos.iter().any(|s| (ini..fin).contains(s)) && (ini + 1..fin).all(|i| self.sitios[i] == self.sitios[i - 1] + self.letras[i - 1].len_utf16() as u32)
    }
    /// Si entre esas dos letras había un salto de línea en el original.
    pub fn salto_entre(&self, a: usize, b: usize) -> bool {
        self.saltos.iter().any(|s| (a..b).contains(s))
    }
    /// El texto y dónde tiene cursivas: dos párrafos con la misma huella se revisan igual.
    pub fn huella(&self) -> String {
        let mut o: String = self.letras.iter().collect();
        o.push(match self.sitio_en { Sitio::Llano => '\u{1}', Sitio::Prosa => '\u{2}', Sitio::Suelto => '\u{3}' });
        for r in &self.cursivas {
            o += &format!("\u{1}{},{}", r.start, r.end);
        }
        o
    }
    /// Varias líneas cortas seguidas: un poema, una dirección.
    pub fn es_verso(&self) -> bool {
        self.saltos.len() > 1 && self.letras.len() / (self.saltos.len() + 1) < 60
    }
    pub fn en_cursiva(&self, i: usize) -> bool {
        self.cursivas.iter().any(|r| r.contains(&i))
    }
    fn vacio(&self) -> bool {
        self.letras.iter().all(|c| c.is_whitespace())
    }
}

/// Texto corriente: cada línea es un párrafo, salvo que siga en minúscula a otra que no acaba en punto.
pub fn parrafos_llanos(t: &str) -> Vec<Parrafo> {
    let mut o: Vec<Parrafo> = vec![];
    let mut p = Parrafo::default();
    let mut u = 0u32;
    let mut c = t.chars().peekable();
    while let Some(x) = c.next() {
        if matches!(x, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
            let sigue = c.peek().is_some_and(|y| y.is_lowercase()) && p.letras.iter().rev().find(|y| !y.is_whitespace()).is_some_and(|y| y.is_alphanumeric() || *y == ',') && p.letras.len() > 50;
            if sigue {
                p.salta(u);
            } else {
                o.push(std::mem::take(&mut p));
            }
        } else {
            p.pon(x, u);
        }
        u += x.len_utf16() as u32;
    }
    o.push(p);
    o.retain(|p| !p.vacio());
    o
}

/// Markdown: sin marcas de formato, y con un hueco donde había código, fórmulas o imágenes.
pub fn parrafos_markdown(t: &str) -> Vec<Parrafo> {
    // De la posición en bytes a la posición en UTF-16.
    let mut u16s = vec![0u32; t.len() + 1];
    let mut u = 0;
    for (i, c) in t.char_indices() {
        for x in &mut u16s[i..i + c.len_utf8()] {
            *x = u;
        }
        u += c.len_utf16() as u32;
    }
    u16s[t.len()] = u;
    let op = Options::all().difference(Options::ENABLE_SMART_PUNCTUATION);
    let mut o: Vec<Parrafo> = vec![];
    let mut p = Parrafo::default();
    let mut pila: Vec<bool> = vec![];
    let mut cursiva = 0usize;
    let mut codigo_html = 0usize;
    let corta = |p: &mut Parrafo, o: &mut Vec<Parrafo>| {
        if !p.vacio() {
            o.push(std::mem::take(p));
        } else {
            *p = Parrafo::default();
        }
    };
    // Los títulos, las listas y las tablas no piden punto; tampoco lo que va partido en líneas a propósito.
    let mut sueltos = 0usize;
    let mut partido = false;
    for (ev, r) in Parser::new_ext(t, op).into_offset_iter() {
        let de_bloque = |t: &Tag| matches!(t, Tag::Heading { .. } | Tag::List(_) | Tag::Table(_) | Tag::FootnoteDefinition(_));
        match &ev {
            Event::Start(t) if de_bloque(t) => sueltos += 1,
            Event::Start(Tag::Paragraph) => partido = false,
            Event::HardBreak => partido = true,
            Event::InlineHtml(h) if h.to_ascii_lowercase().starts_with("<br") => partido = true,
            _ => {}
        }
        p.sitio_en = if sueltos > 0 || partido { Sitio::Suelto } else { Sitio::Prosa };
        if matches!(&ev, Event::End(TagEnd::Heading(_) | TagEnd::List(_) | TagEnd::Table | TagEnd::FootnoteDefinition)) {
            sueltos = sueltos.saturating_sub(1);
        }
        let mudo = pila.iter().any(|x| *x);
        match ev {
            Event::Start(tag) => {
                // Un enlace [[Nota]] sin otro texto es el nombre de un archivo: corregirlo lo rompería.
                let nota = matches!(tag, Tag::Link { link_type: LinkType::WikiLink { has_pothole: false }, .. });
                let calla = nota || matches!(tag, Tag::CodeBlock(_) | Tag::MetadataBlock(_) | Tag::Image { .. } | Tag::HtmlBlock);
                if (nota || matches!(tag, Tag::Image { .. })) && !mudo {
                    p.pon(HUECO, u16s[r.start]);
                }
                if !matches!(tag, Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. } | Tag::Superscript | Tag::Subscript) {
                    corta(&mut p, &mut o);
                    codigo_html = 0;
                }
                if matches!(tag, Tag::Emphasis) {
                    cursiva = p.letras.len();
                }
                pila.push(calla);
            }
            Event::End(fin) => {
                pila.pop();
                if matches!(fin, TagEnd::Emphasis) {
                    p.cursivas.push(cursiva..p.letras.len());
                }
                if !matches!(fin, TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link | TagEnd::Image | TagEnd::Superscript | TagEnd::Subscript) {
                    corta(&mut p, &mut o);
                }
            }
            _ if mudo => {}
            Event::Text(_) if codigo_html == 0 => {
                for (i, c) in t[r.clone()].char_indices() {
                    p.pon(c, u16s[r.start + i]);
                }
            }
            Event::Text(_) | Event::Code(_) | Event::InlineMath(_) | Event::DisplayMath(_) | Event::FootnoteReference(_) => p.pon(HUECO, u16s[r.start]),
            Event::InlineHtml(h) | Event::Html(h) => {
                let h = h.to_ascii_lowercase();
                if ["<code", "<kbd", "<samp", "<pre"].iter().any(|x| h.starts_with(x)) {
                    codigo_html += 1;
                } else if ["</code", "</kbd", "</samp", "</pre"].iter().any(|x| h.starts_with(x)) {
                    codigo_html = codigo_html.saturating_sub(1);
                } else if h.starts_with("<br") {
                    corta(&mut p, &mut o);
                }
            }
            Event::SoftBreak => p.salta(u16s[r.start]),
            Event::HardBreak => corta(&mut p, &mut o),
            _ => {}
        }
    }
    corta(&mut p, &mut o);
    // Los comentarios de Obsidian (%% … %%) tampoco se revisan.
    for p in &mut o {
        let l = &mut p.letras;
        // «[!note] Título», al principio de una cita destacada, y «^marca», al final de un párrafo.
        if l.starts_with(&['[', '!']) && let Some(f) = l.iter().take(40).position(|c| *c == ']') {
            l[..=f].fill(' ');
        }
        let fin = l.iter().rposition(|c| !c.is_whitespace()).map_or(0, |x| x + 1);
        if let Some(a) = l[..fin].iter().rposition(|c| *c == '^' || c.is_whitespace()).filter(|a| l[*a] == '^' && a + 1 < fin && l[a + 1..fin].iter().all(|c| c.is_alphanumeric() || *c == '-')) {
            l[a..fin].fill(HUECO);
        }
        let mut dentro = false;
        let mut i = 0;
        while i < l.len() {
            if l[i] == '%' && l.get(i + 1) == Some(&'%') {
                dentro = !dentro;
                l[i] = HUECO;
                l[i + 1] = HUECO;
                i += 2;
                continue;
            }
            if dentro {
                l[i] = HUECO;
            }
            i += 1;
        }
    }
    o
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Palabra,
    Cifra,
    Signo,
    /// Dirección, correo, etiqueta, mención, código: ni se revisa ni se corrige.
    Intocable,
}

/// Una palabra, una cifra o un signo, con su lugar en el párrafo.
#[derive(Clone, Debug)]
pub struct Ficha {
    pub ini: usize,
    pub fin: usize,
    pub tipo: Tipo,
    pub txt: String,
    /// Si hay un espacio justo antes.
    pub sep: bool,
}

impl Ficha {
    pub fn es(&self, t: &str) -> bool {
        self.txt == t
    }
    pub fn palabra(&self) -> bool {
        self.tipo == Tipo::Palabra
    }
}

const DOMINIOS: [&str; 34] = ["com", "net", "org", "edu", "gov", "gob", "es", "mx", "ar", "co", "cl", "pe", "ve", "ec", "uy", "io", "ai", "app", "dev", "info", "tv", "me", "eu", "uk", "us", "fr", "de", "it", "pdf", "jpg", "png", "html", "js", "txt"];

/// Si un trozo sin espacios es una dirección, un correo, una ruta o un nombre de archivo.
fn intocable(c: &[char]) -> bool {
    let s: String = c.iter().collect();
    let b = s.to_ascii_lowercase();
    if b.contains("://") || b.starts_with("www.") || b.contains(HUECO) && c.len() > 1 && c.iter().all(|x| *x == HUECO) {
        return true;
    }
    if let Some((a, d)) = b.split_once('@') {
        return !a.is_empty() && d.contains('.') || a.is_empty() && d.chars().next().is_some_and(char::is_alphanumeric);
    }
    if b.starts_with('#') && c.len() > 1 && c[1].is_alphabetic() || b.starts_with("~/") || b.starts_with('/') && c.len() > 3 && b.matches('/').count() > 1 || b.contains('\\') || b.contains('_') && c.len() > 1 {
        return true;
    }
    // ejemplo.com, factura.pdf
    let h = b.split('/').next().unwrap_or("");
    h.rsplit_once('.').is_some_and(|(a, d)| DOMINIOS.contains(&d) && !a.is_empty() && a.chars().all(|x| x.is_ascii_alphanumeric() || matches!(x, '.' | '-')) && !(a.len() < 2 && d.len() < 3))
}

/// Lo que pudo querer decir una palabra con una cifra en medio («proble4ma»): primero sin ella; después, con cada letra de las que
/// tiene al lado en el teclado. Los códigos («mp3», «CO2», «A4») no tienen esa forma.
pub fn sin_cifra(t: &str) -> Vec<String> {
    let c: Vec<char> = t.chars().collect();
    let Some(i) = c.iter().position(char::is_ascii_digit) else { return vec![] };
    if c.len() < 6 || i == 0 || i + 1 == c.len() || !c[0].is_alphabetic() || c.iter().enumerate().skip(1).any(|(j, x)| j != i && !x.is_lowercase()) {
        return vec![];
    }
    let con = |m: &str| c[..i].iter().collect::<String>() + m + &c[i + 1..].iter().collect::<String>();
    let cerca = ["op", "qil", "qw", "we", "era", "rts", "ty", "yut", "ui", "io"][c[i] as usize - '0' as usize];
    std::iter::once(con("")).chain(cerca.chars().map(|x| con(&x.to_string()))).collect()
}

/// Trocea un párrafo como los textos con los que aprendió el modelo: palabras con guion o apóstrofo dentro, cifras, puntos suspensivos y signos sueltos.
pub fn fichas(l: &[char]) -> Vec<Ficha> {
    let mut o: Vec<Ficha> = vec![];
    let mut i = 0;
    let mut sep = true;
    // Hasta dónde llega un trozo larguísimo que ya se ha mirado: no se vuelve a mirar en cada signo.
    let mut visto = 0;
    let mut pon = |ini: usize, fin: usize, tipo: Tipo, sep: &mut bool| {
        let t = compone(&l[ini..fin]);
        let (tipo, txt) = match t.as_str() {
            "&iquest;" => (Tipo::Signo, "¿".into()),
            "&iexcl;" => (Tipo::Signo, "¡".into()),
            _ => (tipo, t),
        };
        o.push(Ficha { ini, fin, tipo, txt, sep: *sep });
        *sep = false;
    };
    while i < l.len() {
        if l[i].is_whitespace() || matches!(l[i], '\u{200B}' | '\u{FEFF}' | '\u{00AD}') {
            sep |= l[i].is_whitespace();
            i += 1;
            continue;
        }
        // «&nbsp;», «&eacute;»: código de una página, no texto.
        if l[i] == '&' && let Some(f) = l[i + 1..].iter().take(12).position(|c| *c == ';').filter(|f| *f > 1 && l[i + 1..i + 1 + f].iter().all(|c| c.is_ascii_alphanumeric() || *c == '#')) {
            let blanco = l[i + 1..i + 1 + f].iter().collect::<String>().ends_with("sp");
            if !blanco {
                pon(i, i + f + 2, Tipo::Intocable, &mut sep);
            }
            sep |= blanco;
            i += f + 2;
            continue;
        }
        // Al empezar un trozo se mira entero, sin la puntuación que lo rodea.
        if i >= visto && (i == 0 || !l[i - 1].is_alphanumeric()) {
            let f = l[i..].iter().position(|c| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '«' | '»' | '“' | '”' | '(' | ')')).map_or(l.len(), |x| i + x);
            let mut g = f;
            while g > i && matches!(l[g - 1], '.' | ',' | ';' | ':' | '!' | '?' | '\'' | ']') {
                g -= 1;
            }
            if g > i && intocable(&l[i..g]) {
                pon(i, g, Tipo::Intocable, &mut sep);
                i = g;
                continue;
            }
            if f - i > 500 {
                visto = f;
            }
        }
        let letra = |j: usize| l.get(j).is_some_and(|c| c.is_alphabetic());
        let c = l[i];
        let mut j = i + 1;
        if c.is_alphabetic() {
            while letra(j) || es_combinante(l.get(j)) || matches!(l.get(j), Some('-' | '\'' | '’')) && letra(j + 1) {
                j += 1;
            }
            // Letras pegadas a cifras: un código, un modelo, una medida.
            if l.get(j).is_some_and(|c| c.is_numeric()) || i > 0 && l[i - 1].is_numeric() {
                while l.get(j).is_some_and(|c| c.is_alphanumeric()) {
                    j += 1;
                }
                pon(i, j, Tipo::Intocable, &mut sep);
            } else {
                pon(i, j, Tipo::Palabra, &mut sep);
            }
        } else if c.is_ascii_digit() {
            let cifra = |j: usize| l.get(j).is_some_and(|c| c.is_ascii_digit());
            while cifra(j) || matches!(l.get(j), Some('.' | ',' | ':')) && cifra(j + 1) {
                j += 1;
            }
            pon(i, j, Tipo::Cifra, &mut sep);
        } else {
            if c == '.' && l.get(i + 1) == Some(&'.') && l.get(i + 2) == Some(&'.') {
                j = i + 3;
            }
            pon(i, j, if c == HUECO || c == NADA { Tipo::Intocable } else { Tipo::Signo }, &mut sep);
        }
        i = j;
    }
    o
}

/// Junta la letra con su tilde, su diéresis o su virgulilla cuando vienen sueltas (e + ´ → é), como en algunos textos copiados.
fn compone(l: &[char]) -> String {
    let mut s = String::with_capacity(l.len());
    for c in l {
        let junta = match (s.chars().next_back(), c) {
            (Some(x), '\u{0301}') => crate::letras::tilde_c(x),
            (Some('n'), '\u{0303}') => Some('ñ'),
            (Some('N'), '\u{0303}') => Some('Ñ'),
            (Some('u'), '\u{0308}') => Some('ü'),
            (Some('U'), '\u{0308}') => Some('Ü'),
            _ => None,
        };
        if let Some(j) = junta {
            s.pop();
            s.push(j);
        } else {
            s.push(*c);
        }
    }
    s
}

fn es_combinante(c: Option<&char>) -> bool {
    c.is_some_and(|c| ('\u{0300}'..='\u{036F}').contains(c))
}

/// Abreviaturas tras cuyo punto sigue la frase.
const ABREVIATURAS: [&str; 46] = ["sr", "sra", "srta", "sres", "dr", "dra", "dres", "prof", "ud", "uds", "vd", "vds", "etc", "ej", "p", "pág", "págs", "núm", "art", "arts", "cap", "vol", "ed", "tel", "tfno", "av", "avda", "gral", "lic", "ing", "arq", "sto", "sta", "ss", "aprox", "máx", "mín", "vs", "cf", "fig", "st", "a", "c", "d", "n", "ee"];

pub fn es_abreviatura(w: &str) -> bool {
    let b = w.to_lowercase();
    ABREVIATURAS.contains(&b.as_str()) || w.chars().count() == 1
}

/// Parte las fichas en frases: tras `.`, `…`, `?` o `!`, salvo que la frase siga en minúscula o venga de una abreviatura.
pub fn frases(f: &[Ficha]) -> Vec<std::ops::Range<usize>> {
    let mut o = vec![];
    let mut ini = 0;
    for i in 0..f.len() {
        // Sin ningún punto, se corta donde se pueda: una lista de mil cosas no es una frase.
        if i - ini >= 300 && matches!(f[i].txt.as_str(), "," | ";" | ":") || i - ini >= 500 {
            o.push(ini..i + 1);
            ini = i + 1;
            continue;
        }
        if !matches!(f[i].txt.as_str(), "." | "…" | "?" | "!") {
            continue;
        }
        let corta = match f.get(i + 1) {
            None => true,
            Some(s) => !(s.txt.starts_with(char::is_lowercase) || matches!(s.txt.as_str(), "," | ";" | ":" | "." | ")" | "»" | "”" | "?" | "!" | "…") || s.tipo == Tipo::Cifra && !s.sep) && !(f[i].es(".") && i > 0 && !f[i].sep && f[i - 1].palabra() && es_abreviatura(&f[i - 1].txt)),
        };
        if corta {
            o.push(ini..i + 1);
            ini = i + 1;
        }
    }
    if ini < f.len() {
        o.push(ini..f.len());
    }
    o
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn trozos(t: &str) -> Vec<String> {
        let l: Vec<char> = t.chars().collect();
        fichas(&l).into_iter().map(|f| f.txt).collect()
    }

    #[test]
    fn trocea_como_los_textos_de_aprender() {
        assert_eq!(trozos("El cívico-militar, 3,5 km... ¿Qué?"), ["El", "cívico-militar", ",", "3,5", "km", "...", "¿", "Qué", "?"]);
        assert_eq!(trozos("cancio\u{0301}n man\u{0303}ana"), ["canción", "mañana"]);
        assert_eq!(trozos("«Hola», dijo."), ["«", "Hola", "»", ",", "dijo", "."]);
    }

    #[test]
    fn no_toca_direcciones() {
        for t in ["https://ejemplo.com/a?b=1", "ana@ejemplo.com", "www.ejemplo.es", "factura.pdf", "#etiqueta", "@ana", "~/notas", "mi_variable", "abc123"] {
            let l: Vec<char> = format!("Mira {t}, ya.").chars().collect();
            let f = fichas(&l);
            assert_eq!((f[1].txt.as_str(), f[1].tipo), (t, Tipo::Intocable), "{t}: {f:?}");
        }
        assert_eq!(trozos("Sí.No")[1], ".");
    }

    #[test]
    fn el_markdown_pierde_las_marcas_y_guarda_los_sitios() {
        let t = "# Título\n\nEl **perro** 🐕 y `código` de [Ana](http://a.es).\n\n```\nnada\n```\n";
        let p = parrafos_markdown(t);
        let s: Vec<String> = p.iter().map(|p| p.letras.iter().collect()).collect();
        assert_eq!(s, ["Título", "El perro 🐕 y \u{FFFC} de Ana."]);
        let i = p[1].letras.iter().position(|c| *c == 'y').unwrap();
        let u: Vec<u16> = t.encode_utf16().collect();
        assert_eq!(u[p[1].tramo(i, i + 1).0 as usize], u16::from(b'y'));
        assert!(p[1].seguido(3, 8) && !p[1].seguido(0, 8));
    }

    #[test]
    fn parte_en_frases() {
        let l: Vec<char> = "Vino el Sr. Pérez. ¿Y tú? no sé... luego. Fin".chars().collect();
        let f = fichas(&l);
        let r: Vec<String> = frases(&f).into_iter().map(|r| f[r].iter().map(|x| x.txt.as_str()).collect::<Vec<_>>().join(" ")).collect();
        assert_eq!(r, ["Vino el Sr . Pérez .", "¿ Y tú ? no sé ... luego .", "Fin"]);
    }
}
