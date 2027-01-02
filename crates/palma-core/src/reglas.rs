//! Las reglas fijas: gramática, expresiones y puntuación. Cada una mira una frase ya troceada y calla en cuanto cabe otra lectura.
//! La comprobación de los signos de apertura parte de la de craft-libs (`es/grammar.rs`, MIT o Apache-2.0).
use crate::avisos::*;
use crate::letras::{como, empieza_mayuscula, es_sigla, mayuscula, sin_tilde};
use crate::lexico::{Clase, Entrada, Lexico, Origen};
use crate::texto::{Ficha, Tipo, es_abreviatura};

/// Un aviso todavía en letras del párrafo.
#[derive(Clone, Debug, PartialEq)]
pub struct Hallazgo {
    pub ini: usize,
    pub fin: usize,
    pub regla: &'static str,
    pub mensaje: String,
    pub propuestas: Vec<String>,
}

/// Una frase con lo que las reglas consultan de cada ficha.
pub struct Frase<'a> {
    pub lx: &'a Lexico,
    pub f: &'a [Ficha],
    /// En minúsculas.
    pub b: Vec<String>,
    /// Fichas que no se tocan: nombres, palabras de otra lengua, las que ha añadido la persona.
    pub muda: Vec<bool>,
}

/// Si la palabra está en la lista, que va separada por espacios. Se llama miles de veces por frase: no parte la lista, la recorre.
pub(crate) fn en(x: &str, l: &str) -> bool {
    let (x, l) = (x.as_bytes(), l.as_bytes());
    let n = x.len();
    if n == 0 {
        return l.split(|b| *b == b' ').any(<[u8]>::is_empty);
    }
    let mut i = 0;
    while i + n <= l.len() {
        if l[i] == x[0] && l[i..i + n] == *x && l.get(i + n).is_none_or(|b| *b == b' ') {
            return !x.contains(&b' ');
        }
        match l[i..].iter().position(|b| *b == b' ') {
            Some(k) => i += k + 1,
            None => return false,
        }
    }
    false
}

impl<'a> Frase<'a> {
    pub fn t(&self, i: usize) -> &str {
        self.b.get(i).map_or("", String::as_str)
    }
    pub(crate) fn ant(&self, i: usize, d: usize) -> &str {
        if d > i { "" } else { &self.b[i - d] }
    }
    pub(crate) fn es(&self, i: usize, l: &str) -> bool {
        self.b.get(i).is_some_and(|x| en(x, l))
    }
    pub fn palabra(&self, i: usize) -> bool {
        self.f.get(i).is_some_and(Ficha::palabra)
    }
    /// Palabra corriente, en minúscula y revisable.
    pub(crate) fn llana(&self, i: usize) -> bool {
        self.palabra(i) && !empieza_mayuscula(&self.f[i].txt) && !self.muda[i]
    }
    pub(crate) fn e(&self, i: usize) -> Option<Entrada> {
        self.lx.busca(self.b.get(i)?)
    }
    pub fn c(&self, i: usize) -> Option<&Clase> {
        self.lx.clase(self.b.get(i)?)
    }
    /// Si el sitio `i` abre oración: principio, signo o conjunción.
    pub(crate) fn abre(&self, i: usize) -> bool {
        i == 0 || self.f[i - 1].tipo == Tipo::Signo && !en(self.ant(i, 1), ") » ” \" -") || en(self.ant(i, 1), "que porque si cuando pero aunque entonces")
    }
    pub(crate) fn acaba(&self, i: usize) -> bool {
        self.f.get(i).is_none_or(|x| x.tipo == Tipo::Signo && !matches!(x.txt.as_str(), "(" | "«" | "“" | "\"" | "¿" | "¡" | "-" | "—" | "/" | "%" | "'" | "*"))
    }
    pub(crate) fn pon(&self, o: &mut Vec<Hallazgo>, a: usize, b: usize, regla: &'static str, mensaje: impl Into<String>, bien: &[&str]) {
        if (a..b).any(|i| self.muda[i] && self.f[i].palabra()) {
            return;
        }
        let escrito: Vec<&str> = self.f[a..b].iter().map(|x| x.txt.as_str()).collect();
        let sigla = escrito.iter().all(|x| es_sigla(x));
        let propuestas = bien.iter().map(|w| if sigla { w.to_uppercase() } else if empieza_mayuscula(escrito[0]) { mayuscula(w) } else { w.to_string() }).collect();
        o.push(Hallazgo { ini: self.f[a].ini, fin: self.f[b - 1].fin, regla, mensaje: mensaje.into(), propuestas });
    }
}

/// Todas las reglas que miran una frase por dentro.
pub fn frase(x: &Frase) -> Vec<Hallazgo> {
    let mut o = vec![];
    locuciones(x, &mut o);
    for i in 0..x.f.len() {
        if !x.palabra(i) || x.muda[i] {
            continue;
        }
        seguras(x, i, &mut o);
        giros(x, i, &mut o);
        articulo(x, i, &mut o);
        adjetivo(x, i, &mut o);
        sujeto(x, i, &mut o);
        haber(x, i, &mut o);
        deque(x, i, &mut o);
        contraccion(x, i, &mut o);
        enlace(x, i, &mut o);
        ordinal(x, i, &mut o);
        repetida(x, i, &mut o);
        meses(x, i, &mut o);
        posesivo(x, i, &mut o);
    }
    crate::norma::frase(x, &mut o);
    o
}

/// Expresiones fijas: lo escrito, lo correcto, la regla, el mensaje y las palabras que, justo antes o después, la anulan.
struct Loc(&'static str, &'static [&'static str], &'static str, &'static str, &'static str, &'static str);
const JUNTO: &str = "Se escribe en una sola palabra.";
const APARTE: &str = "Se escribe separado.";
const LOCUCIONES: &[Loc] = &[
    Loc("aveces", &["a veces"], PEGADAS, APARTE, "", ""),
    Loc("a beces", &["a veces"], PEGADAS, "«Veces» se escribe con uve.", "", ""),
    Loc("enserio", &["en serio"], PEGADAS, APARTE, "", ""),
    Loc("osea", &["o sea"], PEGADAS, APARTE, "médula estructura masa placa pieza", ""),
    Loc("ósea que", &["o sea que"], PEGADAS, "«Ósea» es de hueso; la expresión es «o sea».", "", ""),
    Loc("asique", &["así que"], PEGADAS, APARTE, "", ""),
    Loc("asi que", &["así que"], TILDE, "«Así» lleva tilde.", "", ""),
    Loc("aun que", &["aunque"], PEGADAS, JUNTO, "más mas menos mejor peor", ""),
    Loc("aún que", &["aunque"], PEGADAS, JUNTO, "más mas menos mejor peor", ""),
    Loc("por que no", &["¿por qué no", "porque no"], "", "", "", ""),
    Loc("a cerca de", &["acerca de"], PEGADAS, "Cuando significa «sobre», se escribe junto.", "", "mil cien dos tres cuatro cinco seis siete ocho nueve diez once doce veinte treinta cuarenta cincuenta un una medio la las los"),
    Loc("al rededor", &["alrededor"], PEGADAS, JUNTO, "", ""),
    Loc("alrrededor", &["alrededor"], PALABRA, "Se escribe con una sola erre.", "", ""),
    Loc("con migo", &["conmigo"], PEGADAS, JUNTO, "", ""),
    Loc("con tigo", &["contigo"], PEGADAS, JUNTO, "", ""),
    Loc("con sigo", &["consigo"], PEGADAS, JUNTO, "", ""),
    Loc("de más de", &["demasiado"], "", "", "", ""),
    Loc("a demás", &["además"], PEGADAS, JUNTO, "", ""),
    Loc("a de más", &["además"], PEGADAS, JUNTO, "", ""),
    Loc("a parte de", &["aparte de"], PEGADAS, JUNTO, "", ""),
    Loc("en medio dia", &["en mediodía"], "", "", "", ""),
    Loc("medio dia", &["mediodía"], PEGADAS, "«Mediodía» se escribe junto y con tilde.", "", ""),
    Loc("medio día", &["mediodía"], "", "", "", ""),
    Loc("a travez", &["a través"], PALABRA, "«Través» acaba en ese y lleva tilde.", "", ""),
    Loc("a través del cual", &["a través del cual"], "", "", "", ""),
    Loc("atravez de", &["a través de"], PEGADAS, "Se escribe «a través de».", "", ""),
    Loc("atraves de", &["a través de"], PEGADAS, "Se escribe «a través de».", "", ""),
    Loc("através de", &["a través de"], PEGADAS, "Se escribe «a través de».", "", ""),
    Loc("apesar de", &["a pesar de"], PEGADAS, APARTE, "", ""),
    Loc("apartir de", &["a partir de"], PEGADAS, APARTE, "", ""),
    Loc("derrepente", &["de repente"], PEGADAS, APARTE, "", ""),
    Loc("de repente mente", &["de repente"], "", "", "", ""),
    Loc("porfavor", &["por favor"], PEGADAS, APARTE, "", ""),
    Loc("porlomenos", &["por lo menos"], PEGADAS, APARTE, "", ""),
    Loc("nisiquiera", &["ni siquiera"], PEGADAS, APARTE, "", ""),
    Loc("ni si quiera", &["ni siquiera"], PEGADAS, "«Siquiera» se escribe junto.", "", ""),
    Loc("si quiera", &["siquiera"], "", "", "", ""),
    Loc("sin embrago", &["sin embargo"], LOCUCION, "La expresión es «sin embargo».", "", ""),
    Loc("sinembargo", &["sin embargo"], PEGADAS, APARTE, "", ""),
    Loc("envez de", &["en vez de"], PEGADAS, APARTE, "", ""),
    Loc("en ves de", &["en vez de"], PARECIDA, "«Vez» se escribe con zeta; «ves» es del verbo «ver».", "", ""),
    Loc("tal ves", &["tal vez"], PARECIDA, "«Vez» se escribe con zeta; «ves» es del verbo «ver».", "", ""),
    Loc("a la ves", &["a la vez"], PARECIDA, "«Vez» se escribe con zeta; «ves» es del verbo «ver».", "", ""),
    Loc("otra ves", &["otra vez"], PARECIDA, "«Vez» se escribe con zeta; «ves» es del verbo «ver».", "", ""),
    Loc("cada ves", &["cada vez"], PARECIDA, "«Vez» se escribe con zeta; «ves» es del verbo «ver».", "", ""),
    Loc("alguna ves", &["alguna vez"], PARECIDA, "«Vez» se escribe con zeta; «ves» es del verbo «ver».", "", ""),
    Loc("una ves", &["una vez"], PARECIDA, "«Vez» se escribe con zeta; «ves» es del verbo «ver».", "", ""),
    Loc("esque", &["es que"], PEGADAS, APARTE, "", ""),
    Loc("nose", &["no sé"], PEGADAS, "Se escribe separado, y «sé» lleva tilde.", "", ""),
    Loc("haber si", &["a ver si"], PARECIDA, "Para pedir o esperar algo se escribe «a ver».", "que puede pueden podría podrían debe debía poder deber va iba de por sin al tras a", ""),
    Loc("haver si", &["a ver si"], LOCUCION, "Para pedir o esperar algo se escribe «a ver».", "", ""),
    Loc("aver si", &["a ver si"], PEGADAS, APARTE, "", ""),
    Loc("aver que", &["a ver qué"], PEGADAS, APARTE, "", ""),
    Loc("vamos a haber que", &["vamos a ver qué"], PARECIDA, "Para mirar algo se escribe «a ver».", "", ""),
    Loc("vamos a haber qué", &["vamos a ver qué"], PARECIDA, "Para mirar algo se escribe «a ver».", "", ""),
    Loc("vamos a haber si", &["vamos a ver si"], PARECIDA, "Para mirar algo se escribe «a ver».", "", ""),
    Loc("a echo", &["ha hecho"], PARECIDA, "Del verbo «hacer»: «ha hecho».", "voy vas va vamos van fue iba ir", ""),
    Loc("ha echo", &["ha hecho"], PARECIDA, "«Hecho», del verbo «hacer», lleva hache.", "", ""),
    Loc("he echo", &["he hecho"], PARECIDA, "«Hecho», del verbo «hacer», lleva hache.", "", ""),
    Loc("has echo", &["has hecho"], PARECIDA, "«Hecho», del verbo «hacer», lleva hache.", "", ""),
    Loc("han echo", &["han hecho"], PARECIDA, "«Hecho», del verbo «hacer», lleva hache.", "", ""),
    Loc("hemos echo", &["hemos hecho"], PARECIDA, "«Hecho», del verbo «hacer», lleva hache.", "", ""),
    Loc("había echo", &["había hecho"], PARECIDA, "«Hecho», del verbo «hacer», lleva hache.", "", ""),
    Loc("de echo", &["de hecho"], PARECIDA, "La expresión es «de hecho».", "", ""),
    Loc("hecho de menos", &["echo de menos"], PARECIDA, "«Echo», del verbo «echar», no lleva hache.", "he has ha hemos han había el un lo", ""),
    Loc("haber que", &["a ver qué"], "", "", "", ""),
    Loc("haber cuando", &["a ver cuándo"], PARECIDA, "Para pedir o esperar algo se escribe «a ver».", "que puede pueden podría podrían debe debía poder deber va iba de por sin al tras a", ""),
    Loc("a grosso modo", &["grosso modo"], LOCUCION, "La expresión latina no lleva «a».", "", ""),
    Loc("motu propio", &["motu proprio"], LOCUCION, "La expresión latina es «motu proprio», sin «de».", "", ""),
    Loc("de motu proprio", &["motu proprio"], LOCUCION, "La expresión latina no lleva «de».", "", ""),
    Loc("de motu propio", &["motu proprio"], LOCUCION, "La expresión latina es «motu proprio», sin «de».", "", ""),
    Loc("statu quo", &["statu quo"], "", "", "", ""),
    Loc("status quo", &["statu quo"], LOCUCION, "La expresión latina es «statu quo».", "", ""),
    Loc("in crescendo", &["in crescendo"], "", "", "", ""),
    Loc("delante mío", &["delante de mí"], POSESIVO, "En la lengua culta se prefiere «delante de mí».", "", ""),
    Loc("hoy en dia", &["hoy en día"], TILDE, "«Día» lleva tilde.", "", ""),
    Loc("mas o menos", &["más o menos"], TILDE_CONTEXTO, "«Más», de cantidad, lleva tilde.", "", ""),
    Loc("mas que nada", &["más que nada"], TILDE_CONTEXTO, "«Más», de cantidad, lleva tilde.", "", ""),
    Loc("a si mismo", &["a sí mismo"], TILDE_CONTEXTO, "El pronombre «sí» lleva tilde.", "", ""),
    Loc("a si misma", &["a sí misma"], TILDE_CONTEXTO, "El pronombre «sí» lleva tilde.", "", ""),
    Loc("a si mismos", &["a sí mismos"], TILDE_CONTEXTO, "El pronombre «sí» lleva tilde.", "", ""),
    Loc("a si mismas", &["a sí mismas"], TILDE_CONTEXTO, "El pronombre «sí» lleva tilde.", "", ""),
    Loc("si mismo", &["sí mismo"], TILDE_CONTEXTO, "El pronombre «sí» lleva tilde.", "", ""),
    Loc("si misma", &["sí misma"], TILDE_CONTEXTO, "El pronombre «sí» lleva tilde.", "", ""),
    Loc("si mismos", &["sí mismos"], TILDE_CONTEXTO, "El pronombre «sí» lleva tilde.", "", ""),
    Loc("mi mismo", &["mí mismo"], TILDE_CONTEXTO, "El pronombre «mí» lleva tilde.", "", ""),
    Loc("mi misma", &["mí misma"], TILDE_CONTEXTO, "El pronombre «mí» lleva tilde.", "de en con", ""),
    Loc("así mismo", &["asimismo", "a sí mismo"], "", "", "", ""),
    Loc("claro que si", &["claro que sí"], "", "", "", ""),
    Loc("haiga", &["haya"], PALABRA, "La forma culta es «haya».", "", ""),
    Loc("haigan", &["hayan"], PALABRA, "La forma culta es «hayan».", "", ""),
    Loc("haigas", &["hayas"], PALABRA, "La forma culta es «hayas».", "", ""),
    Loc("nadien", &["nadie"], PALABRA, "Se escribe «nadie».", "", ""),
    Loc("cónyugue", &["cónyuge"], PALABRA, "Se escribe «cónyuge».", "", ""),
    Loc("yendo a haber", &["yendo a ver"], "", "", "", ""),
    Loc("ante todo mundo", &["ante todo el mundo"], "", "", "", ""),
    Loc("quizas", &["quizás"], TILDE, "«Quizás» lleva tilde.", "", ""),
    Loc("entorno a", &["en torno a"], PEGADAS, "Cuando significa «alrededor de», se escribe separado.", "el un su mi tu nuestro este ese del al otro cada mismo buen nuevo gran", ""),
    Loc("enmedio", &["en medio"], PEGADAS, APARTE, "", ""),
    Loc("a contra pie", &["a contrapié"], PEGADAS, JUNTO, "", ""),
    Loc("dado a que", &["dado que", "debido a que"], LOCUCION, "Se dice «dado que» o «debido a que».", "ha han he has había", ""),
    Loc("más mejor", &["mejor"], LOCUCION, "«Mejor» ya es comparativo: no lleva «más».", "cuanto cuantos cuanta cuantas", ""),
    Loc("más peor", &["peor"], LOCUCION, "«Peor» ya es comparativo: no lleva «más».", "", ""),
    Loc("muy mejor", &["mucho mejor"], LOCUCION, "Con comparativos se usa «mucho».", "", ""),
    Loc("muy peor", &["mucho peor"], LOCUCION, "Con comparativos se usa «mucho».", "", ""),
    Loc("en la medida de que", &["en la medida en que"], LOCUCION, "La expresión es «en la medida en que».", "", ""),
    Loc("surgió efecto", &["surtió efecto"], LOCUCION, "Los efectos «surten».", "", ""),
    Loc("surgir efecto", &["surtir efecto"], LOCUCION, "Los efectos «surten».", "", ""),
    Loc("surge efecto", &["surte efecto"], LOCUCION, "Los efectos «surten».", "", ""),
    Loc("quinceavo aniversario", &["decimoquinto aniversario"], LOCUCION, "«Quinceavo» es una parte de quince; el ordinal es «decimoquinto».", "", ""),
    Loc("onceavo aniversario", &["undécimo aniversario"], LOCUCION, "«Onceavo» es una parte de once; el ordinal es «undécimo».", "", ""),
    Loc("doceavo aniversario", &["duodécimo aniversario"], LOCUCION, "«Doceavo» es una parte de doce; el ordinal es «duodécimo».", "", ""),
    Loc("veinteavo aniversario", &["vigésimo aniversario"], LOCUCION, "«Veinteavo» es una parte de veinte; el ordinal es «vigésimo».", "", ""),
];

fn locuciones(x: &Frase, o: &mut Vec<Hallazgo>) {
    let n = x.f.len();
    for i in 0..n {
        if !x.palabra(i) {
            continue;
        }
        // Gana la expresión más larga que empiece aquí, aunque sea una de las que solo están para que no salte otra más corta.
        let mut mejor: Option<(usize, &Loc)> = None;
        for l in LOCUCIONES {
            let k = l.0.split(' ').count();
            if i + k <= n && l.0.split(' ').enumerate().all(|(j, w)| x.b[i + j] == w && (j == 0 || x.f[i + j].sep)) && mejor.is_none_or(|m| m.0 < k) {
                mejor = Some((k, l));
            }
        }
        if let Some((k, Loc(l, bien, regla, msg, no_antes, no_despues))) = mejor
            && !regla.is_empty()
            && !(i > 0 && en(&x.b[i - 1], no_antes))
            && !(l.starts_with("mi mism") && !mi_mismo(x, i))
            && !(*l == "a parte de" && !a_parte(x, i))
            // «El hecho de menos importancia», «la función de echo».
            && !(*l == "hecho de menos" && i > 0 && (nombre(x, i - 1) || en(&x.b[i - 1], "el un del al otro este ese aquel mismo he has ha hemos habéis han había habían haber")))
            && !(*l == "de echo" && i > 0 && nombre(x, i - 1) && x.t(i + 2) != ",")
            && !(*l == "a echo" && en(x.t(i + 2), "de en") && !(i > 0 && en(&x.b[i - 1], "se lo la los las le les me te nos os")))
            && !(no_despues.len() > 1 && x.b.get(i + k).is_some_and(|w| en(w, no_despues) || w.starts_with(|c: char| c.is_ascii_digit())))
        {
            x.pon(o, i, i + k, regla, *msg, bien);
        }
        contra_mas(x, i, o);
    }
}

/// Una palabra que puede ser nombre.
fn nombre(x: &Frase, i: usize) -> bool {
    x.llana(i) && x.c(i).is_some_and(|c| c.tiene("N") && c.verbo < 2) && !en(&x.b[i], "yo tú él ella siempre ya hoy ayer mañana nada todo mucho tanto y")
}

/// «A parte de eso, …», pero no «a parte de los vecinos les molesta» ni «afecta a parte de la población».
fn a_parte(x: &Frase, i: usize) -> bool {
    let resto = &x.b[i + 3..];
    let coma = resto.iter().take(8).position(|t| t == ",");
    let le = resto[..coma.unwrap_or(resto.len())].iter().any(|t| en(t, "le les"));
    x.abre(i) && (en(x.t(i + 3), "eso esto ello que") || !le && (coma.is_some() || resto.iter().take(5).any(|t| t == "no")))
}

/// «Para mí mismo», «conmigo y con mí misma», pero «en mi mismo edificio», «mi misma edad».
fn mi_mismo(x: &Frase, i: usize) -> bool {
    let sigue = x.t(i + 2);
    // «En mi mismo y pequeño pueblo».
    let otro = x.ant(i, 1) == "en" && (sigue == "o" || en(sigue, "y e") && x.palabra(i + 3) && !en(x.t(i + 3), "en a de por para con sin no nada nadie yo tú él ella lo la le me te se nos solo sólo también ya así eso") && !x.c(i + 3).is_some_and(|c| c.verbo == 2));
    !otro && en(x.ant(i, 1), "a de en por para sin hacia sobre contra ante entre") && (sigue.is_empty() || !x.palabra(i + 2) || en(sigue, "y e o que no me se si cuando como porque pero ni con en a de por para sin al del desde hasta"))
}

/// «Contra más corro, más me canso».
fn contra_mas(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    if x.b[i] == "contra" && x.es(i + 1, "más mas menos mejor peor") && x.abre(i) {
        let resto = &x.b[i + 2..x.b.len().min(i + 16)];
        if let Some(c) = resto.iter().position(|t| t == ",") && resto.get(c + 1).is_some_and(|t| en(t, "más mas menos mejor peor")) {
            let m = if x.t(i + 1) == "mas" { "más" } else { x.t(i + 1) }.to_string();
            x.pon(o, i, i + 2, LOCUCION, "Para comparar se dice «cuanto más…, más…».", &[&format!("cuanto {m}")]);
        }
    }
}

/// Si aquí empieza una pregunta o una exclamación: detrás de ¿ o ¡, o al principio de una frase corta que acaba en ? sin haberla abierto.
fn abre_pregunta(x: &Frase, i: usize) -> Option<char> {
    let a = x.ant(i, 1);
    if a == "¿" {
        return Some('?');
    }
    if a == "¡" {
        return Some('!');
    }
    let saludo = i == 2 && a == "," && en(x.ant(i, 2), "hola buenas oye bueno pues y pero") || i == 1 && en(a, "hola buenas oye pero y");
    if i != 0 && !saludo {
        return None;
    }
    let c = x.b[i..].iter().position(|t| en(t, ", ; : ? ! ¿ ¡ . ..."))?;
    (x.t(i + c) == "?" && c <= 9).then_some('?')
}

/// Tildes que el sitio de la frase decide sin más: «creo que si.», «es para mi.», «¿Como estás?», «no se si»…
fn seguras(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let w = x.b[i].as_str();
    let fin = x.acaba(i + 1) && !en(x.t(i + 1), "... … , :") || i + 1 == x.f.len();
    let (sig, ant) = (x.t(i + 1), x.ant(i, 1));
    let prep = en(ant, "a de para por sin en hacia contra ante sobre según desde");
    let verbo = |j: usize, l: &str| x.llana(j) && x.c(j).is_some_and(|c| c.verbo == 2 && c.nombre.split('/').all(|p| p.ends_with(l)));
    // Interrogativos y exclamativos.
    let j = if en(w, "por para de en con a desde hasta sobre") { i + 1 } else { i };
    if let Some(s) = abre_pregunta(x, i) {
        let bien = match x.t(j) {
            "como" if !en(x.t(j + 1), "si siempre yo para cuando en un una cuánto cuánta cuántos cuántas") && !(en(x.t(j + 1), "el la los las") && x.t(j + 2) == "que") => "cómo",
            "donde" => "dónde",
            "adonde" => "adónde",
            "quien" => "quién",
            "quienes" => "quiénes",
            "cual" => "cuál",
            "cuales" => "cuáles",
            "cuando" if !x.c(j + 1).is_some_and(|c| c.tiene("VS")) && !en(x.t(j + 1), "no se me te le nos el la los las un una yo tú él ella era eras") => "cuándo",
            "cuanto" if x.t(j + 1) != "más" => "cuánto",
            "cuanta" => "cuánta",
            "cuantos" => "cuántos",
            "cuantas" => "cuántas",
            "que" if j > i && w != "a" && s == '?' => "qué",
            "que" if j == i && s == '?' && !en(sig, "no si sí ya yo tú él ella el la los las un una nadie todo soy estoy qué quién quiénes cómo cuándo dónde cuál cuáles cuánto cuánta cuántos cuántas por") && x.palabra(i + 1) && !x.c(i + 1).is_some_and(|c| c.tiene("VS")) => "qué",
            "que" if j == i && s == '!' && x.llana(i + 1) && (en(sig, "bien mal tal va pena risa") || x.c(i + 1).is_some_and(|c| c.solo(&["N", "A"]) && !c.tiene("ADV"))) => "qué",
            _ => "",
        };
        if !bien.is_empty() {
            x.pon(o, j, j + 1, TILDE_CONTEXTO, format!("En preguntas y exclamaciones, «{bien}» lleva tilde."), &[bien]);
            return;
        }
    }
    // «Dime cuanto cuesta», «no entiendo como se hace», «me pregunto donde está».
    if en(w, "como cuanto donde") && en(ant, "pregunto preguntaba preguntas sé dime dígame decirme explícame explicarme entiendo entender averiguar curiosidad") && !(w == "como" && ant == "curiosidad")
        && match w {
            // «Dime cuanto te debo», pero «dime cuanto te apetezca».
            "cuanto" if en(ant, "dime dígame explícame decirme sé") && en(sig, "te le les me") => x.llana(i + 2) && !x.c(i + 2).is_some_and(|c| c.tiene("VS")),
            // «No entiendo como lo hace», pero «la libertad que entiendo como la suma de…».
            "como" if (en(ant, "dime dígame explícame explicarme decirme pregunto") || en(ant, "sé entiendo") && x.ant(i, 2) == "no") && en(sig, "lo le les me te") => true,
            "cuanto" => en(sig, "cuesta cuestan vale valen mide pesa dura falta tarda cobra cobran gana ganan") || ant == "curiosidad" && en(sig, "me te le les"),
            "como" => en(sig, "se está están funciona funcionan hacer hacerlo hacerla puedo puede pueden llegar llamas llama va van"),
            _ => en(sig, "está están vive viven queda quedan se vas va hay"),
        }
    {
        let bien = match w { "como" => "cómo", "cuanto" => "cuánto", _ => "dónde" };
        x.pon(o, i, i + 1, TILDE_CONTEXTO, format!("En las preguntas, también en las indirectas, «{bien}» lleva tilde."), &[bien]);
        return;
    }
    if w == "se" && !empieza_mayuscula(&x.f[i].txt) | (i == 0) {
        let saber = "q si que qué cómo quién quiénes cuándo dónde cuál cuáles cuánto cuánta cuántos cuántas quien cuando donde cual cuanto";
        let si = ant == "no" && (en(sig, saber) || sig == "como" && x.c(i + 2).is_some_and(|c| c.verbal)) && x.t(i + 2) != "se"
            || ant == "yo" && en(sig, "que qué cómo quién dónde")
            || ant == "no" && x.ant(i, 2) == "yo" && fin
            // «No lo se», «ya lo se»: el orden de los pronombres sería «se lo».
            || en(ant, "lo la") && (fin || x.acaba(i + 1)) && !en(sig, "… ... -") && !en(x.ant(i, 2), "a de en con por y")
            || ant == "no" && fin && !matches!(x.f.get(i + 1).map(|s| s.txt.as_str()), Some("…" | "..." | "-" | "—"))
            || i == 0 && en(sig, "que qué cómo quién dónde cuándo") && x.palabra(i + 2);
        if si {
            x.pon(o, i, i + 1, TILDE_CONTEXTO, "«Sé», del verbo «saber», lleva tilde.", &["sé"]);
        }
        return;
    }
    if w == "tu" && verbo(i + 1, "2S") && !x.c(i + 1).is_some_and(|c| c.nombre.contains("VI-")) {
        x.pon(o, i, i + 1, TILDE_CONTEXTO, "«Tú», la persona, lleva tilde.", &["tú"]);
        return;
    }
    if w == "el" && (x.abre(i) || prep) && en(sig, "me le les nos es era fue tiene tenía está estaba dijo dice quiere puede sabe hizo ha había") && !(prep && en(sig, "es era fue")) && x.palabra(i + 2) {
        // «El ha sido», pero no «el es que», «el era».
        if !(en(sig, "es era fue ha había") && !x.abre(i)) {
            x.pon(o, i, i + 1, TILDE_CONTEXTO, "«Él», la persona, lleva tilde.", &["él"]);
        }
        return;
    }
    if en(w, "esta estas") && !prep && !en(ant, "con entre como hasta") && x.c(i + 1).is_some_and(|c| c.nombre == "VGER") {
        let b = if w == "esta" { "está" } else { "estás" };
        x.pon(o, i, i + 1, TILDE_CONTEXTO, format!("«{b}», del verbo «estar», lleva tilde."), &[b]);
        return;
    }
    if w == "hacia" && en(sig, "falta calor frío frio") {
        x.pon(o, i, i + 1, TILDE_CONTEXTO, "«Hacía», del verbo «hacer», lleva tilde.", &["hacía"]);
        return;
    }
    if w == "aún" && en(sig, "así cuando") && !en(ant, "más menos") && x.t(i + 2) != "no" {
        x.pon(o, i, i + 1, TILDE_CONTEXTO, "Cuando significa «incluso», «aun» no lleva tilde.", &["aun"]);
        return;
    }
    if !x.llana(i) || i == 0 {
        return;
    }
    let bien = match w {
        "si" if fin && !en(ant, "« “ \" ( un el por") => "sí",
        "mi" if prep && (x.acaba(i + 1) || en(sig, "me no también tampoco y o respecta")) => "mí",
        "el" if prep && (fin || en(sig, "no también mismo") && x.acaba(i + 2)) && ant != "según" => "él",
        "si" if sig == "que" && en(ant, "eso esto yo él ella ellos ahora aunque ahí") && x.c(i + 2).is_some_and(|c| c.verbo > 0) => "sí",
        "tu" if fin && !en(ant, "\" « “") => "tú",
        "mas" if fin => "más",
        "que" if sig == "?" && !en(ant, "el la los las lo") => "qué",
        "como" | "cuando" | "donde" | "quien" | "cual" | "cuanto" if sig == "?" && x.palabra(i - 1) => match w {
            "como" => "cómo",
            "cuando" => "cuándo",
            "donde" => "dónde",
            "quien" => "quién",
            "cual" => "cuál",
            _ => "cuánto",
        },
        _ => return,
    };
    x.pon(o, i, i + 1, TILDE_CONTEXTO, format!("Aquí «{bien}» lleva tilde."), &[bien]);
}

/// «Voy hacer» → «voy a hacer»; «el por qué» → «el porqué»; «llevar acabo»; «un bueno amigo»; «Ola, ¿qué tal?».
fn giros(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let w = x.b[i].as_str();
    let (sig, ant) = (x.t(i + 1), x.ant(i, 1));
    if en(w, "voy vas va vamos vais van iba ibas íbamos iban") && x.llana(i + 1) && x.f[i + 1].sep && x.c(i + 1).is_some_and(|c| c.nombre == "VINF") && ant != "a" {
        x.pon(o, i, i + 1, LOCUCION, format!("Falta «a»: «{w} a {sig}»."), &[&format!("{w} a")]);
    }
    if w == "por" && sig == "qué" && en(ant, "el del al los su") && (x.acaba(i + 2) || x.t(i + 2) == "de") {
        x.pon(o, i, i + 2, PARECIDA, "Con artículo es un nombre, «el motivo», y se escribe «porqué».", &["porqué"]);
    }
    if w == "acabo" && (0..3).any(|d| i > d && x.b[i - d - 1].starts_with("llev")) && !en(ant, "que y , .") {
        x.pon(o, i, i + 1, PEGADAS, "La expresión es «llevar a cabo».", &["a cabo"]);
    }
    if w == "a" && sig == "basto" && i > 0 && (en(&sin_tilde(ant), "doy das da damos dan dar daba dabamos daban dando di dio") || en(&sin_tilde(x.ant(i, 2)), "doy das da damos dan dar daba dabamos daban")) {
        x.pon(o, i, i + 2, PEGADAS, "La expresión es «dar abasto».", &["abasto"]);
    }
    if w == "sobretodo" && !en(ant, "un el su mi tu este ese del al de con otro viejo largo") && !x.acaba(i + 1) {
        x.pon(o, i, i + 1, PEGADAS, "Cuando significa «principalmente», se escribe separado; «sobretodo» es un abrigo.", &["sobre todo"]);
    }
    // «Super importante» → «superimportante». Con varias palabras («super a gusto») va suelto y sin tilde, y ahí se calla.
    if w == "super" && x.llana(i + 1) && x.f[i + 1].sep && sig.chars().count() > 4 && !en(ant, "el al del este ese su mi un") && x.c(i + 1).is_some_and(|c| c.tiene("A") || c.tiene("ADV")) {
        x.pon(o, i, i + 2, PEGADAS, "«Super-» se escribe unido a la palabra que lo sigue.", &[&format!("super{sig}")]);
    }
    if w == "ola" && i == 0 && (x.es(1, ", ! que qué como cómo buenas buenos a amigos") || x.f.len() == 1) {
        x.pon(o, 0, 1, PARECIDA, "El saludo se escribe con hache.", &["hola"]);
    }
    if let Some((_, b)) = [("bueno", "buen"), ("malo", "mal"), ("primero", "primer"), ("tercero", "tercer"), ("alguno", "algún"), ("ninguno", "ningún")].iter().find(|p| p.0 == w)
        && (en(ant, "un el mi tu su este ese del al") || en(w, "alguno ninguno") && !en(ant, "uno"))
        && x.llana(i + 1)
        && x.e(i + 1).is_some_and(|e| e.genero == Some('m') && e.numero == Some('s') && e.frec > 7)
        && x.c(i + 1).is_some_and(|c| c.nombre == "NMS")
    {
        x.pon(o, i, i + 1, LOCUCION, format!("Delante de un nombre masculino se dice «{b}»."), &[b]);
    }
}

/// Determinantes: masculino y femenino singular, masculino y femenino plural.
pub(crate) const DET: &[[&str; 4]] = &[
    ["el", "la", "los", "las"],
    ["un", "una", "unos", "unas"],
    ["este", "esta", "estos", "estas"],
    ["ese", "esa", "esos", "esas"],
    ["aquel", "aquella", "aquellos", "aquellas"],
    ["nuestro", "nuestra", "nuestros", "nuestras"],
    ["vuestro", "vuestra", "vuestros", "vuestras"],
    ["algún", "alguna", "algunos", "algunas"],
    ["ningún", "ninguna", "ningunos", "ningunas"],
    ["otro", "otra", "otros", "otras"],
    ["dicho", "dicha", "dichos", "dichas"],
    ["mucho", "mucha", "muchos", "muchas"],
    ["del", "de la", "de los", "de las"],
    ["al", "a la", "a los", "a las"],
    ["", "", "varios", "varias"],
    ["", "", "pocos", "pocas"],
    ["", "", "demasiados", "demasiadas"],
    ["", "", "tantos", "tantas"],
    ["", "", "cuantos", "cuantas"],
    ["", "", "cuántos", "cuántas"],
];
/// Nombres que admiten los dos géneros según el país o el sentido, y oficios que se usan con «la».
pub(crate) const AMBOS: &str = "mar azúcar sartén maratón calor color puente hojaldre dote vodka pijama piyama sazón radio internet web armazón esperma interrogante lente mimbre pringue reúma reuma tanga cobaya sauna bikini biquini computador chance aneurisma margen orden pendiente parte frente cometa cólera corte cura editorial guía policía trompeta vocal coma final clave delta doblez pez tema médico juez piloto soldado sargento capitán líder árbitro ministro abogado ingeniero arquitecto técnico cabo general obispo presidente alcalde diputado senador concejal perito músico físico químico matemático filósofo crítico académico testigo miembro bebé modelo portavoz fiscal cónsul gerente jefe cliente huésped alférez teniente coronel comandante oficial guardia detective chef sherpa poeta rosa naranja violeta malva fucsia ayuda cámara espada central mapuche media medio segundo segunda extra moto polio disco porno pop rock punk tuit post spam blues reggae heavy pirata cabeza base polis norte sur oeste este oriente occidente sin estrella caradura canal interior exterior anterior posterior superior inferior";
/// Femeninos que empiezan por a tónica: llevan «el» y «un», pero son femeninos.
pub(crate) const A_TONICA: &str = "agua águila alma asma arma aula área hambre hacha hada ala ancla arpa alga habla ave acta ánima asa aya alza ansia ánfora áncora ágora arca haba ancha";

fn singular(lx: &Lexico, w: &str) -> Option<String> {
    let a = w.strip_suffix("es").map(|r| match r.strip_suffix('c') {
        Some(z) => format!("{z}z"),
        None => r.to_string(),
    });
    let vale = |s: &String| lx.busca(s).is_some_and(|e| e.origen == Origen::Diccionario && e.frec > 3) && lx.clase(s).is_none_or(|c| c.verbo < 2);
    let b = w.strip_suffix('s').map(String::from);
    // rol/roles, canción/canciones: la forma sin -es puede llevar tilde
    let c = a.as_ref().and_then(|r| (r.ends_with(['n', 's'])).then(|| crate::letras::con_tilde(r).find(|t| vale(t) && t.ends_with(['n', 's']))).flatten());
    [b.filter(|x| x.ends_with(['a', 'e', 'i', 'o', 'u', 'é', 'á'])), a, c].into_iter().flatten().find(vale)
}
pub(crate) fn plural(lx: &Lexico, w: &str) -> Option<String> {
    let r = sin_tilde(w);
    let op = match w.chars().last()? {
        'z' => vec![format!("{}ces", &w[..w.len() - 1])],
        'n' | 's' => vec![format!("{r}es"), format!("{w}es")],
        'a' | 'e' | 'i' | 'o' | 'u' | 'é' | 'á' | 'ó' => vec![format!("{w}s")],
        _ => vec![format!("{w}es"), format!("{w}s")],
    };
    op.iter().find(|s| lx.busca(s).is_some_and(|e| matches!(e.origen, Origen::Diccionario | Origen::Unimorph))).or_else(|| op.iter().find(|s| lx.busca(s).is_some_and(|e| e.frec > 6))).cloned()
}

/// «La problema», «los casa», «mis amigo», «este agua».
fn articulo(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let j = i + 1;
    if !x.llana(j) || !x.f[j].sep {
        return;
    }
    let (d, w) = (x.b[i].as_str(), x.b[j].as_str());
    // «Has dicho cosas»: ahí «dicho» es verbo.
    if en(d, "dicho dicha dichos dichas") && en(x.ant(i, 1), "he has ha hemos habéis han había habían haber habiendo haya") {
        return;
    }
    // «La calor» lo explica la regla del género.
    if w == "calor" {
        return;
    }
    let Some(e) = x.e(j) else { return };
    if w == "alma" && x.t(j + 1) == "mater" {
        return;
    }
    // «Este agua», «la agua», «mucho hambre».
    if en(w, A_TONICA) {
        let bien = match d {
            "este" | "ese" | "mucho" | "otro" | "poco" | "mismo" | "nuestro" | "vuestro" => format!("{}a", d.strip_suffix(['o', 'e']).unwrap_or(d)),
            "aquel" => "aquella".into(),
            "la" if !x.c(j).is_some_and(|c| c.verbo > 0) => {
                x.pon(o, i, j + 1, ARTICULO, format!("«{}» es femenino, pero en singular lleva «el» porque empieza por a tónica.", w), &[&format!("el {w}")]);
                return;
            }
            _ => return,
        };
        x.pon(o, i, j + 1, ARTICULO, format!("«{w}» es femenino: solo cambia «la» por «el» y «una» por «un»."), &[&format!("{bien} {w}")]);
        return;
    }
    // Oficios y personas de forma única: «la homicida», «las inmigrantes».
    let comun = w.trim_end_matches('s');
    let cosa = en(comun, "revista entrevista lista pista vista conquista marca comarca barca charca arca puente fuente mente gente frente accidente incidente ambiente restaurante instante volante continente componente diente guante ambiente elefante diamante calmante estante recipiente horizonte monte aguante desodorante ingrediente expediente occidente oriente torrente corriente simiente vertiente patente serpiente gigante semblante");
    if !cosa && ["nte", "ista", "cida", "crata", "arca", "iatra", "ense"].iter().any(|f| comun.ends_with(f)) || w == "mano" && x.t(j + 1) == "a" {
        return;
    }
    // «Los médico»: el género da igual, el número no.
    let ambos = en(w, AMBOS);
    if ambos && !(en(d, "los las unos unas") && en(w, "médico técnico ministro abogado ingeniero arquitecto músico juez piloto soldado policía presidente alcalde concejal")) {
        return;
    }
    if e.origen != Origen::Diccionario || e.frec < 2 {
        return;
    }
    let Some(c) = x.c(j) else { return };
    // «Nuestras revista», «mis casa»: detrás de estos no cabe un verbo, y el número no engaña.
    // «Una diente»: detrás de «un» y «una» no cabe un verbo.
    let uno = en(d, "un una") && !en(x.ant(i, 1), "cada la el y o ni ninguna alguna que");
    let doble = (c.verbal || c.verbo > 0) && !(uno && c.tiene("N") && c.verbo < 2 && e.genero.is_some());
    let firme = en(d, "mis tus sus nuestros nuestras vuestros vuestras unos unas algunos algunas demasiados demasiadas tantos tantas cuantos cuantas cuántos cuántas muchos muchas pocos pocas") && e.numero == Some('s') && !w.ends_with('s');
    if doble && !firme || !c.nombre.contains('N') || c.tiene("X") || c.tiene("ADV") || c.tiene("NUM") || c.tiene("PROPN") && !matches!(c.nombre.as_str(), "NMS/PROPN" | "NFS/PROPN") {
        return;
    }
    // «Un poco», «lo mucho», «los sin techo», «la uno»: el determinante no lo es.
    if en(x.ant(i, 1), "lo uno tan muy") || d == "mucho" && !x.ant(i, 1).is_empty() && en(x.ant(i, 1), "no me te se") {
        return;
    }
    // «La cuento», «lo que los causa»: un pronombre y un verbo. «Sesenta y un años»: un numeral.
    let puede_verbo = w.strip_suffix(['o', 'a', 'e']).is_some_and(|r| ["ar", "er", "ir"].iter().any(|t| x.lx.busca(&format!("{r}{t}")).is_some()) || r.contains("ue") && x.lx.busca(&format!("{}ar", r.replacen("ue", "o", 1))).is_some());
    // «Si la firmas», «y la mando a casa», «al mes los tiras».
    // «No la metas», «te la cargas», «si la fuerzas».
    let tu = d == "la" && w.strip_suffix("as").or(w.strip_suffix("es")).is_some_and(|r| ["ar", "er", "ir"].iter().any(|t| x.lx.busca(&format!("{r}{t}")).is_some()) || r.contains("ue") && x.lx.busca(&format!("{}ar", r.replacen("ue", "o", 1))).is_some());
    let detras = x.ant(i, 1);
    let cabe = i > 0 && x.f[i - 1].tipo != Tipo::Signo && en(detras, "no te me se si que y cuando ya como nos lo tú siempre nunca también tampoco porque donde o ni");
    if tu && cabe && !en(x.ant(i, 1), "de en con por para a sobre desde hasta sin") || en(w, "mercedes barbas mena menas vanos lumbreras") {
        return;
    }
    if en(d, "la los las") && puede_verbo && (e.genero.is_none() || en(x.ant(i, 1), "y si que no me te se cuando") || x.es(j + 1, "a sin con tú yo") && !en(x.ant(i, 1), "de en con por para a sobre")) {
        return;
    }
    if en(d, "la los las") && puede_verbo && !en(x.ant(i, 1), "de en con por para a sobre desde hasta sin y") || en(d, "un una") && x.ant(i, 1) == "y" && e.numero == Some('p') {
        return;
    }
    if let Some((fila, col)) = DET.iter().find_map(|f| f.iter().position(|y| *y == d && !y.is_empty()).map(|p| (f, p))) {
        let (dg, dn) = (if col % 2 == 0 { 'm' } else { 'f' }, if col < 2 { 's' } else { 'p' });
        // Delante de a- el masculino puede ser aparente.
        // «Un aspirina» no: solo cuando el golpe de voz va en esa a.
        let grupos = w.chars().fold((0, false), |(n, v), c| { let y = "aeiouáéíóúü".contains(c); (n + usize::from(y && !v), y) }).0;
        let tonica = w.trim_start_matches('h').starts_with('á') || grupos < 3 && !w.chars().skip(1).any(|c| "áéíóú".contains(c)) && w.ends_with(['a', 'e', 'o', 's', 'n']);
        let a = sin_tilde(w).trim_start_matches('h').starts_with('a') && tonica && dg == 'm' && dn == 's';
        let g = if e.genero.is_some_and(|g| g != dg) && !a && !doble && !ambos { e.genero.unwrap() } else { dg };
        // Los nombres en -s sin plural propio (énfasis, crisis) valen para los dos números.
        let n = if w.ends_with('s') && e.numero == Some('s') { dn } else { e.numero.unwrap_or(dn) };
        if g == dg && n == dn {
            return;
        }
        // «La» y «los» también son pronombres: delante de un nombre no puede ser, salvo que falte algo.
        let pos = |g: char, n: char| fila[usize::from(g == 'f') + 2 * usize::from(n == 'p')];
        let mut b: Vec<String> = vec![];
        if n != dn {
            // Cambia el nombre o cambia el artículo: no se sabe cuál es la errata.
            let otro = if dn == 'p' { plural(x.lx, w) } else { singular(x.lx, w) };
            if let Some(q) = otro {
                // «Muchos persona»: el género de «persona» se sabe aunque también sea verbo.
                b.push(format!("{} {q}", pos(if doble { e.genero.filter(|_| col < 2 || dn == 'p').unwrap_or(g) } else { g }, dn)));
            }
        }
        if !pos(g, n).is_empty() {
            b.push(format!("{} {w}", pos(g, n)));
        }
        let msg = if n == dn { format!("«{w}» es {}.", if g == 'f' { "femenino" } else { "masculino" }) } else { "El artículo y el nombre no concuerdan en número.".into() };
        if !b.is_empty() {
            x.pon(o, i, j + 1, ARTICULO, msg, &b.iter().map(String::as_str).collect::<Vec<_>>());
        }
        return;
    }
    // «Mis amigo», «dos casa», «mi amigos».
    let pide = if en(d, "mis tus sus dos tres cuatro cinco seis siete ocho nueve diez") { 'p' } else if en(d, "mi tu cada") { 's' } else { return };
    if e.numero.is_some_and(|n| n != pide) && !(w.ends_with('s') && pide == 'p') && !(d == "cada") && !en(x.ant(i, 1), "las los y número capítulo artículo") && !(x.ant(i, 1) == "a" && !en(d, "mis tus sus")) {
        let q = if pide == 'p' { plural(x.lx, w) } else { singular(x.lx, w) };
        let mut b: Vec<String> = q.map(|q| format!("{d} {q}")).into_iter().collect();
        match d {
            "mis" | "tus" | "sus" => b.insert(if w == "vez" || x.es(j + 1, "mayor menor mejor peor pequeño pequeña favorito favorita nuevo nueva") { 0 } else { b.len() }, format!("{} {w}", &d[..2])),
            "mi" | "tu" => b.push(format!("{d}s {w}")),
            _ => {}
        }
        if !b.is_empty() {
            x.pon(o, i, j + 1, ARTICULO, format!("«{d}» y «{w}» no concuerdan en número."), &b.iter().map(String::as_str).collect::<Vec<_>>());
        }
    }
}

/// «Las casas blanco»: un artículo, un nombre y un adjetivo seguidos, sin nada antes que pudiera llevarse el adjetivo.
fn adjetivo(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let k = if x.es(i + 2, "muy tan más") { i + 3 } else { i + 2 };
    if !x.llana(i + 1) || !x.llana(k) || !x.acaba(k + 1) && !x.es(k + 1, "y que de en con para por a") {
        return;
    }
    let Some(col) = DET[..7].iter().find_map(|f| f.iter().position(|y| *y == x.b[i])) else { return };
    if i > 0 && !(x.f[i - 1].tipo == Tipo::Signo || en(x.ant(i, 1), "que pero si")) || en(x.ant(i, 1), "\" « ” » ,") {
        return;
    }
    let (Some(e), Some(a)) = (x.e(i + 1), x.e(k)) else { return };
    let (Some(cn), Some(ca)) = (x.c(i + 1), x.c(k)) else { return };
    let w = x.t(i + 1);
    if en(w, AMBOS) || en(w, A_TONICA) || !cn.solo(&["N"]) || !ca.solo(&["AM", "AF"]) || a.origen != Origen::Diccionario || a.frec < 6 {
        return;
    }
    let (Some(g), Some(n)) = (e.genero, e.numero) else { return };
    // El artículo confirma lo que se sabe del nombre.
    if (col < 2) != (n == 's') || (col % 2 == 1) != (g == 'f') && !sin_tilde(w).trim_start_matches('h').starts_with('a') {
        return;
    }
    let (ag, an) = (if ca.nombre.contains("AF") { 'f' } else { 'm' }, if ca.nombre.contains("AMS") || ca.nombre.contains("AFS") { 's' } else { 'p' });
    if ca.nombre.contains('/') || ag == g && an == n || en(x.t(k), "solo mismo sólo demasiado") {
        return;
    }
    // Un número distinto solo cuenta si no sigue otro nombre: «los sectores público y privado».
    if an != n && x.es(k + 1, "y") {
        return;
    }
    let r = x.t(k).trim_end_matches('s');
    let Some(raiz) = r.strip_suffix(['a', 'o']) else { return };
    let bien = format!("{raiz}{}{}", if g == 'f' { "a" } else { "o" }, if n == 'p' { "s" } else { "" });
    // «Maduro», «lleno» o «limpio» pueden ser verbo o decir cómo queda la cosa.
    let verbo = ["ar", "er", "ir"].iter().any(|t| x.lx.busca(&format!("{raiz}{t}")).is_some());
    if !verbo && x.lx.busca(&bien).is_some() {
        x.pon(o, k, k + 1, ADJETIVO, format!("No concuerda con «{w}»."), &[&bien]);
    }
}

/// Tercera persona del plural a singular: dicen → dice, llegaron → llegó.
fn a_singular(lx: &Lexico, w: &str) -> Option<String> {
    let fijo = [("son", "es"), ("fueron", "fue"), ("están", "está"), ("van", "va"), ("han", "ha"), ("dan", "da"), ("hicieron", "hizo"), ("dijeron", "dijo"), ("tuvieron", "tuvo"), ("quieren", "quiere"), ("eran", "era")];
    if let Some(f) = fijo.iter().find(|f| f.0 == w) {
        return Some(f.1.into());
    }
    let vale = |s: String| lx.clase(&s).is_some_and(|c| c.verbo > 0 && c.tiene("V")).then_some(s);
    if let Some(r) = w.strip_suffix("aron") {
        return vale(format!("{r}ó"));
    }
    if let Some(r) = w.strip_suffix("ieron") {
        return vale(format!("{r}ió"));
    }
    if let Some(r) = w.strip_suffix("rán") {
        return vale(format!("{r}rá"));
    }
    w.strip_suffix('n').and_then(|r| vale(r.into()))
}

/// «Yo tiene», «nosotros va», «la gente dicen».
fn sujeto(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    if x.b[i] == "gente" && x.ant(i, 1) == "la" && x.abre(i - 1) && x.ant(i - 1, 1) != "que" {
        let j = if x.es(i + 1, "se no me te le les nos") { i + 2 } else { i + 1 };
        if x.llana(j) && x.c(j).is_some_and(|c| c.verbo == 2 && c.nombre.split('/').all(|p| p.ends_with("3P"))) && let Some(b) = a_singular(x.lx, x.t(j)) {
            x.pon(o, j, j + 1, SUJETO, "«La gente» es singular: el verbo también.", &[&b]);
        }
        return;
    }
    // «Me gusta los perros».
    if x.b[i] == "gusta" && en(x.ant(i, 1), "me te le nos os les") && x.es(i + 1, "los las mis tus sus estos estas esos esas") && x.palabra(i + 2) && !x.es(i + 2, "días lunes martes miércoles jueves viernes sábados domingos noches tardes mañanas veces fines dos tres que de meses años semanas veranos inviernos otoños primaveras vacaciones ratos momentos") && x.c(i + 2).is_some_and(|c| c.tiene("N")) && !x.c(i + 2).is_some_and(|c| c.verbo == 2) {
        x.pon(o, i, i + 1, SUJETO, "Lo que gusta es plural: el verbo también.", &["gustan"]);
        return;
    }
    let per: &[&str] = match x.b[i].as_str() {
        "yo" => &["1S"],
        "tú" => &["2S"],
        "nosotros" | "nosotras" => &["1P"],
        "ellos" | "ellas" | "ustedes" => &["3P"],
        "él" | "ella" | "usted" => &["3S"],
        _ => return,
    };
    if !x.abre(i) || en(x.ant(i, 1), "y o ni") {
        return;
    }
    let mut j = i + 1;
    while x.es(j, "no me te se le les lo la los las nos ya nunca siempre también") && j < i + 4 {
        j += 1;
    }
    let Some(c) = x.c(j) else { return };
    // «Yo, hace dos años», «más que nosotros sabe nadie».
    if en(x.t(j), "hace hacía hay había puede") || en(x.t(j), "es era creo supongo imagino pienso") && en(x.t(j + 1), "que un una") || x.ant(i, 1) == "que" && en(x.ant(i, 2), "más menos igual mismo lo antes después") || x.b[i].to_lowercase() == "tú" && en(x.t(j), "piensa mira sigue deja calla espera imagina tranquilízate") {
        return;
    }
    if !x.llana(j) || c.verbo != 2 || x.e(j).is_none_or(|e| e.origen != Origen::Diccionario || e.frec < 6) {
        return;
    }
    // En el imperfecto, el condicional y el subjuntivo, «yo» y «él» comparten forma.
    let mal = c.nombre.split('/').all(|p| {
        let f = &p[p.len().saturating_sub(2)..];
        let comun = p.starts_with("VIIm") || p.starts_with("VC") || p.starts_with("VS");
        p.starts_with("VI") && !p.starts_with("VI-") && !per.contains(&f) && !(comun && f == "3S" && per[0] == "1S")
    });
    // Formas que valen para varias personas y la tabla no recoge todas.
    if !mal || per[0] == "2S" && x.t(j).ends_with('s') || x.lx.busca(x.t(j)).is_some_and(|e| e.origen == Origen::Regional) {
        return;
    }
    let bien = conjuga(x.lx, x.t(j), per[0]);
    if let Some(b) = bien {
        x.pon(o, j, j + 1, SUJETO, format!("El verbo no concuerda con «{}».", x.b[i]), &[&b]);
    }
}

/// La misma forma en otra persona, solo para los verbos más corrientes: si no se sabe, no se avisa.
fn conjuga(lx: &Lexico, w: &str, per: &str) -> Option<String> {
    const T: &[[&str; 5]] = &[
        ["tengo", "tienes", "tiene", "tenemos", "tienen"],
        ["voy", "vas", "va", "vamos", "van"],
        ["soy", "eres", "es", "somos", "son"],
        ["estoy", "estás", "está", "estamos", "están"],
        ["he", "has", "ha", "hemos", "han"],
        ["quiero", "quieres", "quiere", "queremos", "quieren"],
        ["puedo", "puedes", "puede", "podemos", "pueden"],
        ["hago", "haces", "hace", "hacemos", "hacen"],
        ["digo", "dices", "dice", "decimos", "dicen"],
        ["sé", "sabes", "sabe", "sabemos", "saben"],
        ["veo", "ves", "ve", "vemos", "ven"],
        ["vengo", "vienes", "viene", "venimos", "vienen"],
        ["pongo", "pones", "pone", "ponemos", "ponen"],
        ["salgo", "sales", "sale", "salimos", "salen"],
        ["fui", "fuiste", "fue", "fuimos", "fueron"],
        ["tuve", "tuviste", "tuvo", "tuvimos", "tuvieron"],
        ["hice", "hiciste", "hizo", "hicimos", "hicieron"],
        ["dije", "dijiste", "dijo", "dijimos", "dijeron"],
        ["estuve", "estuviste", "estuvo", "estuvimos", "estuvieron"],
        ["era", "eras", "era", "éramos", "eran"],
        ["tenía", "tenías", "tenía", "teníamos", "tenían"],
        ["estaba", "estabas", "estaba", "estábamos", "estaban"],
        ["había", "habías", "había", "habíamos", "habían"],
        ["iba", "ibas", "iba", "íbamos", "iban"],
        ["creo", "crees", "cree", "creemos", "creen"],
        ["pienso", "piensas", "piensa", "pensamos", "piensan"],
        ["necesito", "necesitas", "necesita", "necesitamos", "necesitan"],
        ["trabajo", "trabajas", "trabaja", "trabajamos", "trabajan"],
        ["vivo", "vives", "vive", "vivimos", "viven"],
        ["debo", "debes", "debe", "debemos", "deben"],
    ];
    let p = match per {
        "1S" => 0,
        "2S" => 1,
        "3S" => 2,
        "1P" => 3,
        _ => 4,
    };
    if let Some(f) = T.iter().find(|f| f.contains(&w)) {
        return Some(f[p].to_string()).filter(|b| b != w);
    }
    match p {
        2 => a_singular(lx, w),
        4 => {
            let b = format!("{w}n");
            (lx.clase(w).is_some_and(|c| c.nombre.ends_with("3S")) && lx.clase(&b).is_some_and(|c| c.verbo == 2)).then_some(b)
        }
        _ => None,
    }
}

const CUANTOS: &str = "muchos muchas pocos pocas varios varias algunos algunas unos unas tantos tantas demasiados demasiadas bastantes dos tres cuatro cinco seis siete ocho nueve diez cientos miles";

/// «Habían muchas personas», «hubieron problemas», «hacen dos años que».
fn haber(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let w = x.b[i].as_str();
    let cosa = |j: usize| {
        x.es(j, CUANTOS) && !(x.es(j, "uno unos unas") && x.c(j + 1).is_some_and(|c| c.verbal))
            || x.f.get(j).is_some_and(|f| f.tipo == Tipo::Cifra) && x.palabra(j + 1)
            || x.llana(j) && x.c(j).is_some_and(|c| c.nombre == "NMP" || c.nombre == "NFP") && x.e(j).is_some_and(|e| e.numero == Some('p') && e.frec > 5)
    };
    // «Habían dos de ellos comido» no existe, pero «los que habían, dos…» sí: se pide que siga enseguida.
    let par = [("habían", "había"), ("hubieron", "hubo"), ("habrán", "habrá"), ("habrían", "habría"), ("hayan", "haya"), ("hubieran", "hubiera"), ("hubiesen", "hubiese")];
    if let Some((_, b)) = par.iter().find(|p| p.0 == w) {
        if cosa(i + 1) && !en(x.ant(i, 1), "se les nos los las lo") && !x.c(i + 1).is_some_and(|c| c.verbal) {
            x.pon(o, i, i + 1, HABER, "«Haber», cuando indica que algo existe u ocurre, va siempre en singular.", &[b]);
        }
        if x.es(i + 1, "habido") {
            x.pon(o, i, i + 1, HABER, "«Haber», cuando indica que algo existe u ocurre, va siempre en singular.", &[b]);
        }
    }
    if w == "han" && x.es(i + 1, "habido") && x.t(i + 2) != "de" {
        x.pon(o, i, i + 1, HABER, "«Haber», cuando indica que algo existe u ocurre, va siempre en singular.", &["ha"]);
    }
    let aux = [("pueden", "puede"), ("deben", "debe"), ("podrían", "podría"), ("deberían", "debería"), ("podían", "podía"), ("suelen", "suele"), ("tienen", "tiene")];
    if let Some((_, b)) = aux.iter().find(|p| p.0 == w) {
        let j = i + 1 + usize::from(x.es(i + 1, "de que"));
        if x.es(j, "haber") && cosa(j + 1) && !x.c(j + 1).is_some_and(|c| c.verbal) {
            x.pon(o, i, i + 1, HABER, "Con «haber» impersonal, el verbo que lo acompaña va en singular.", &[b]);
        }
    }
    if en(w, "van iban") && x.es(i + 1, "a") && x.es(i + 2, "haber") && cosa(i + 3) {
        x.pon(o, i, i + 1, HABER, "Con «haber» impersonal, el verbo que lo acompaña va en singular.", &[if w == "van" { "va" } else { "iba" }]);
    }
    if en(w, "hacen hacían") && x.abre(i) && (x.es(i + 1, CUANTOS) || x.f.get(i + 1).is_some_and(|f| f.tipo == Tipo::Cifra)) && x.es(i + 2, "años días meses semanas horas siglos minutos") && (x.es(i + 3, "que") || x.acaba(i + 3)) {
        x.pon(o, i, i + 1, HABER, "«Hacer», cuando mide el tiempo, va siempre en singular.", &[if w == "hacen" { "hace" } else { "hacía" }]);
    }
    if w == "habemos" && (x.es(i + 1, "muchos muchas pocos pocas varios varias algunos algunas quienes personas gente dos tres cuatro") || x.acaba(i + 1)) {
        x.pon(o, i, i + 1, HABER, "En la lengua culta se dice «somos» o «hay».", &["somos", "hay"]);
    }
}

/// «Pienso de que…» y «me di cuenta que…».
fn deque(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let w = sin_tilde(&x.b[i]);
    if en(&w, "problema verdad caso hecho idea cosa tema realidad pasa") && x.es(i + 1, "es era") && x.es(i + 2, "de") && x.es(i + 3, "que") {
        x.pon(o, i + 2, i + 4, DEQUE, "Aquí sobra «de»: «es que».", &["que"]);
        return;
    }
    if x.es(i + 1, "de") && x.es(i + 2, "que") {
        const V: &[&str] = &["creo", "crees", "cree", "creemos", "creen", "creia", "creian", "crei", "creyo", "piensa", "piensas", "piensan", "pensamos", "pensaba", "pensaban", "pense", "opino", "opinas", "opina", "opinan", "opinamos", "dijo", "dije", "dijeron", "dijiste", "dice", "dices", "dicen", "digo", "decia", "decian", "considero", "considera", "consideran", "consideramos", "supongo", "supone", "suponen", "suponemos", "afirma", "afirmo", "afirman", "afirmaron", "parece", "parecia", "parecio", "resulta", "resulto", "imagino", "imaginate", "espero", "esperamos", "comento", "comentaron", "manifesto", "sostiene", "sostienen", "indico"];
        let nominal = en(x.ant(i, 1), "el la un una lo del al su mi de");
        if V.contains(&w.as_str()) && !nominal || w == "pienso" && en(x.ant(i, 1), "yo no") || w == "pienso" && i == 0 {
            // «Se cree de que» sí, pero «qué dice de que no vengas» no.
            if !x.b[..i].iter().any(|t| en(t, "qué quién cómo nada algo")) {
                x.pon(o, i + 1, i + 3, DEQUE, format!("«{}» no lleva «de» delante de «que».", x.b[i]), &["que"]);
            }
        }
        return;
    }
    if !x.es(i + 1, "que") {
        return;
    }
    let falta = match w.as_str() {
        "cuenta" => {
            let j = i.wrapping_sub(1);
            i > 1 && en(&sin_tilde(x.t(j)), "doy das da damos dan di dio diste dimos dieron daba daban dando dar darme darte darse dado dare dara daria") && (en(x.ant(j, 1), "me te se nos he ha has han hemos") || x.t(j).starts_with("dar") && x.t(j).len() > 3)
        }
        "pesar" => x.ant(i, 1) == "a",
        "seguro" | "segura" | "seguros" | "convencido" | "convencida" | "convencidos" => en(&sin_tilde(x.ant(i, 1)), "estoy estas esta estamos estan estaba"),
        "acuerdo" => en(x.ant(i, 1), "me") && i > 0,
        "alegro" => x.ant(i, 1) == "me",
        "duda" => x.ant(i, 1) == "cabe",
        _ => false,
    };
    if falta && !en(x.t(i + 2), "me") | en(&w, "cuenta pesar duda seguro segura acuerdo alegro") {
        x.pon(o, i + 1, i + 2, DEQUE, "Aquí falta «de»: «de que».", &["de que"]);
    }
}

/// «De el coche» → «del coche»; «a el» → «al» o «a él».
fn contraccion(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    // «Que le de el alta» es «le dé».
    if x.b[i] == "de" && en(x.ant(i, 1), "le les me te se nos os") {
        return;
    }
    if !en(&x.b[i], "a de") || i > 0 && empieza_mayuscula(&x.f[i].txt) || i + 1 >= x.f.len() || x.f[i + 1].txt != "el" || !x.f[i + 1].sep {
        return;
    }
    let nombre = x.llana(i + 2) && x.c(i + 2).is_some_and(|c| c.tiene("N") || c.tiene("A")) && x.c(i + 2).is_none_or(|c| c.verbo == 0);
    if nombre || en(x.t(i + 2), "que cual") {
        let b = if x.b[i] == "a" { "al" } else { "del" };
        x.pon(o, i, i + 2, CONTRACCION, format!("«{} el» se contrae en «{b}».", x.b[i]), &[b]);
    }
}

/// «Padre y hijo» → «e hijo»; «siete o ocho» → «u ocho».
fn enlace(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let Some(s) = x.f.get(i + 1) else { return };
    let k = sin_tilde(x.t(i + 1));
    if x.f[i].txt == "y" && i > 0 && x.palabra(i + 1) && !x.muda[i + 1] {
        let sin_h = k.strip_prefix('h').unwrap_or(&k);
        let diptongo = ["ia", "ie", "io", "iu"].iter().any(|d| sin_h.starts_with(d)) || k == "i";
        let conocida = x.e(i + 1).is_some_and(|e| matches!(e.origen, Origen::Diccionario | Origen::Regional | Origen::Unimorph)) || x.lx.busca(&s.txt).is_some_and(|e| e.origen == Origen::Diccionario);
        // La hache de Hitler o Hillary se aspira.
        let ajena = k.starts_with('h') && empieza_mayuscula(&s.txt);
        if sin_h.starts_with('i') && !ajena && !diptongo && conocida && !es_sigla(&s.txt) {
            x.pon(o, i, i + 1, ENLACE, "Delante del sonido i se usa «e».", &["e"]);
        }
    }
    if x.f[i].txt == "e" && x.palabra(i + 1) && k.starts_with("hie") && x.llana(i + 1) {
        x.pon(o, i, i + 1, ENLACE, "Delante de «hie» se usa «y».", &["y"]);
    }
    if x.f[i].txt == "o" && i > 0 && !x.es(i.wrapping_sub(1), ", (") {
        let sin_h = k.strip_prefix('h').unwrap_or(&k);
        let letra = x.palabra(i + 1) && sin_h.starts_with('o') && !["hobb", "hock", "holl", "holdi", "home"].iter().any(|p| k.starts_with(p)) && k.chars().count() > 1 && x.e(i + 1).is_some() && !es_sigla(&s.txt) && !x.muda[i + 1];
        let cifra = s.tipo == Tipo::Cifra && !s.txt.contains([',', '.', ':']) && (s.txt.starts_with('8') || s.txt == "11") && x.f[i - 1].tipo == Tipo::Cifra;
        if letra || cifra {
            x.pon(o, i, i + 1, ENLACE, "Delante del sonido o se usa «u».", &["u"]);
        }
    }
}

/// «La primer vez» → «la primera vez».
fn ordinal(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let bien = match x.b[i].as_str() {
        "primer" => "primera",
        "tercer" => "tercera",
        _ => return,
    };
    if x.llana(i + 1) && x.e(i + 1).is_some_and(|e| e.genero == Some('f') && e.origen == Origen::Diccionario) && !en(x.t(i + 1), A_TONICA) && !en(x.ant(i, 1), "el un este ese del al") {
        x.pon(o, i, i + 1, ORDINAL, format!("Delante de un nombre femenino se dice «{bien}»."), &[bien]);
    }
}

/// «De de», «que que».
fn repetida(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    const L: &str = "de la el los las en y que a un una con por se su del al lo es pero le me te esta ha son mi tu nos si cuando porque está este";
    if en(&x.b[i], L) && x.b.get(i + 1) == Some(&x.b[i]) && x.b.get(i + 2) != Some(&x.b[i]) && x.ant(i, 1) != x.b[i] && !empieza_mayuscula(&x.f[i + 1].txt) && x.f[i + 1].sep {
        // «La que que…» o «de que que…» pueden ser intencionados; «nos nos» también (nosotros nos).
        if x.b[i] == "si" || x.b[i] == "es" && x.ant(i, 1) == "que" || x.b[i] == "este" {
            return;
        }
        let w = x.f[i].txt.clone();
        x.pon(o, i, i + 2, REPETIDA, format!("«{}» está repetido.", x.b[i]), &[&w]);
    }
}

const MES: &str = "enero febrero marzo abril mayo junio julio agosto septiembre setiembre octubre noviembre diciembre";
const DIA: &str = "lunes martes miércoles jueves viernes sábado domingo";

/// «15 de Enero de 2020», «el Lunes por la tarde».
fn meses(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    if i == 0 || !empieza_mayuscula(&x.f[i].txt) || es_sigla(&x.f[i].txt) {
        return;
    }
    let cap = |j: usize| x.f.get(j).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt));
    let w = x.b[i].clone();
    let mes = en(&w, MES) && i > 1 && x.ant(i, 1) == "de" && x.f[i - 2].tipo == Tipo::Cifra && x.es(i + 1, "de del") && x.f.get(i + 2).is_some_and(|f| f.tipo == Tipo::Cifra && f.txt.len() == 4) && !(i > 2 && cap(i - 3));
    let dia = en(&w, DIA) && en(x.ant(i, 1), "el los este próximo pasado cada") && !cap(i + 1) && !(i > 1 && cap(i - 2)) && (x.acaba(i + 1) || x.es(i + 1, "por en a de que y próximo pasado siguiente") || x.f.get(i + 1).is_some_and(|f| f.tipo == Tipo::Cifra)) && !(x.es(i + 1, "de") && cap(i + 2));
    // «Viajamos en Enero», «el Lunes viajamos»: nada más en mayúsculas al lado.
    let sola = !cap(i + 1) && !(i > 1 && cap(i - 1)) && !x.f.iter().filter(|f| f.palabra()).all(|f| empieza_mayuscula(&f.txt));
    let mes = mes || sola && en(&w, "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre") && (en(x.ant(i, 1), "en desde hasta") || en(x.ant(i, 1), "de a") && i > 1 && x.f[i - 2].tipo == Tipo::Cifra) && !(x.es(i + 1, "de del") && !x.f.get(i + 2).is_some_and(|f| f.tipo == Tipo::Cifra));
    let dia = dia || sola && en(&w, DIA) && en(x.ant(i, 1), "el los este próximo pasado cada") && !x.es(i + 1, "santo santa negro de") && (i == 1 || x.llana(i - 2)) && x.c(i + 1).is_some_and(|c| c.verbo > 0);
    if mes || dia {
        o.push(Hallazgo { ini: x.f[i].ini, fin: x.f[i].fin, regla: MESES, mensaje: "Los meses y los días de la semana se escriben con minúscula.".into(), propuestas: vec![w] });
    }
}

/// «Detrás mío» → «detrás de mí».
fn posesivo(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    if !en(&x.b[i], "detrás delante encima debajo cerca enfrente lejos") {
        return;
    }
    let b = match x.t(i + 1) {
        "mío" | "mía" => "de mí",
        "tuyo" | "tuya" => "de ti",
        "suyo" | "suya" => "de él",
        "nuestro" | "nuestra" if x.acaba(i + 2) => "de nosotros",
        _ => return,
    };
    x.pon(o, i, i + 2, POSESIVO, "En la lengua culta se prefiere «de» y el pronombre.", &[&format!("{} {b}", x.b[i])]);
}

const PREGUNTA: &str = "que quien quienes como cuando donde adonde cual cuales cuanto cuanta cuantos cuantas";
const SALUDO: &str = "hola buenas oye oiga mira bueno pues y pero perdon perdona disculpa disculpe gracias entonces ok vale ah ay eh uy bien claro no si ya che oigan chicos amigos señor señora por";

/// Signos de apertura, espacios junto a los signos, puntos de más y mayúscula tras punto. Mira el párrafo entero.
pub fn puntuacion(letras: &[char], f: &[Ficha], muda: &[bool]) -> Vec<Hallazgo> {
    let mut o = vec![];
    let sig = |i: usize| f.get(i).map_or("", |x| x.txt.as_str());
    let signo = |i: usize| f.get(i).is_some_and(|x| x.tipo == Tipo::Signo);
    // Signos de apertura.
    let (mut desde, mut abierto) = (0usize, false);
    for i in 0..f.len() {
        match f[i].txt.as_str() {
            "¿" | "¡" => abierto = true,
            "." | "…" if !abierto && (i + 1 == f.len() || f[i + 1].sep) && !(i > 0 && f[i].es(".") && es_abreviatura(&f[i - 1].txt) && f[i - 1].palabra()) => desde = i + 1,
            "\"" | "“" | "«" | "(" | ":" | "—" if !abierto => desde = i + 1,
            "?" | "!" => {
                if i > 0 && matches!(sig(i - 1), "?" | "!") {
                    desde = i + 1;
                    continue;
                }
                let palabras: Vec<usize> = (desde..i).filter(|j| f[*j].palabra()).collect();
                let mudas = palabras.iter().filter(|j| muda[**j]).count();
                // «El disco Riot!, de Paramore», «n! veces»: si la frase sigue, el signo suele ser de un título o de una fórmula.
                let sigue = f.get(i + 1).is_some_and(|x| x.es(",") || x.palabra() && x.txt.starts_with(char::is_lowercase));
                let ajeno = sigue && f[i].es("!") && i > 0 && (palabras.len() > 3 || f[i - 1].fin - f[i - 1].ini == 1 || i > 1 && palabras.len() > 1 && empieza_mayuscula(&f[i - 1].txt));
                if !abierto && !ajeno && !palabras.is_empty() && mudas * 3 <= palabras.len() && (!f[i].sep || f.get(i + 1).is_none_or(|s| s.sep && empieza_mayuscula(&s.txt)) && palabras.len() > 1 && palabras.last().is_some_and(|p| f[*p].fin - f[*p].ini > 1)) {
                    let a = apertura(f, desde, i);
                    if !muda[a] {
                        let s = if f[i].es("?") { '¿' } else { '¡' };
                        let mut propuestas = vec![format!("{s}{}", f[a].txt)];
                        // «Porque no me contestas?» casi siempre quería ser «¿Por qué…?».
                        if s == '¿' && f[a].txt.eq_ignore_ascii_case("porque") {
                            propuestas.insert(0, format!("¿{}", como(&f[a].txt, "por qué")));
                        }
                        o.push(Hallazgo { ini: f[a].ini, fin: f[a].fin, regla: APERTURA, mensaje: format!("Falta el signo de apertura «{s}»."), propuestas });
                    }
                }
                abierto = false;
                desde = i + 1;
            }
            _ => {}
        }
    }
    for i in 0..f.len() {
        let t = f[i].txt.as_str();
        // Punto detrás de ? o !
        if t == "." && i > 0 && matches!(sig(i - 1), "?" | "!") && !f[i].sep && !matches!(sig(i + 1), "." | "?" | "!") {
            o.push(Hallazgo { ini: f[i - 1].ini, fin: f[i].fin, regla: SIGNO_DOBLE, mensaje: format!("«{}» ya cierra la frase: sobra el punto.", sig(i - 1)), propuestas: vec![sig(i - 1).into()] });
        }
        // Espacio delante de un signo que cierra: «hola ,Ana».
        if i > 0 && f[i].sep && matches!(t, "," | ";" | "?" | "!" | ".") && f[i - 1].fin < f[i].ini && !signo(i - 1) && f[i - 1].tipo != Tipo::Intocable {
            let pega = f.get(i + 1).is_some_and(|x| !x.sep);
            let sigue = f.get(i + 1);
            // «.com», «;)», «... » y las cifras sueltas no cuentan.
            let vale = match sigue {
                None => true,
                Some(x) if x.sep => true,
                Some(x) => x.palabra() && t != ".",
            };
            let blanco = f[i].ini - f[i - 1].fin == 1 && letras[f[i - 1].fin] == ' ';
            if vale && blanco && !(matches!(t, "?" | "!") && f[i - 1].fin > 0 && letras[f[i - 1].fin - 1] == '?') {
                o.push(Hallazgo { ini: f[i - 1].fin, fin: f[i].fin, regla: ESPACIOS, mensaje: format!("Sobra el espacio delante de «{t}»."), propuestas: vec![format!("{t}{}", if pega && !matches!(t, "?" | "!") { " " } else { "" })] });
            }
        }
        // Falta el espacio detrás: «hola,Ana», «Llegó.Se fue».
        if let Some(s) = f.get(i + 1).filter(|s| !s.sep && s.palabra()) && i > 0 && f[i - 1].palabra() && !f[i].sep && f[i - 1].fin - f[i - 1].ini > 1 {
            let largo = s.fin - s.ini;
            let falta = match t {
                "," | ";" => largo > 1 || s.es("y") || s.es("o"),
                "." => largo > 1 && empieza_mayuscula(&s.txt) && !es_sigla(&s.txt) && f[i - 1].fin - f[i - 1].ini > 2 && f[i - 1].txt.chars().all(char::is_lowercase),
                "?" | "!" => largo > 1 && empieza_mayuscula(&s.txt),
                ":" => largo > 3 && f[i - 1].fin - f[i - 1].ini > 3,
                _ => false,
            };
            if falta && !muda[i + 1] {
                o.push(Hallazgo { ini: f[i].ini, fin: f[i].fin, regla: ESPACIOS, mensaje: format!("Falta un espacio detrás de «{t}»."), propuestas: vec![format!("{t} ")] });
            }
        }
        // Espacio detrás de un signo que abre: «¿ Cómo».
        if matches!(t, "¿" | "¡" | "(") && f.get(i + 1).is_some_and(|s| s.sep && s.palabra()) && f[i + 1].ini - f[i].fin == 1 {
            o.push(Hallazgo { ini: f[i].ini, fin: f[i + 1].ini, regla: ESPACIOS, mensaje: format!("Sobra el espacio detrás de «{t}»."), propuestas: vec![t.into()] });
        }
        // Minúscula después de punto, si la persona usa mayúsculas al empezar.
        // «Warner Bros. había», «Texas Air Corp. compró»: el punto es de una abreviatura.
        let razon = |j: usize| empieza_mayuscula(&f[j].txt) && f[j].fin - f[j].ini < 6 && f[j - 1].palabra() && empieza_mayuscula(&f[j - 1].txt);
        if t == "." && i > 1 && f[i - 1].palabra() && !razon(i - 1) && !f[i].sep && f[i - 1].fin - f[i - 1].ini > 3 && !es_abreviatura(&f[i - 1].txt) && !muda[i - 1] {
            let ini = (0..i).rev().take_while(|j| !matches!(f[*j].txt.as_str(), "." | "?" | "!" | "…" | "...")).last();
            if let (Some(a), Some(s)) = (ini, f.get(i + 1)) && empieza_mayuscula(&f[a].txt) && s.sep && s.palabra() && s.txt.chars().all(|c| !c.is_uppercase()) && !muda[i + 1] && s.fin - s.ini > 1 {
                o.push(Hallazgo { ini: s.ini, fin: s.fin, regla: MAYUSCULA, mensaje: "Después de punto se escribe mayúscula.".into(), propuestas: vec![mayuscula(&s.txt)] });
            }
        }
        if i > 0 && f[i].ini - f[i - 1].fin == 2 && letras[f[i - 1].fin] == ' ' && letras[f[i - 1].fin + 1] == ' ' && f[i].tipo != Tipo::Intocable && f[i - 1].tipo != Tipo::Intocable {
            o.push(Hallazgo { ini: f[i - 1].fin, fin: f[i].ini, regla: DOBLE_ESPACIO, mensaje: "Hay dos espacios seguidos.".into(), propuestas: vec![" ".into()] });
        }
    }
    o
}

/// Delante de qué ficha va el signo de apertura.
fn apertura(f: &[Ficha], desde: usize, cierra: usize) -> usize {
    let k = |i: usize| sin_tilde(&f[i].txt.to_lowercase());
    let primera = (desde..cierra).find(|i| f[*i].palabra() || f[*i].tipo == Tipo::Cifra).unwrap_or(desde);
    // «Hola, cómo estás?»: la pregunta empieza detrás de la última coma que va seguida de una palabra interrogativa.
    let prep = |i: usize| en(&k(i), "a de en por para con desde hasta");
    for i in (primera + 1..cierra).rev() {
        if f[i - 1].txt == "," && f[i].palabra() {
            let j = if prep(i) && i + 1 < cierra { i + 1 } else { i };
            if en(&k(j), PREGUNTA) && (k(j) != "que" && k(j) != "como" && k(j) != "cuando" && k(j) != "donde" || f[j].txt.to_lowercase() != k(j) || i - primera <= 4) {
                return i;
            }
        }
    }
    // «Hola como estas?»
    if en(&k(primera), "hola buenas oye mira bueno pues") && primera + 1 < cierra && f[primera + 1].palabra() && en(&k(primera + 1), PREGUNTA) {
        return primera + 1;
    }
    // «Bueno, vienes?», «Ana, vienes?»
    let mut a = primera;
    while let Some(c) = (a..cierra).find(|i| f[*i].txt == ",") {
        let corto = c - a <= 3 && (en(&k(a), SALUDO) || c - a == 1 && empieza_mayuscula(&f[a].txt) && a > desde.max(primera));
        if !corto || c + 1 >= cierra || !f[c + 1].palabra() {
            break;
        }
        a = c + 1;
    }
    a
}

