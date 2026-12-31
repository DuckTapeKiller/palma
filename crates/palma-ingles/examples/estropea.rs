//! Estropea frases inglesas bien escritas para que el revisor a fondo aprenda a arreglarlas.
//! cargo run --release -p palma-ingles --example estropea -- <languagetool-en.dat> <salida.tsv> <semilla> <textos=dialecto*veces>…
//! Salida, por línea: las palabras, la etiqueta de cada una y lo que falta delante de cada una.
use palma_core::contexto::mezcla;
use palma_core::letras::mayuscula;
use palma_core::patrones::Patrones;
use palma_core::texto::Tipo;
use palma_core::texto_ingles::{fichas, tramos};
use palma_ingles::Ingles;
use palma_ingles::cambios::*;
use palma_ingles::hondo::enteras;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::Write as _;

struct Azar(u64);
impl Azar {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mezcla(self.0)
    }
    fn p(&mut self, x: f64) -> bool {
        (self.n() >> 11) as f64 / (1u64 << 53) as f64 <= x && x > 0.0
    }
    fn de<'a, T>(&mut self, l: &'a [T]) -> &'a T {
        &l[(self.n() >> 8) as usize % l.len()]
    }
}

/// La buena, y por cuáles se escribe; las que van antes salen lo mismo que las demás.
const LIOS: &str = "its:it's,it's|it's:its|their:there,they're,there|there:their|they're:their,there|your:you're,you're|you're:your|we're:were,where|whose:who's|who's:whose|then:than|than:then,then,that|to:too,two|too:to,to|two:to|of:off,have|off:of|a:an|an:a,a|he:him,she|him:he,his|his:him,he's|she:her|they:them,their|them:they,their|we:us,our|us:we|I:me|my:me,mine|our:are,us|who:which,whom|which:who,witch,what|what:which,that|this:these,these|these:this,this,those|that:those,what|those:that,these|much:many|many:much,much|few:little,less|little:few|some:any|any:some|another:other,others|other:others,another|others:other,another|is:are,are,was,be|are:is,is,were,our|was:were,were,is|were:was,was,where,are|has:have,have,had,as|have:has,has,had,of|had:have,has|do:does,make|does:do,do|did:do,does|be:is,been,being|been:being,be|being:been|am:is,are|done:did|where:were,wear|when:where|while:wile,when|because:cause,becuase|since:for,from|during:while|between:among|through:threw,trough|very:much,vary|every:all,each|all:every|well:good|good:well|how:who|as:has,like|if:whether,it|or:of|so:to|no:know,not|not:no,now|more:most|most:more,almost|will:would,well|would:will,wood|could:can|can:could|with:whit,by,in|into:in,to|by:from,with|about:of,for,on|before:after|until:to,till|over:above|up:out|out:up|it:he,is,its|and:an|but:and|had:has";
const PREPS: &str = "in on at to for of from with by about into";
const SOBRAN: [&str; 18] = ["the", "the", "a", "to", "to", "of", "in", "is", "that", "for", "be", "are", "on", "it", "have", "was", "and", "with"];
const MODALES: &str = "can could will would shall should may might must can't couldn't won't wouldn't shouldn't mustn't don't doesn't didn't do does did to cannot";
const HABER: &str = "have has had haven't hasn't hadn't having i've you've we've they've";
const SER: &str = "is are was were am be been being isn't aren't wasn't weren't i'm he's she's it's we're they're you're that's";
const VARIOS: &str = "many several these those few two three four five six seven eight nine ten various both all different other some most numerous hundred thousand million of more these";
const UNO: &str = "a an this that each every one another either neither";
/// Compuestos que se escriben separados por error.
const JUNTAS: &str = "everything everyone everybody something someone somebody anything anyone anybody nothing nobody somewhere everywhere anywhere without within inside outside into onto however whatever whenever wherever whoever therefore throughout themselves himself herself itself myself yourself ourselves already although altogether always another maybe today tonight tomorrow sometimes meanwhile nevertheless furthermore homework weekend weekends birthday football basketball classroom classmates bedroom bathroom boyfriend girlfriend grandmother grandfather afternoon newspaper newspapers website websites understand understanding understood upstairs downstairs outdoor indoor airport breakfast lifestyle workplace workshop workers background feedback software hardware network keyboard online offline sunlight sunshine rainbow highlight headache notebook password playground policeman railway schoolwork seafood skateboard smartphone snowball spaceship toothbrush underground waterfall worldwide";

fn en(l: &str, w: &str) -> bool {
    l.split(' ').any(|x| x == w)
}

struct Pieza {
    bien: String,
    mal: Vec<String>,
    et: Vec<usize>,
    falta: usize,
}

fn palabra(t: &str) -> bool {
    t.starts_with(char::is_alphabetic)
}

fn errata(w: &str, z: &mut Azar) -> String {
    let mut c: Vec<char> = w.chars().collect();
    let i = z.n() as usize % c.len();
    match z.n() % 5 {
        0 => {
            c.remove(i);
        }
        1 if i + 1 < c.len() => c.swap(i, i + 1),
        2 => c.insert(i, c[i]),
        3 => c.insert(i, *z.de(&['a', 'e', 'o', 's', 'r', 'n', 'l', 'i', 't', 'h'])),
        _ => {
            const T: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
            if let Some((f, p)) = T.iter().find_map(|f| f.chars().position(|x| x == c[i]).map(|p| (f, p))) {
                let l: Vec<char> = f.chars().collect();
                c[i] = l[if p + 1 < l.len() && z.p(0.5) || p == 0 { p + 1 } else { p - 1 }];
            }
        }
    }
    c.into_iter().collect()
}

struct Lengua<'a> {
    d: &'a Patrones,
    co: &'a HashSet<&'static str>,
    lios: &'a HashMap<&'static str, Vec<&'static str>>,
}

impl Lengua<'_> {
    fn es(&self, w: &str, si: impl Fn(&str) -> bool) -> bool {
        self.d.lee_palabra(w).iter().any(|x| si(&x.1))
    }
    fn et(&self, mal: &str, bien: &str) -> usize {
        etiqueta(self.d, self.co, mal, bien)
    }
    /// Una forma que la frase no admite, según lo que lleva delante.
    fn forma(&self, t: &[String], i: usize, pasado: bool, z: &mut Azar) -> Option<String> {
        use Cambio::*;
        let b = t[i].as_str();
        let e: Vec<String> = self.d.lee_palabra(b).into_iter().map(|x| x.1).collect();
        let hay = |x: &str| e.iter().any(|y| y == x);
        let verbo = e.iter().any(|x| x.starts_with("VB"));
        let nombre = |x: &str| x == "NN" || x.starts_with("NN:");
        let mut j = i;
        while j > 0 && (en("not never also always still just only really already now often then", &t[j - 1]) || t[j - 1].ends_with("ly")) {
            j -= 1;
        }
        let previa = if j > 0 { t[j - 1].as_str() } else { "" };
        let dos = if j > 1 { t[j - 2].as_str() } else { "" };
        let una = |z: &mut Azar, l: &[Cambio]| { let c = *z.de(l); aplica(self.d, c, b).into_iter().next() };
        if !palabra(previa) && !previa.is_empty() {
            return None;
        }
        let modal = en(MODALES, previa) || en("i you we they he she it", previa) && en("do does did can could will would should didn't don't", dos);
        if verbo && hay("VB") && modal {
            // «To walks», «can went»: detrás de «to» puede ir un nombre, y «to works» no estaría mal.
            return if previa == "to" && e.iter().any(|x| x.starts_with("NN")) { una(z, &[Pasado, Ing]) } else { una(z, &[ConS, Pasado, Ing, Pasado, Participio]) };
        }
        if verbo && hay("VBN") && en(HABER, previa) {
            return una(z, &[Base, Ing, Pasado]);
        }
        if verbo && hay("VBG") && b.ends_with("ing") && en(SER, previa) {
            return una(z, &[Base, Base, Pasado]);
        }
        if verbo && hay("VBN") && !hay("JJ") && en(SER, previa) {
            return una(z, &[Base, Ing, Pasado]);
        }
        if hay("VBG") && b.ends_with("ing") && en("of for by without from about after before in at enjoy enjoyed avoid stop stopped finished keep kept start started", previa) && !hay("NN") {
            return una(z, &[Base, Base, Pasado]);
        }
        // El sujeto, justo delante o a pocas palabras.
        let tercera = en("he she it everyone someone nobody everybody nothing everything", previa);
        let otras = en("i you we they", previa);
        let grupo = t[j.saturating_sub(6)..j].iter().any(|w| en(COLECTIVOS, w));
        let singular = !grupo && self.es(previa, nombre) && !self.es(previa, |x| x == "NNS" || x == "JJ" || x.starts_with("VB")) && !(dos == "and" || dos == "or") && !t[j.saturating_sub(5)..j].iter().any(|w| en("and or that if suggest suggested recommend insisted lest see saw let make made help helped watch hear heard", w));
        let plural = self.es(previa, |x| x == "NNS") && !self.es(previa, |x| x.starts_with("VB") || nombre(x)) && !t[j.saturating_sub(4)..j].iter().any(|w| en("of number one", w));
        if hay("VBZ") && !hay("NNS") || hay("VBZ") && tercera {
            if (tercera || singular || en("who that which", previa)) && !grupo {
                return una(z, &[SinS, SinS, SinS, Ing]);
            }
        }
        if (hay("VBP") || hay("VB")) && (otras && !en("make made let help see", dos) || plural) && !hay("VBD") {
            return una(z, &[ConS, ConS, ConS, Ing]);
        }
        if hay("VBD") && !hay("JJ") && (tercera || otras || singular || plural || pasado) && !hay("VB") {
            // «He go», «yesterday I walk»: el pasado se pierde.
            return if tercera || singular { una(z, &[Base, Base, Participio, Ing]) } else if pasado { una(z, &[Base, Participio]) } else { una(z, &[Participio, Ing]) };
        }
        // El número, donde lo pide lo de delante.
        let det = t[i.saturating_sub(2)..i].iter().any(|w| en(VARIOS, w));
        if hay("NNS") && !hay("VBZ") {
            return if det || z.p(0.4) { una(z, &[SinS]) } else { None };
        }
        if e.iter().any(|x| nombre(x)) && !e.iter().any(|x| x == "NN:U" || x == "NN:UN" || x == "NNS") {
            let uno = t[i.saturating_sub(3)..i].iter().any(|w| en(UNO, w));
            if uno && !t.get(i + 1).is_some_and(|w| self.es(w, |x| x.starts_with("NN"))) || z.p(0.12) {
                return una(z, &[ConS]);
            }
        }
        if hay("RB") && b.ends_with("ly") && self.es(previa, |x| x.starts_with("VB")) || hay("JJ") && t.get(i + 1).is_some_and(|w| self.es(w, |x| x.starts_with("NN"))) && z.p(0.3) {
            return una(z, &[if hay("RB") && b.ends_with("ly") { Adjetivo } else { Adverbio }]);
        }
        None
    }

    fn estropea(&self, t: &[String], z: &mut Azar) -> (Vec<String>, Vec<usize>, Vec<usize>) {
        let limpia = z.p(0.3);
        let sin_punto = z.p(0.3);
        let sin_comas = z.p(0.15);
        let p_nombre = if limpia { 0.0 } else { *z.de(&[0.0, 0.0, 0.0, 0.1, 0.6, 1.0]) };
        let empieza_baja = !limpia && z.p(0.25);
        let p_alta = if limpia || !z.p(0.12) { 0.0 } else { 0.1 };
        let m = if limpia { 0.0 } else { *z.de(&[0.3, 1.0, 1.0, 2.0, 4.0]) };
        let n = t.len();
        let bajas: Vec<String> = t.iter().map(|w| w.to_lowercase()).collect();
        let pasado = bajas.iter().any(|w| en("yesterday ago last once when suddenly", w)) || bajas.windows(2).any(|w| w[0] == "in" && w[1].len() == 4 && w[1].starts_with(['1', '2']));
        let mut o: Vec<Pieza> = vec![];
        let mut falta = 0;
        let mut inicio = true;
        let mut dentro = false;
        for (i, w) in t.iter().enumerate() {
            // Iba dentro de la anterior.
            if std::mem::take(&mut dentro) {
                continue;
            }
            if !palabra(w) {
                if w == "," && sin_comas || w == "." && i + 1 == n && sin_punto {
                    continue;
                }
                o.push(Pieza { bien: w.clone(), mal: vec![w.clone()], et: vec![0], falta: std::mem::take(&mut falta) });
                inicio &= !w.chars().any(|c| c.is_ascii_digit());
                continue;
            }
            let b = bajas[i].clone();
            let alta = *w != b;
            let primera = std::mem::replace(&mut inicio, false);
            let previa = if i > 0 { bajas[i - 1].as_str() } else { "" };
            let sigue = bajas.get(i + 1).map_or("", |x| x.as_str());
            let sigue_nombre = t.get(i + 1).is_some_and(|x| x.starts_with(char::is_uppercase));
            let yo = b == "i" || b.starts_with("i'");
            // Falta entera.
            if falta == 0 && palabra(sigue) && !(alta && !primera) && let Some(k) = FALTAN.iter().skip(2).position(|f| *f == b) {
                let singular = |w: &str| self.es(w, |x| x == "NN") && !self.es(w, |x| x == "NN:U" || x == "NN:UN" || x == "NNS");
                let se_nota = match b.as_str() {
                    "the" => !sigue_nombre && (singular(sigue) || self.es(sigue, |x| x.starts_with("JJ")) && bajas.get(i + 2).is_some_and(|w| singular(w)) || en("same most best first only", sigue)),
                    "to" => self.es(sigue, |x| x == "VB") && !en("help helped", previa) || en("go goes going went come came listen listening according due able want", previa),
                    "on" | "in" | "at" => !en("monday tuesday wednesday thursday friday saturday sunday last next this", sigue) && !self.es(previa, |x| x == "RP"),
                    "for" => !sigue.starts_with(|c: char| c.is_ascii_digit()) && !en("a two three four five six many several the", sigue),
                    "has" | "had" => en("been", sigue) || self.es(sigue, |x| x == "VBN") && !self.es(sigue, |x| x == "VBD") || en("to a the", sigue),
                    "have" => en(MODALES, previa) || en("been to a the", sigue),
                    "be" => en(MODALES, previa),
                    "do" | "did" => en("what how why where when who", previa) && en("i you we they he she it the", sigue),
                    "it" => en("is was seems takes", sigue) || self.es(previa, |x| x == "VB") && en("to and is was very easy hard", sigue),
                    "than" | "as" => true,
                    "who" => self.es(sigue, |x| x.starts_with("VB")) && !primera,
                    "about" => en("talk talking think thinking know worry worried learn", previa),
                    "are" | "is" | "was" | "were" => !(en("what how why where when who that", previa) || en("not", sigue) && previa.is_empty()),
                    _ => true,
                };
                let f = match b.as_str() { "the" => 1.6, "a" | "to" => 2.0, "an" => 2.5, "of" | "in" => 1.0, "is" | "are" => 1.8, "was" | "were" | "be" | "been" | "has" | "have" => 1.5, _ => 1.0 };
                if se_nota && z.p(0.02 * m * f) {
                    falta = k + 2;
                    // Lo que abría la frase deja de hacerlo: la mayúscula pasa a la siguiente.
                    inicio = primera;
                    continue;
                }
            }
            // Sobra una.
            if falta == 0 && !primera && z.p(0.005 * m) {
                let s = if z.p(0.3) { b.clone() } else { (*z.de(&SOBRAN)).to_string() };
                // «To that», «is the»: algunas parejas están bien igual.
                let bien = s == "that" || s == "it" && self.es(previa, |x| x.starts_with("VB")) || s == "the" && (self.es(&b, |x| x == "NNS") || self.es(&b, |x| x.starts_with("NN")) && !en("a an the my your his her our their this that", previa) || self.es(&b, |x| x.starts_with("JJ"))) || s == "and" && self.es(&b, |x| x.starts_with("JJ") || x.starts_with("NN"));
                if (previa != s || s == b) && !bien {
                    let s = if s == b && alta { w.clone() } else { s };
                    o.push(Pieza { bien: String::new(), mal: vec![s], et: vec![Cambio::Quita as usize], falta: 0 });
                }
            }
            let conocida = !self.d.lee_palabra(&b).is_empty() && (!alta || primera || yo);
            let mut mal = b.clone();
            let mut bien = w.clone();
            let mut tocada = false;
            let largo = b.chars().count();
            // Lo que en británico también vale se enseña como bueno.
            if !limpia || z.p(0.5) {
                let grupo = !primera && t[i.saturating_sub(3)..i].iter().any(|w| en(COLECTIVOS, &w.to_lowercase())) && !t[i.saturating_sub(3)..i].iter().any(|w| en("a an each every one this", &w.to_lowercase()));
                let otra = match b.as_str() {
                    "is" if grupo => Some("are"),
                    "was" if grupo => Some("were"),
                    "has" if grupo => Some("have"),
                    "from" if previa == "different" => Some("to"),
                    "learned" if !alta => Some("learnt"),
                    "burned" => Some("burnt"),
                    "toward" => Some("towards"),
                    "on" if sigue == "weekends" => Some("at"),
                    _ => None,
                };
                if let Some(x) = otra.filter(|_| !alta && z.p(0.35)) {
                    (mal, bien, tocada) = (x.to_string(), x.to_string(), true);
                } else if grupo && !alta && self.es(&b, |x| x == "VBZ") && en(COLECTIVOS, previa) && z.p(0.35) && let Some(x) = aplica(self.d, Cambio::SinS, &b).into_iter().next() {
                    (mal, bien, tocada) = (x.clone(), x, true);
                }
            }
            let suelta = previa != "different" && !tocada;
            let frecuente = matches!(b.as_str(), "its" | "it's" | "their" | "there" | "they're" | "your" | "you're" | "than" | "then" | "too" | "whose" | "who's");
            if suelta && (conocida || self.lios.contains_key(b.as_str())) && z.p((if frecuente { 0.12 } else { 0.035 }) * m) && let Some(l) = self.lios.get(if yo && b == "i" { "I" } else { b.as_str() }) {
                let grupo = t[i.saturating_sub(6)..i].iter().any(|w| en(COLECTIVOS, &w.to_lowercase()));
                let x = *z.de(l);
                // «Should of»: solo detrás de un modal; «off» por «of», sin condiciones.
                let vale = match (b.as_str(), x) {
                    ("have", "of") => en("should could would might must shouldn't couldn't wouldn't", previa),
                    ("of", "have") => false,
                    ("an" | "a", _) => palabra(sigue),
                    ("is" | "are" | "was" | "were" | "has" | "have" | "do" | "does", "is" | "are" | "was" | "were" | "has" | "have" | "do" | "does") => !grupo && !(en("is was has does", &b) && en("is was has does", x)) && !(en("are were have do", &b) && en("are were have do", x)) && !(b == "were" && t[..i].iter().any(|w| en("if wish as", &w.to_lowercase()))),
                    ("had", _) => self.es(sigue, |x| x == "VBN") && pasado || x == "has" && en("i you we they", previa) || x == "have" && en("he she it", previa),
                    ("will" | "would" | "can" | "could", "will" | "would" | "can" | "could") => false,
                    ("this", "these") | ("these", "this") | ("that", "those") | ("those", "that") => palabra(sigue) && self.es(sigue, |x| x.starts_with("NN") || x.starts_with("JJ")),
                    ("these", "those") | ("those", "these") | ("some", "any") => false,
                    ("he", "she") | ("it", "he") | ("before", "after") | ("up", "out") | ("out", "up") => false,
                    ("few", "less") => false,
                    ("every" | "all", _) => palabra(sigue),
                    _ => true,
                };
                if vale {
                    mal = x.to_string();
                    tocada = true;
                }
            }
            if !tocada && suelta && conocida && en(PREPS, &b) && z.p(0.022 * m) {
                let l: Vec<&str> = PREPS.split(' ').filter(|x| *x != b && !(b == "in" && *x == "into") && !(b == "into" && *x == "to") && !(b == "for" && *x == "of")).collect();
                mal = (*z.de(&l)).to_string();
                tocada = true;
            }
            if !tocada && conocida && !yo && z.p(0.075 * m) {
                if let Some(x) = self.forma(&bajas, i, pasado, z).filter(|x| self.et(x, &b) != Cambio::Otra as usize && !palma_ingles::hondo::britanico(&bajas, i, x)) {
                    mal = x;
                    tocada = true;
                }
            }
            if !tocada && conocida && z.p(0.05 * m) {
                let l = grupo(&b);
                if !l.is_empty() {
                    mal = (*z.de(&l)).to_string();
                    tocada = true;
                }
            }
            if !tocada && conocida && largo > 3 && z.p(0.008 * m) {
                for _ in 0..8 {
                    let x = errata(&b, z);
                    if x != b && self.co.contains(x.as_str()) && x.len() > 2 {
                        mal = x;
                        tocada = true;
                        break;
                    }
                }
            } else if !tocada && largo > 3 && !alta && z.p(0.008 * m) {
                mal = errata(&b, z);
                tocada = true;
            }
            // El apóstrofo: «Johns book», «apple's and pears».
            if !tocada && b.ends_with("'s") && !FIJAS.contains(&b.as_str()) && !en("let's that's there's he's she's what's where's here's how's", &b) && z.p(0.08 * m) {
                mal = b.replace('\'', "");
                tocada = true;
            } else if !tocada && !alta && self.es(&b, |x| x == "NNS") && b.ends_with('s') && z.p(0.012 * m) && let Some(x) = aplica(self.d, Cambio::SinS, &b).first() {
                mal = format!("{x}'s");
                tocada = true;
            }
            // Mayúsculas.
            let mut escrita = mal.clone();
            if bien == b && mal == b && !primera {
                if largo > 3 && z.p(p_alta * if self.es(&b, |x| x.starts_with("NN") || x == "JJ") { 1.5 } else { 0.2 }) {
                    escrita = mayuscula(&mal);
                }
            } else if alta {
                let sola = !(i.saturating_sub(3)..n.min(i + 4)).any(|j| j != i && palabra(&t[j]) && t[j].starts_with(char::is_uppercase) && j > 0);
                let quita = if yo { false } else if primera { empieza_baja } else { !(sola && !self.d.lee_palabra(&b).is_empty()) && z.p(p_nombre) };
                if !quita {
                    escrita = if yo && !primera { if mal == b { w.clone() } else { mal.clone() } } else if w.chars().skip(1).any(char::is_uppercase) { if mal == b { w.clone() } else { mal.clone() } } else { mayuscula(&mal) };
                }
            }
            // Partida: «every thing»; junta: «everyday».
            if !tocada && escrita == bien && en(JUNTAS, &b) && z.p(0.06 * m) && let Some(p) = parte(&b, self.co).or_else(|| b.strip_prefix("with").or(b.strip_prefix("every")).or(b.strip_prefix("any")).filter(|r| r.len() > 2).map(|r| format!("{} {r}", &b[..b.len() - r.len()]))) {
                let c = p.find(' ').unwrap();
                o.push(Pieza { bien: String::new(), mal: vec![escrita[..c].into()], et: vec![0], falta: std::mem::take(&mut falta) });
                o.push(Pieza { bien: String::new(), mal: vec![escrita[c..].into()], et: vec![0], falta: 1 });
                continue;
            }
            if !tocada && !alta && matches!((b.as_str(), sigue), ("every", "day") | ("a", "lot") | ("may", "be") | ("any", "more") | ("any", "way") | ("all", "ready") | ("a", "while") | ("in", "to") | ("some", "time") | ("set", "up") | ("log", "in") | ("work", "out") | ("back", "up") | ("as", "well") | ("in", "front") | ("at", "least") | ("no", "one") | ("each", "other") | ("high", "school") | ("in", "case") | ("in", "fact")) && z.p(0.12 * m) {
                let x = format!("{b}{sigue}");
                let et = self.et(&x, &format!("{b} {sigue}"));
                if et == Cambio::Parte as usize {
                    o.push(Pieza { bien: String::new(), mal: vec![x], et: vec![et], falta: std::mem::take(&mut falta) });
                    // La siguiente ya va dentro.
                    dentro = true;
                    continue;
                }
            }
            let et = self.et(&escrita, &bien);
            // «Dog is happy»: sin «The», la siguiente se lleva la mayúscula.
            if primera && falta > 1 && !empieza_baja && z.p(0.7) {
                escrita = mayuscula(&escrita);
            }
            o.push(Pieza { bien, mal: vec![escrita], et: vec![et], falta: std::mem::take(&mut falta) });
        }
        let mut r = (vec![], vec![], vec![]);
        for p in o {
            for (j, (w, e)) in p.mal.into_iter().zip(p.et).enumerate() {
                r.0.push(w);
                r.1.push(e);
                r.2.push(if j == 0 { p.falta } else { 0 });
            }
            let _ = p.bien;
        }
        r
    }
}

/// Lo que se escribe junto con apóstrofo. En actas y noticias casi no sale, y hay que verlo bien escrito para saber cuándo sobra o falta.
fn contrae(t: Vec<String>) -> Vec<String> {
    const C: [(&str, &str, &str); 17] = [("it", "is", "'s"), ("it", "has", "'s"), ("they", "are", "'re"), ("you", "are", "'re"), ("we", "are", "'re"), ("who", "is", "'s"), ("who", "has", "'s"), ("i", "am", "'m"), ("he", "is", "'s"), ("she", "is", "'s"), ("that", "is", "'s"), ("there", "is", "'s"), ("we", "have", "'ve"), ("they", "have", "'ve"), ("do", "not", "n't"), ("does", "not", "n't"), ("did", "not", "n't")];
    let mut o: Vec<String> = vec![];
    for (i, w) in t.iter().enumerate() {
        let b = w.to_lowercase();
        // «It has a door» no se contrae, «it has been» sí; «as it is now», tampoco.
        if let Some(u) = o.last_mut()
            && let Some(x) = C.iter().find(|x| x.0 == u.to_lowercase() && x.1 == b)
            && t.get(i + 1).is_some_and(|s| palabra(s) && (!matches!(x.1, "has" | "have") || s == "been" || s.ends_with("ed")))
            && !(i > 1 && en("as than what where how whatever wherever however whether that so", &t[i - 2].to_lowercase()))
        {
            u.push_str(x.2);
            continue;
        }
        o.push(w.clone());
    }
    o
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let datos = std::fs::read(&a[0]).expect("reglas");
    let semilla: u64 = a[2].parse().expect("semilla");
    let mut lios: HashMap<&str, Vec<&str>> = HashMap::new();
    for g in LIOS.split('|') {
        let (x, l) = g.split_once(':').unwrap();
        lios.insert(x, l.split(',').collect());
    }
    let mut sal = std::io::BufWriter::new(std::fs::File::create(&a[1]).unwrap());
    let (mut van, mut malas) = (0, 0);
    for x in &a[3..] {
        let (f, r) = x.split_once('=').unwrap();
        let (dialecto, veces) = r.split_once('*').map_or((r, 1), |(d, v)| (d, v.parse().unwrap()));
        let s = std::fs::read_to_string(f).unwrap();
        let v: Vec<&str> = s.lines().collect();
        let trozo = v.len().div_ceil(80).max(1);
        let cola = std::sync::Mutex::new(v.chunks(trozo).enumerate());
        let r: Vec<(usize, String, usize)> = std::thread::scope(|sc| {
            let h: Vec<_> = (0..9).map(|_| {
                let (datos, lios, cola) = (&datos, &lios, &cola);
                sc.spawn(move || {
                    let mut g = Ingles::nuevo(dialecto);
                    g.completa(datos).unwrap();
                    g.ajusta("en-estilo", dialecto);
                    let mut salen = vec![];
                    loop {
                        let Some((q, f)) = cola.lock().unwrap().next() else { break };
                        let (mut o, mut malas) = (String::new(), 0);
                        for (i, x) in f.iter().enumerate() {
                            let l: Vec<char> = x.replace('’', "'").replace(['“', '”'], "\"").chars().collect();
                            let t: String = l.iter().collect();
                            // Lo que ya está mal en el texto enseñaría al revés.
                            if !g.mira(&t, &l, "").is_empty() {
                                malas += 1;
                                continue;
                            }
                            g.acaba();
                            let l_ = Lengua { d: g.patrones().unwrap(), co: g.corrientes(), lios };
                            for (a, b) in tramos(&l) {
                                let t: Vec<String> = enteras(fichas(&l, a, b, |w| l_.d.conoce(w))).into_iter().filter(|x| x.tipo != Tipo::Intocable).map(|x| x.txt).collect();
                                if t.iter().filter(|w| palabra(w)).count() < 3 || t.len() > 60 {
                                    continue;
                                }
                                for k in 0..veces {
                                    let mut z = Azar(mezcla(semilla ^ (q * trozo + i) as u64 ^ (k as u64) << 40 ^ (x.len() as u64) << 48));
                                    let junta = z.p(0.35).then(|| contrae(t.clone()));
                                    let (w, a, c) = l_.estropea(junta.as_ref().unwrap_or(&t), &mut z);
                                    let j = |v: &[usize]| v.iter().map(usize::to_string).collect::<Vec<_>>().join(" ");
                                    if !w.is_empty() {
                                        let _ = writeln!(o, "{}\t{}\t{}", w.join(" "), j(&a), j(&c));
                                    }
                                }
                            }
                        }
                        salen.push((q, o, malas));
                    }
                    salen
                })
            }).collect();
            h.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        for (_, o, m) in r {
            van += o.lines().count();
            malas += m;
            sal.write_all(o.as_bytes()).unwrap();
        }
        println!("{}: van {van}; {malas} apartadas porque ya traían algo mal", f.rsplit('/').next().unwrap_or(f));
    }
}
