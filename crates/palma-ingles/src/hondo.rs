//! La revisión a fondo del inglés con su modelo pequeño. El modelo corre aparte: aquí se le preparan las frases y se entiende lo que contesta.
use crate::cambios::*;
use crate::{Aviso, HUECO, distancia};
use palma_core::hondo::POR_PALABRA;
use palma_core::patrones::Patrones;
use palma_core::texto::{Ficha, Tipo};
use palma_core::texto_ingles::{fichas, tramos};
use std::collections::HashSet;

/// Una frase que espera al modelo.
pub struct Frase {
    /// Lo que se le enseña: con lo que ya se sabe corregir, corregido.
    pub palabras: Vec<String>,
    /// Dónde está cada una, en letras del trozo.
    pub sitios: Vec<(usize, usize)>,
    /// De qué palabras se puede decir algo.
    pub mira: Vec<bool>,
}

/// Lo seguro que tiene que estar el modelo para decirlo.
pub const SEGURO: f32 = 0.7;
/// Lo que se pide de más para decir que una palabra va por otra: es donde más se equivoca.
const PALABRA: f32 = 0.1;
/// Y para cambiar una mayúscula en medio de la frase, que casi siempre es la de un nombre.
const FIRME: f32 = 0.95;

/// Las palabras enteras: «don't» y «John's» son una.
pub fn enteras(f: Vec<Ficha>) -> Vec<Ficha> {
    let mut o: Vec<Ficha> = vec![];
    for x in f {
        match o.last_mut() {
            Some(u) if u.fin == x.ini && u.tipo == Tipo::Palabra && (x.txt == "n't" || x.txt.len() > 1 && x.txt.starts_with('\'')) => {
                u.fin = x.fin;
                u.txt.push_str(&x.txt);
            }
            _ => o.push(x),
        }
    }
    o
}

/// Las frases de un trozo que merece la pena leer, con lo que ya se sabe de ellas puesto.
pub fn frases(l: &[char], d: &Patrones, avisos: &[Aviso], buenas: &HashSet<String>) -> Vec<Frase> {
    let mut o = vec![];
    for (a, b) in tramos(l) {
        let f = enteras(fichas(l, a, b, |w| d.conoce(w)));
        // Un título, un elemento de una lista o dos palabras sueltas no son una frase.
        if f.iter().filter(|x| x.tipo == Tipo::Palabra).count() < 3 {
            continue;
        }
        let mut r = Frase { palabras: vec![], sitios: vec![], mira: vec![] };
        for x in f {
            let mut txt = x.txt;
            let mut mira = x.tipo != Tipo::Intocable && !txt.contains(HUECO) && !buenas.contains(&txt.to_lowercase());
            for a in avisos.iter().filter(|a| x.ini < a.fin && a.ini < x.fin) {
                mira = false;
                if (a.ini, a.fin) == (x.ini, x.fin) && let Some(p) = a.propuestas.first().filter(|p| p.chars().all(|c| c.is_alphabetic() || c == '\'')) {
                    txt = p.clone();
                }
            }
            r.palabras.push(txt);
            r.sitios.push((x.ini, x.fin));
            r.mira.push(mira);
        }
        o.push(r);
    }
    o
}

struct Idea {
    de: usize,
    a: usize,
    regla: &'static str,
    mensaje: String,
    propuestas: Vec<String>,
    p: f32,
}

fn encaja(w: &str) -> String {
    format!("In this sentence, “{w}” seems to fit better.")
}

/// Los grupos a los que pertenece cada regla del modelo: apagado el grupo, calla.
pub const REGLAS: [(&str, &str); 8] = [
    ("en:ModelAgreement", "en-gramatica"),
    ("en:ModelVerbForm", "en-gramatica"),
    ("en:ModelMissingWord", "en-gramatica"),
    ("en:ModelExtraWord", "en-gramatica"),
    ("en:ModelWord", "en-confusiones"),
    ("en:ModelApostrophe", "en-confusiones"),
    ("en:ModelSpacing", "en-ortografia"),
    ("en:ModelCapital", "en-mayuscula"),
];

/// Detrás de estas, «that» lleva subjuntivo.
const MANDA: &str = "important essential vital crucial imperative necessary suggest insist recommend demand propose request require ask urge";

const NO_PLURAL: &str = "informations advices furnitures equipments homeworks knowledges softwares researches evidences";

/// Lo que en inglés británico está bien dicho, aunque a otros les extrañe: «the team play», «the data are», «different to».
pub fn britanico(palabras: &[String], i: usize, nueva: &str) -> bool {
    let b = palabras[i].to_lowercase();
    let n = nueva.to_lowercase();
    let concuerda = matches!((b.as_str(), n.as_str()), ("are", "is") | ("is", "are") | ("were", "was") | ("was", "were") | ("have", "has") | ("has", "have") | ("do", "does") | ("does", "do") | ("they", "it") | ("their", "its") | ("its", "their") | ("who", "which") | ("which", "who") | ("don't", "doesn't") | ("doesn't", "don't"))
        || format!("{b}s") == n || format!("{n}s") == b || format!("{b}es") == n || format!("{n}es") == b;
    let colectivo = |w: &str| COLECTIVOS.split(' ').any(|c| c == w);
    // Entre el colectivo y el verbo cabe una oración entera: «the committee, which met on Monday, have agreed».
    if concuerda && palabras[..i].iter().any(|w| colectivo(&w.to_lowercase())) {
        return true;
    }
    // El subjuntivo: «if that be so», «be it now or later», «it is important that he show up».
    if b == "be" && (i == 0 || palabras.get(i + 1).is_some_and(|w| w == "it") || palabras[..i].iter().rev().take(5).any(|w| matches!(w.to_lowercase().as_str(), "if" | "that" | "whether" | "lest" | "may" | "let"))) {
        return true;
    }
    if concuerda && (palabras[..i].iter().rev().take(5).any(|w| w.eq_ignore_ascii_case("that")) && palabras[..i].iter().any(|w| MANDA.split(' ').any(|m| w.to_lowercase().starts_with(m)))) {
        return true;
    }
    let previa = i.checked_sub(1).map(|j| palabras[j].to_lowercase()).unwrap_or_default();
    // «At the weekend», «at weekends».
    let finde = b == "at" && n == "on" && palabras[i + 1..].iter().take(2).any(|w| w.to_lowercase().starts_with("weekend"));
    finde || matches!((previa.as_str(), b.as_str(), n.as_str()), ("different", "to" | "from" | "than", "to" | "from" | "than"))
        || matches!((b.as_str(), n.as_str()), ("learnt", "learned") | ("burnt", "burned") | ("dreamt", "dreamed") | ("spelt", "spelled") | ("spoilt", "spoiled") | ("got", "gotten") | ("less", "fewer") | ("towards", "toward") | ("whilst", "while") | ("amongst", "among") | ("me", "I") | ("I", "me") | ("who", "whom") | ("till", "until") | ("humane", "human"))
        || (b.as_str(), n.as_str()) == ("later", "latter") && palabras.get(i + 1).is_some_and(|w| w == "of")
        || b == "worst" && palabras.get(i + 1).is_some_and(|w| w == "off")
        || n == "gotten"
}

/// Lo que dice el modelo de una frase. `cerca`: palabras corrientes que se parecen a otra.
pub fn avisos(d: &Patrones, corrientes: &HashSet<&str>, l: &[char], f: &Frase, r: &[f32], seguro: f32, cerca: impl Fn(&str) -> Vec<String>) -> Vec<(Aviso, f32)> {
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
        // “Common to many people”: “to” is right there.
        if b == "to" && i > 0 && "common unique familiar known important useful available specific due similar equal thanks according related".split(' ').any(|x| f.palabras[i - 1].eq_ignore_ascii_case(x)) {
            continue;
        }
        let primera = !f.palabras[..i].iter().any(|x| x.contains(char::is_alphanumeric));
        let mut pon = |de: usize, a: usize, regla: &'static str, mensaje: String, propuestas: Vec<String>, p: f32| {
            if !propuestas.is_empty() {
                let p = if regla == "en:ModelWord" { p - PALABRA } else { p };
                if p < seguro {
                    return;
                }
                ideas.push(Idea { de, a, regla, mensaje, propuestas, p });
            }
        };
        let alargada = b.chars().zip(b.chars().skip(1)).zip(b.chars().skip(2)).any(|((x, y), z)| x == y && y == z);
        let alta = |j: Option<usize>| j.and_then(|j| f.palabras.get(j)).is_some_and(|x| x.starts_with(char::is_uppercase) && x != "I");
        let suelta = |j: Option<usize>| j.and_then(|j| f.palabras.get(j)).is_none_or(|x| !x.starts_with(char::is_alphabetic) || d.conoce(&x.to_lowercase()));
        let (antes, luego) = (i.checked_sub(1), Some(i + 1));
        // En medio de la frase, con mayúscula, suele ser un nombre: de él solo se dice si sobra la mayúscula.
        let nombre = !primera && w.starts_with(char::is_uppercase) && w != "I" && !w.starts_with("I'");
        let vistas = |l: Vec<String>| l.iter().filter(|q| !britanico(&f.palabras, i, q) && !NO_PLURAL.split(' ').any(|x| x == q.as_str())).map(|q| viste(c, w, q)).filter(|q| q != w).take(3).collect::<Vec<_>>();
        if p >= seguro && palabra(i) && !alargada {
            use Cambio::*;
            match CAMBIOS.get(c) {
                // «Baden Baden», «the East West label»: dos nombres seguidos no sobran.
                Some(Quita) if !(nombre && (alta(antes) || alta(luego))) => {
                    let sube = |q: &str| if primera { palma_core::letras::mayuscula(q) } else { q.to_string() };
                    if palabra(i + 1) && f.mira[i + 1] {
                        pon(i, i + 1, "en:ModelExtraWord", format!("“{w}” does not seem to belong here."), vec![sube(&f.palabras[i + 1])], p);
                    } else if i > 0 && palabra(i - 1) && f.mira[i - 1] {
                        pon(i - 1, i, "en:ModelExtraWord", format!("“{w}” does not seem to belong here."), vec![f.palabras[i - 1].clone()], p);
                    }
                }
                // En medio de la frase, de «federal» o «program» no se dice: con mayúscula solo van en el nombre de algo.
                Some(Alta) if !w.starts_with(char::is_uppercase) && (primera || !d.conoce(&b) && p >= FIRME && suelta(antes) && suelta(luego)) => {
                    let m = if primera { "A sentence starts with a capital letter." } else { "Names start with a capital letter." };
                    if !primera || crate::hondo::empieza_frase(l, f.sitios[i].0) {
                        pon(i, i, "en:ModelCapital", m.into(), vec![palma_core::letras::mayuscula(w)], p);
                    }
                }
                // Junto a otra mayúscula o a un guion es parte de un nombre o de un título.
                Some(Baja) if b != w && w != "I" && p >= FIRME && !(alta(antes) && i > 1) && !alta(luego) && ![antes, luego].iter().any(|j| j.and_then(|j| f.palabras.get(j)).is_some_and(|x| x == "-")) => pon(i, i, "en:ModelCapital", "This word does not seem to need a capital letter.".into(), vec![b.clone()], p),
                Some(k @ (ConS | SinS)) if !nombre => {
                    let q = vistas(aplica(d, *k, &b));
                    let m = q.first().map_or(String::new(), |q| encaja(q));
                    pon(i, i, "en:ModelAgreement", m, q, p);
                }
                Some(k @ (Pasado | Participio | Ing | Base)) if !nombre => {
                    let q = vistas(aplica(d, *k, &b));
                    let m = q.first().map_or(String::new(), |q| encaja(q));
                    pon(i, i, "en:ModelVerbForm", m, q, p);
                }
                // «Formerly industrial cities», «strongly basic»: delante de un adjetivo, el adverbio está bien.
                Some(Adjetivo) if f.palabras.get(i + 1).is_some_and(|x| d.lee_palabra(&x.to_lowercase()).iter().any(|e| e.1.starts_with("JJ") || e.1 == "VBN")) => {}
                Some(k @ (Adverbio | Adjetivo)) if !nombre => {
                    let q = vistas(aplica(d, *k, &b));
                    let m = q.first().map_or(String::new(), |q| encaja(q));
                    pon(i, i, "en:ModelWord", m, q, p);
                }
                Some(k @ (Apostrofo | SinApostrofo)) => {
                    let q = vistas(aplica(d, *k, &b));
                    let m = if *k == Apostrofo { "This seems to be a possessive, which takes an apostrophe." } else { "A plural does not take an apostrophe." };
                    pon(i, i, "en:ModelApostrophe", m.into(), q, p);
                }
                Some(Parte) if !nombre => {
                    if let Some(q) = parte(&b, corrientes) {
                        pon(i, i, "en:ModelSpacing", "Here these seem to be two words.".into(), vec![viste(c, w, &q)], p);
                    }
                }
                Some(Parecida) if !nombre => {
                    let q = vistas(grupo(&b).into_iter().map(String::from).collect());
                    let m = q.first().map_or(String::new(), |q| encaja(q));
                    pon(i, i, "en:ModelWord", m, q, p);
                }
                // Una palabra poco corriente suele estar ahí por algo: «stent», «folate».
                Some(Otra) if !nombre && (corrientes.contains(b.as_str()) || p >= FIRME) => {
                    let q = vistas(cerca(&b));
                    pon(i, i, "en:ModelWord", format!("“{w}” is a word, but it does not seem to fit here."), q, p);
                }
                Some(_) => {}
                None if !nombre => {
                    if let Some(q) = FIJAS.get(c - CAMBIOS.len()) {
                        let q = vistas(vec![(*q).to_string()]);
                        let m = q.first().map_or(String::new(), |q| encaja(q));
                        let verbo = "is are was were be been being am have has had having do does did done";
                        let regla = if verbo.split(' ').any(|v| v == b) && q.first().is_some_and(|q| verbo.split(' ').any(|v| v.eq_ignore_ascii_case(q))) { "en:ModelAgreement" } else { "en:ModelWord" };
                        pon(i, i, regla, m, q, p);
                    }
                }
                None => {}
            }
        }
        if falta > 0 && pf >= seguro && palabra(i) && let Some(q) = FALTAN.get(falta) {
            if *q == "+" {
                if i > 0 && palabra(i - 1) && f.mira[i - 1] {
                    let junta = format!("{}{b}", f.palabras[i - 1]);
                    if d.conoce(&junta.to_lowercase()) {
                        pon(i - 1, i, "en:ModelSpacing", "Here this seems to be a single word.".into(), vec![junta], pf);
                    }
                }
            } else {
                let (q, w) = if primera { (palma_core::letras::mayuscula(q), if w == "I" || w.starts_with("I'") || nombre { w.to_string() } else { b.clone() }) } else { ((*q).to_string(), w.to_string()) };
                pon(i, i, "en:ModelMissingWord", format!("“{}” seems to be missing here.", q.to_lowercase()), vec![format!("{q} {w}")], pf);
            }
        }
    }
    // Donde chocan dos, la que más segura está.
    ideas.sort_by(|a, b| b.p.total_cmp(&a.p));
    let curva = l.contains(&'’');
    let mut o: Vec<(Aviso, f32)> = vec![];
    for x in ideas {
        let (ini, fin) = (f.sitios[x.de].0, f.sitios[x.a].1);
        if o.iter().any(|a| ini < a.0.fin && a.0.ini < fin) {
            continue;
        }
        let clase = REGLAS.iter().find(|y| y.0 == x.regla).and_then(|y| crate::GRUPOS.iter().find(|g| g.0 == y.1)).map_or("gramatica", |g| g.1);
        let propuestas = x.propuestas.into_iter().map(|p| if curva { p.replace('\'', "’") } else { p }).collect();
        o.push((Aviso { ini, fin, regla: x.regla.into(), clase, mensaje: x.mensaje, propuestas, tambien: vec![] }, x.p));
    }
    o.sort_by_key(|a| a.0.ini);
    o
}

/// Si lo que empieza ahí empieza de verdad una frase, y no un renglón de una lista o de un poema.
fn empieza_frase(l: &[char], ini: usize) -> bool {
    let antes = l[..ini].iter().collect::<String>();
    let antes = antes.trim_end_matches(|c: char| c.is_whitespace() || "\"'“‘(".contains(c));
    // «Well... maybe», «2s. 6d. a pint», «5 per cent. of it»: ese punto no acaba la frase.
    let ultima = antes.trim_end_matches('.').rsplit(char::is_whitespace).next().unwrap_or("");
    antes.ends_with('.') && !antes.ends_with("..") && !ultima.contains(|c: char| c.is_ascii_digit()) && ultima != "cent" && palma_core::texto_ingles::acaba_frase(&l[..ini])
}

/// Palabras muy corrientes a una letra o dos de otra.
pub fn cerca(w: &str, corrientes: &HashSet<&str>) -> Vec<String> {
    let a: Vec<char> = w.chars().collect();
    let tope = if a.len() < 5 { 1 } else { 2 };
    let mut l: Vec<(usize, &str)> = corrientes.iter().filter(|x| x.len().abs_diff(w.len()) <= tope && x.len() > 1 && **x != w).map(|x| (distancia(&a, &x.chars().collect::<Vec<_>>()), *x)).filter(|x| x.0 <= tope).collect();
    l.sort();
    l.truncate(3);
    l.into_iter().map(|x| x.1.to_string()).collect()
}

#[cfg(test)]
mod prueba {
    use crate::Ingles;
    use crate::cambios::*;
    use super::SEGURO;

    fn motor() -> Ingles {
        let mut g = Ingles::nuevo("GB");
        g.completa(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/languagetool-en.dat")).unwrap()).unwrap();
        g.ajusta("", "GB");
        g
    }
    /// Lo que se diría de un texto si el modelo contestara eso: en qué palabra, qué cambio y qué falta delante.
    fn dice(g: &mut Ingles, texto: &str, dichos: &[(&str, usize, usize)]) -> Vec<(String, String, String)> {
        g.hondo_empieza();
        g.hondo_prepara(texto, &[], "");
        let l: Vec<char> = texto.chars().collect();
        let mut o = vec![];
        for (i, f) in g.frases_hondas().lines().enumerate() {
            let r: Vec<f32> = f.split(' ').flat_map(|w| {
                let d = dichos.iter().find(|x| x.0 == w).map_or((0, 0), |x| (x.1, x.2));
                [d.0 as f32, 0.97, 0.0, 0.02, d.1 as f32, 0.97]
            }).collect();
            o.extend(g.hondos(i, &r, SEGURO).into_iter().map(|(a, _)| (a.regla, l[a.ini..a.fin].iter().collect(), a.propuestas.join("|"))));
        }
        o
    }
    fn fija(w: &str) -> usize {
        CAMBIOS.len() + FIJAS.iter().position(|x| *x == w).unwrap()
    }
    fn falta(w: &str) -> usize {
        FALTAN.iter().position(|x| *x == w).unwrap()
    }
    fn uno(g: &mut Ingles, texto: &str, d: (&str, usize, usize)) -> (String, String, String) {
        let v = dice(g, texto, &[d]);
        assert_eq!(v.len(), 1, "{texto}: {v:?}");
        v.into_iter().next().unwrap()
    }

    #[test]
    fn entiende_lo_que_contesta() {
        let mut g = motor();
        let t = |r: &str, w: &str, p: &str| (r.to_string(), w.to_string(), p.to_string());
        for (texto, d, bien) in [
            ("Yesterday we walk along the river with him.", ("walk", Cambio::Pasado as usize, 0), t("en:ModelVerbForm", "walk", "walked")),
            ("Her brother live in a small village near Leeds.", ("live", Cambio::ConS as usize, 0), t("en:ModelAgreement", "live", "lives")),
            ("We talked about to the new plan for an hour.", ("to", Cambio::Quita as usize, 0), t("en:ModelExtraWord", "to the", "the")),
            ("She gave me advice in how to write it.", ("in", fija("on"), 0), t("en:ModelWord", "in", "on")),
            ("They went to station early in the morning.", ("station", 0, falta("the")), t("en:ModelMissingWord", "station", "the station")),
            ("Bought a red car and drove it home.", ("Bought", 0, falta("it")), t("en:ModelMissingWord", "Bought", "It bought")),
            ("My dogs tail was under the table.", ("dogs", Cambio::Apostrofo as usize, 0), t("en:ModelApostrophe", "dogs", "dog's|dogs'")),
        ] {
            assert_eq!(uno(&mut g, texto, d), bien, "{texto}");
        }
    }

    #[test]
    fn respeta_el_ingles_britanico() {
        let mut g = motor();
        for (texto, d) in [
            ("The team play every Sunday in the park.", ("play", Cambio::ConS as usize, 0)),
            ("The team are playing well this season.", ("are", fija("is"), 0)),
            ("The data are clear on this point.", ("are", fija("is"), 0)),
            ("The data were collected over three years.", ("were", fija("was"), 0)),
            ("The government have decided to wait until spring.", ("have", fija("has"), 0)),
            ("The team that lost are training again today.", ("are", fija("is"), 0)),
            ("The committee, which met on Monday, have agreed on it.", ("have", fija("has"), 0)),
            ("My house is different to yours in every way.", ("to", fija("from"), 0)),
            ("We are going out at the weekend with friends.", ("at", fija("on"), 0)),
            ("If that be so, we must begin again.", ("be", fija("is"), 0)),
            ("It is important that he show up on time.", ("show", Cambio::ConS as usize, 0)),
            ("They help those who are worst off.", ("worst", Cambio::Parecida as usize, 0)),
            ("I learnt to swim when I was seven.", ("learnt", Cambio::Pasado as usize, 0)),
        ] {
            assert_eq!(dice(&mut g, texto, &[d]), vec![], "{texto}");
        }
    }

    #[test]
    fn calla_donde_no_debe_hablar() {
        let mut g = motor();
        let t = "Yesterday we walk along the river with him.";
        // Una regla o un grupo apagados.
        for x in ["en:ModelVerbForm", "en-gramatica"] {
            g.ajusta(x, "GB");
            assert_eq!(dice(&mut g, t, &[("walk", Cambio::Pasado as usize, 0)]), vec![], "{x}");
        }
        g.ajusta("", "GB");
        // Nombres repetidos, títulos, puntos suspensivos y chelines.
        for (t, d) in [
            ("They live in the town of Baden Baden now.", ("Baden", Cambio::Quita as usize, 0)),
            ("We read The Long Goodbye in class.", ("Long", Cambio::Baja as usize, 0)),
            ("I waited for hours... then she came home.", ("then", Cambio::Alta as usize, 0)),
            ("It cost them 7d. a pint at the time.", ("a", Cambio::Alta as usize, 0)),
            ("It is a formerly industrial city by the lake.", ("formerly", Cambio::Adjetivo as usize, 0)),
        ] {
            assert_eq!(dice(&mut g, t, &[d]), vec![], "{t}");
        }
        // Una respuesta que no es de esta frase.
        g.hondo_empieza();
        g.hondo_prepara(t, &[], "");
        assert!(g.hondos(0, &[1.0, 0.9], SEGURO).is_empty());
        assert!(g.hondos(7, &[], SEGURO).is_empty());
        // Un nombre, dos palabras sueltas y una palabra del diccionario de la persona.
        assert_eq!(dice(&mut g, "Then we saw Walker near the river.", &[("Walker", Cambio::ConS as usize, 0)]), vec![]);
        g.hondo_empieza();
        g.hondo_prepara("Red car", &[], "");
        assert_eq!(g.frases_hondas(), "");
    }
}
