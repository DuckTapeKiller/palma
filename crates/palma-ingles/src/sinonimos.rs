//! Los sinónimos ingleses, en la forma que pide la frase: «walked» da «strolled», y «a house», «an abode».
//! Los grupos salen de Open English WordNet y de Moby (`datos/sinonimos-en`), y las formas, del diccionario de LanguageTool.
use crate::{Ingles, Lee, SALTO, cadena, variante};
use harper_core::spell::Dictionary;
use harper_core::{Dialect, Document, TokenKind};
use harper_pos_utils::UPOS;
use palma_core::letras::como;
use palma_core::patrones::Patrones;
use std::collections::HashSet;

/// Los que se enseñan como mucho.
const TOPE: usize = 48;
/// Palabras que arman la frase: no tienen sinónimos que valgan.
const DE_LA_FRASE: &str = "a an the be is am are was were been being have has had having do does did will would can could may might must shall should of to in on at by for with from and or but if not no nor as than that this these those i you he she it we they me him her us them my your his its our their mine yours hers ours theirs who whom whose which what there most more less least born";
/// Formas que el diccionario trae y nadie escribe así: el pasado de «pen» es «penned».
const RARAS: &str = "pent abode forbid bespake spake gat";
const MODALES: &str = "to will would can could may might must shall should don't didn't doesn't won't can't couldn't wouldn't shouldn't not";
/// Tras estos verbos va un adjetivo: «she looked tired».
const COPULAS: &str = "be is am are was were been being feel feels felt look looks looked seem seems seemed become becomes became get gets got stay stays stayed sound sounds sounded taste tastes tasted smell smells smelled grow grew remain remains remained turn turned go went";
const TIENE: &str = "have has had having 've 'd be is am are was were been being 's 're get gets got getting";
/// Partículas que casi siempre van con el verbo, y las que también pueden empezar otra cosa: «went on the bus».
const CON_EL_VERBO: &str = "up out off away back apart together aside ahead forward after for";
const DUDOSAS: &str = "in on down over along around about through";

fn en(w: &str, l: &str) -> bool {
    !w.is_empty() && l.split(' ').any(|x| x == w)
}

/// Cómo puede escribirse en Gran Bretaña una palabra americana: «realize», «color», «signaled», «center», «catalog».
fn britanicas(w: &str) -> Vec<String> {
    let mut o = vec![];
    for (a, b) in [("ize", "ise"), ("izes", "ises"), ("ized", "ised"), ("izing", "ising"), ("aled", "alled"), ("eled", "elled"), ("aling", "alling"), ("eling", "elling"), ("log", "logue"), ("logs", "logues"), ("ter", "tre"), ("ters", "tres"), ("ense", "ence"), ("enses", "ences")] {
        // «Meter» y «later» no son «metre» ni «latre»: de estas, solo las que se sabe.
        let vale = match a {
            "ter" | "ters" => en(w, "center centers theater theaters"),
            "ense" | "enses" => en(w, "defense defenses offense offenses"),
            "aled" | "eled" | "aling" | "eling" => !en(w, "healed sealed heeled peeled reeled keeled kneeled steeled wheeled dealing healing sealing stealing feeling heeling kneeling peeling reeling wheeling concealed concealing revealed revealing appealed appealing repealed repealing paralleled paralleling"),
            _ => true,
        };
        if vale && let Some(r) = w.strip_suffix(a).filter(|r| r.len() > 2) {
            o.push(format!("{r}{b}"));
        }
    }
    for r in "favor color labor humor honor neighbor harbor ardor vapor savor flavor rumor tumor odor splendor vigor rigor candor clamor parlor valor armor behavior endeavor fervor rancor glamor".split(' ') {
        if w.contains(r) {
            o.push(w.replace(r, &format!("{}our", &r[..r.len() - 2])));
        }
    }
    for (a, b) in [("gray", "grey"), ("mold", "mould"), ("smolder", "smoulder"), ("plow", "plough"), ("skillful", "skilful"), ("willful", "wilful"), ("fulfill", "fulfil"), ("jewelry", "jewellery"), ("grueling", "gruelling"), ("marvelous", "marvellous")] {
        if w.starts_with(a) {
            o.push(w.replacen(a, b, 1));
        }
    }
    o
}

/// Las sílabas, a ojo: las vocales que no van juntas, sin la «e» del final.
fn silabas(w: &str) -> usize {
    let v: Vec<bool> = w.strip_suffix('e').unwrap_or(w).chars().map(|c| "aeiouy".contains(c)).collect();
    v.iter().enumerate().filter(|(i, x)| **x && (*i == 0 || !v[i - 1])).count().max(1)
}

/// Si empieza por un sonido de vocal: «an hour», «a union».
fn suena_vocal(w: &str) -> bool {
    let empieza = |l: &str| l.split(' ').any(|p| w.starts_with(p));
    if empieza("hour honest honor honour heir") {
        return true;
    }
    w.starts_with(['a', 'e', 'i', 'o', 'u']) && !(empieza("eu ewe one once uni use usa usu ute uti ubiq uran ufo") && !empieza("unin unim unid uneasy"))
}

/// El contenido de `sinonimos-en.txt`, que va por orden alfabético.
pub struct Sinonimos {
    texto: String,
    lineas: Vec<u32>,
}

impl Sinonimos {
    pub fn lee(texto: String) -> Self {
        let mut lineas = vec![];
        let mut i = 0;
        for l in texto.split_inclusive('\n') {
            lineas.push(i as u32);
            i += l.len();
        }
        Sinonimos { texto, lineas }
    }
    fn linea(&self, i: usize) -> &str {
        self.texto[self.lineas[i] as usize..].lines().next().unwrap_or("")
    }
    /// Los grupos de una palabra en una clase: n, v, a o r.
    fn de(&self, w: &str, clase: &str) -> Vec<Vec<&str>> {
        let clave = |i: usize| self.linea(i).split('\t').next().unwrap_or("");
        let (mut a, mut b) = (0, self.lineas.len());
        while a < b {
            let m = (a + b) / 2;
            if clave(m) < w { a = m + 1 } else { b = m }
        }
        (a..self.lineas.len()).take_while(|i| clave(*i) == w).map(|i| self.linea(i).split('\t').skip(1).collect::<Vec<_>>()).find(|c| c[0] == clase).map_or(vec![], |c| c[1..].iter().map(|g| g.split('|').collect()).collect())
    }
}

/// Una palabra de la frase, en letras.
struct Palabra {
    ini: usize,
    fin: usize,
    txt: String,
    clase: Option<&'static str>,
}

/// Lo que se pone en lugar de las letras `ini..fin`.
#[derive(Clone, Debug, PartialEq)]
pub struct Opcion {
    pub ini: usize,
    pub fin: usize,
    pub texto: String,
}

fn clase_de(etiqueta: &str) -> &'static str {
    match etiqueta.get(..2) {
        Some("NN") => "n",
        Some("VB") => "v",
        Some("JJ") => "a",
        Some("RB") => "r",
        _ => "",
    }
}

impl Ingles {
    /// La palabra que hay en la letra `sitio` (o que acaba en ella), con su lugar, y sus sinónimos por sentidos.
    pub fn sinonimos_en(&self, texto: &str, l: &[char], sitio: usize) -> Option<(Opcion, Vec<Vec<Opcion>>)> {
        let doc = Document::new(texto, &Lee, &self.dic);
        let ps: Vec<Palabra> = doc.tokens().filter_map(|t| {
            let TokenKind::Word(m) = &t.kind else { return None };
            let clase = m.as_ref().and_then(|m| m.pos_tag).and_then(|u| match u {
                UPOS::NOUN | UPOS::PROPN => Some("n"),
                UPOS::VERB | UPOS::AUX => Some("v"),
                UPOS::ADJ => Some("a"),
                UPOS::ADV => Some("r"),
                _ => None,
            });
            Some(Palabra { ini: t.span.start, fin: t.span.end, txt: l[t.span.start..t.span.end].iter().collect::<String>().to_lowercase().replace('’', "'"), clase })
        }).collect();
        let i = ps.iter().position(|p| p.ini <= sitio && sitio <= p.fin)?;
        let p = &ps[i];
        // «The house's roof»: cambia la casa, y el apóstrofo se queda.
        let (w, fin) = p.txt.strip_suffix("'s").map_or((p.txt.as_str(), p.fin), |w| (w, p.fin - 2));
        let escrito: String = l[p.ini..fin].iter().collect();
        let nada = Opcion { ini: p.ini, fin, texto: escrito.clone() };
        let (Some(s), Some(r)) = (&self.sinonimos, &self.reglas) else { return Some((nada, vec![])) };
        if en(w, DE_LA_FRASE) || w.contains('\'') {
            return Some((nada, vec![]));
        }
        let d = &r.0;
        let junto = |a: usize, b: usize| ps.get(a).zip(ps.get(b)).is_some_and(|(x, y)| l[x.fin..y.ini] == [' ']);
        let antes = |n: usize| if n <= i && (i - n..i).all(|k| junto(k, k + 1)) { ps[i - n].txt.as_str() } else { "" };
        let sigue = |n: usize| if (i..i + n).all(|k| junto(k, k + 1)) { ps[i + n].txt.as_str() } else { "" };

        // Qué puede ser la palabra: de cuál viene y en qué forma está.
        let mut lecturas: Vec<(String, String)> = d.lee_palabra(w).into_iter().filter(|x| !clase_de(&x.1).is_empty()).collect();
        for (c, e) in [("a", "JJ"), ("n", "NN"), ("r", "RB")] {
            if !lecturas.iter().any(|x| x.0 == w && clase_de(&x.1) == c) && !s.de(w, c).is_empty() {
                lecturas.push((w.into(), e.into()));
            }
        }
        // «Put» se escribe igual en presente y en pasado: «he put on his coat».
        if ["VB", "VBD"].iter().all(|e| lecturas.iter().any(|x| x.1 == *e)) && !en(antes(1), MODALES) && !antes(1).is_empty() {
            lecturas.retain(|x| x.1 != "VB" && x.1 != "VBP");
        }
        // «Walked» es pasado o participio: lo dice lo que lleva delante.
        if ["VBD", "VBN"].iter().all(|e| lecturas.iter().any(|x| x.1 == *e)) {
            let auxiliar = (1..4).map(antes).take_while(|a| !a.is_empty()).find(|a| !(a.ends_with("ly") || en(a, "not never just already also always ever been still only n't")));
            let participio = auxiliar.is_some_and(|a| en(a, TIENE) || en(a, "by the a an") || ["'ve", "'re", "'s", "n't", "'d"].iter().any(|f| a.ends_with(f) && !a.starts_with("did"))) || en(antes(1), "been being");
            lecturas.retain(|x| x.1 != if participio { "VBD" } else { "VBN" });
        }
        // «Found» es de «find», y no de «found», si no va detrás de «to» o «will».
        let modal = en(antes(1), MODALES);
        if !modal && let Some(x) = crate::cambios::LEMAS.iter().find(|x| x.0 == w) && lecturas.iter().any(|y| y.0 == x.1 && clase_de(&y.1) == "v") {
            lecturas.retain(|y| clase_de(&y.1) != "v" || y.0 == x.1);
        }
        // «Faster» es también «more quickly».
        for (a, r) in [("JJR", "RBR"), ("JJS", "RBS"), ("JJ", "RB")] {
            if let Some(x) = lecturas.iter().find(|x| x.1 == a && !s.de(&x.0, "r").is_empty()).filter(|_| !lecturas.iter().any(|x| x.1 == r)) {
                let x = (x.0.clone(), r.to_string());
                lecturas.push(x);
            }
        }
        if modal && lecturas.iter().any(|x| x.1 == "VB") {
            lecturas.retain(|x| x.1 == "VB" || en(antes(1), "to") && clase_de(&x.1) != "v");
        }
        lecturas.retain(|x| x.1 != "VBP" || !lecturas_tiene(d, w, "VB"));
        let hay = |c: &str| lecturas.iter().any(|x| clase_de(&x.1) == c && (!s.de(&x.0, c).is_empty() || !s.de(w, c).is_empty()));
        let clase_en = |k: Option<&Palabra>| k.and_then(|k| k.clase);
        let (previa, otra) = (clase_en(ps.get(i.wrapping_sub(1)).filter(|_| !antes(1).is_empty())), clase_en(ps.get(i + 1).filter(|_| !sigue(1).is_empty())));
        // «This shows that»: «this» va solo.
        let det = en(antes(1), "a an the my your his her its our their some any no every each") || p.clase == Some("n") && en(antes(1), "this that these those");
        // «A brave and honest man».
        let sin_mas = if en(sigue(1), "and or but") { !hay("a") } else { sigue(1).is_empty() || en(sigue(1), DE_LA_FRASE) || en(sigue(1), "last next yesterday today tomorrow every when while because so again now then") };
        let clases: Vec<&str> = if p.txt.ends_with("'s") || det && hay("n") && sin_mas {
            vec!["n"]
        } else if previa == Some("n") && hay("v") && en(sigue(1), "the a an my your his her its our their him me us them it") && !en(antes(1), MODALES) {
            // «The dog bit the postman».
            vec!["v"]
        } else if hay("a") && hay("r") && !en(antes(1), COPULAS) && (previa == Some("v") || en(antes(2), "i you he she it we they who") && d.lee_palabra(antes(1)).iter().any(|x| clase_de(&x.1) == "v")) && otra != Some("n") {
            vec!["r"]
        } else if hay("a") && p.clase != Some("a") && otra == Some("n") && !modal && (det || previa == Some("a") || p.clase == Some("n")) {
            // «A light meal», «a stone wall».
            if p.clase == Some("n") { vec!["a", "n"] } else { vec!["a"] }
        } else {
            p.clase.into_iter().collect()
        };
        // Si la clase está clara, las demás sobran.
        if clases.iter().any(|c| hay(c)) {
            lecturas.retain(|x| clases.contains(&clase_de(&x.1)));
            lecturas.sort_by_key(|x| clases.iter().position(|c| *c == clase_de(&x.1)));
        }

        let mut ya: HashSet<String> = HashSet::from([w.to_string()]);
        let mut o: Vec<Vec<Opcion>> = vec![];
        let mut palabra = nada;
        // «Gave up» es «surrendered», y no «gave» más «up».
        let suelta = sigue(1);
        let tras = sigue(2);
        let unida = en(suelta, CON_EL_VERBO) || en(suelta, DUDOSAS) && (tras.is_empty() || en(tras, "to with and but or when while before until") || d.lee_palabra(tras).iter().any(|x| x.1 == "VBG"));
        let frase = lecturas.iter().filter(|x| unida && clase_de(&x.1) == "v").find_map(|(lema, e)| {
            let g = s.de(&format!("{lema} {suelta}"), "v");
            (!g.is_empty()).then(|| (g, e.clone()))
        });
        let busca: Vec<(Vec<Vec<&str>>, String)> = if let Some(f) = frase {
            palabra.fin = ps[i + 1].fin;
            palabra.texto = l[palabra.ini..palabra.fin].iter().collect();
            vec![f]
        } else {
            lecturas.iter().map(|(lema, e)| {
                let c = clase_de(e);
                let g = s.de(lema, c);
                (if g.is_empty() || lema != w && c == "n" && !s.de(w, c).is_empty() { s.de(w, c) } else { g }, e.clone())
            }).collect()
        };
        let articulo = Some(antes(1)).filter(|a| en(a, "a an"));
        for (gs, e) in busca {
            for g in gs {
                let mut ops: Vec<Opcion> = vec![];
                for x in g {
                    if o.iter().map(Vec::len).sum::<usize>() + ops.len() == TOPE {
                        break;
                    }
                    let Some(t) = self.forma(d, x, &e, articulo.is_some()) else { continue };
                    let c: Vec<char> = t.chars().collect();
                    if ya.contains(&t) || variante(&w.chars().collect::<Vec<_>>(), &c) || ops.iter().any(|y| variante(&y.texto.chars().collect::<Vec<_>>(), &c)) {
                        continue;
                    }
                    ya.insert(t.clone());
                    let cambia = articulo.is_some_and(|a| suena_vocal(&t) == (a == "a"));
                    ops.push(if cambia {
                        let a = &ps[i - 1];
                        let nuevo = if articulo == Some("a") { "an" } else { "a" };
                        let escrito: String = l[a.ini..a.fin].iter().collect();
                        Opcion { ini: a.ini, fin: palabra.fin, texto: format!("{} {}", if escrito.starts_with('A') { palma_core::letras::mayuscula(nuevo) } else { nuevo.into() }, como(&palabra.texto, &t)) }
                    } else {
                        Opcion { ini: palabra.ini, fin: palabra.fin, texto: como(&palabra.texto, &t) }
                    });
                }
                if !ops.is_empty() {
                    o.push(ops);
                }
            }
        }
        // Los sentidos con un solo sinónimo van juntos, al final.
        let (solos, mut o): (Vec<_>, Vec<_>) = o.into_iter().partition(|g| g.len() == 1);
        if !solos.is_empty() {
            o.push(solos.into_iter().flatten().collect());
        }
        Some((palabra, o))
    }

    /// El sinónimo en la forma `e`, si la tiene y se escribe así en esta variedad del inglés.
    fn forma(&self, d: &Patrones, x: &str, e: &str, con_un: bool) -> Option<String> {
        let t = match clase_de(e) {
            "v" => {
                let (v, resto) = x.split_once(' ').map_or((x, ""), |(a, b)| (a, b));
                let f = if matches!(e, "VB" | "VBP") { v.to_string() } else { self.mejor(d.forma(v, e), v)? };
                if resto.is_empty() { f } else { format!("{f} {resto}") }
            }
            "n" => {
                // «Manner of walking» hace el plural en la primera palabra, y «star sign», en la última.
                let p: Vec<&str> = x.split(' ').collect();
                let k = p.iter().position(|y| en(y, "of in at to for from")).map_or(p.len(), |k| k.max(1)) - 1;
                let l = d.lee_palabra(p[k]);
                let sin_plural = !l.is_empty() && l.iter().filter(|y| y.1.starts_with("NN")).all(|y| y.1 == "NN:U" || y.1 == "NNS") && l.iter().any(|y| y.1.starts_with("NN"));
                if e == "NNS" {
                    if sin_plural {
                        return None;
                    }
                    let f = self.mejor(d.forma(p[k], "NNS"), p[k])?;
                    p.iter().enumerate().map(|(i, y)| if i == k { f.as_str() } else { y }).collect::<Vec<_>>().join(" ")
                } else if con_un && sin_plural {
                    return None;
                } else {
                    x.to_string()
                }
            }
            _ if matches!(e, "JJR" | "JJS" | "RBR" | "RBS") => {
                // «Lesser» ya compara, y «little» hace «less», que es otra cosa.
                if x == "little" || d.lee_palabra(x).iter().any(|y| matches!(y.1.as_str(), "JJR" | "JJS" | "RBR" | "RBS")) {
                    return None;
                }
                let f = if x.contains([' ', '-']) { None } else { self.mejor(d.forma(x, e), x).filter(|f| self.corrientes.contains(f.as_str()) || !x.ends_with("ed") && silabas(x) <= 1 + usize::from(x.ends_with('y'))) };
                f.unwrap_or_else(|| format!("{} {x}", if e.ends_with('R') { "more" } else { "most" }))
            }
            _ => x.to_string(),
        };
        // «Realize» se escribe así en América; en Gran Bretaña, casi siempre «realise».
        let t = if matches!(self.dialecto, Dialect::American | Dialect::Canadian) { t } else {
            t.split(' ').map(|w| {
                britanicas(w).into_iter().find(|s| d.conoce(s)).unwrap_or_else(|| w.into())
            }).collect::<Vec<_>>().join(" ")
        };
        t.split([' ', '-']).all(|w| self.se_escribe(w)).then_some(t)
    }

    /// Entre varias formas, la que se escribe en esta variedad y, de esas, la más corriente.
    fn mejor(&self, v: Vec<String>, lema: &str) -> Option<String> {
        v.into_iter().filter(|w| self.se_escribe(w) && !en(w, RARAS)).min_by_key(|w| (!self.corrientes.contains(w.as_str()), w.ends_with("ed") && w.len() > lema.len()))
    }

    /// Si vale en esta variedad del inglés y no es una grosería.
    fn se_escribe(&self, w: &str) -> bool {
        self.dic.get_word_metadata_str(w).is_none_or(|m| m.dialects.is_dialect_enabled(self.dialecto) && !m.is_swear())
    }

    /// Lo mismo, con los sitios del original, en JSON; nada si en `sitio` no hay una palabra de este trozo.
    pub(crate) fn sinonimos_json(&self, texto: &str, sitios: &[u32], sitio: u32) -> Option<String> {
        let l: Vec<char> = texto.chars().collect();
        let k = sitios.iter().position(|x| x & !SALTO == sitio).or_else(|| sitios.iter().position(|x| x & !SALTO == sitio.wrapping_sub(1)).map(|k| k + 1))?;
        let (w, gs) = self.sinonimos_en(texto, &l, k)?;
        // Solo se puede cambiar lo que en el original va seguido.
        let tramo = |o: &Opcion| {
            let s = &sitios[o.ini..o.fin];
            let junto = s.iter().all(|x| x & SALTO == 0) && s.windows(2).zip(&l[o.ini..]).all(|(p, c)| p[1] == p[0] + c.len_utf16() as u32);
            junto.then(|| (s[0], s[s.len() - 1] + l[o.fin - 1].len_utf16() as u32))
        };
        let (ini, fin) = tramo(&w)?;
        let mut o = format!("{{\"ini\":{ini},\"fin\":{fin},\"escrito\":");
        cadena(&mut o, &w.texto);
        o.push_str(",\"grupos\":[");
        let mut primero = true;
        for g in &gs {
            let v: Vec<String> = g.iter().filter_map(|x| {
                let (a, b) = tramo(x)?;
                let mut t = format!("{{\"ini\":{a},\"fin\":{b},\"texto\":");
                cadena(&mut t, &x.texto);
                t.push('}');
                Some(t)
            }).collect();
            if !v.is_empty() {
                o.push_str(if primero { "[" } else { ",[" });
                o.push_str(&v.join(","));
                o.push(']');
                primero = false;
            }
        }
        o.push_str("]}");
        Some(o)
    }
}

fn lecturas_tiene(d: &Patrones, w: &str, e: &str) -> bool {
    d.lee_palabra(w).iter().any(|x| x.1 == e)
}
