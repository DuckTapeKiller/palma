//! Los sinónimos de una palabra, puestos en la forma que pide la frase: «rápidas» da «veloces», y «la casa», «el domicilio».
//! El código es propio; los grupos salen del tesauro de RLA-ES (LGPL 2.1), que viaja en un archivo aparte (`sinonimos.txt`), y las formas, del diccionario de LanguageTool.
use crate::concuerda::{Memoria, genero_numero, trozos};
use crate::letras::{como, sin_tilde};
use crate::lexico::{Lexico, Origen};
use crate::patrones::Patrones;
use crate::reglas::{A_TONICA, DET, en};
use crate::texto::Ficha;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Los que se enseñan como mucho de cada grupo, y en total.
const POR_GRUPO: usize = 12;
const TOPE: usize = 48;
/// Detrás de esto va un nombre o un adjetivo, no un verbo conjugado.
const ANTE_NOMBRE: &str = "el un una unos unas del al mi mis tu tus su sus este esta estos estas ese esa esos esas aquel aquella aquellos aquellas cada algún alguna algunos algunas ningún ninguna otro otra otros otras nuestro nuestra nuestros nuestras vuestro vuestra vuestros vuestras varios varias de con sin por para en sobre entre hacia desde hasta contra según ante bajo tras mucho mucha muchos muchas poco poca pocos pocas tanto tanta tantos tantas cualquier qué";
/// Y detrás de esto, un verbo.
const ANTE_VERBO: &str = "me te se le les nos os yo tú él ella usted nosotros nosotras vosotros vosotras ellos ellas ustedes ya no nunca siempre quien quién";
const HABER: &str = "haber he has ha hemos habéis han había habías habíamos habíais habían habré habrás habrá habremos habréis habrán habría habrías habríamos habríais habrían haya hayas hayamos hayáis hayan hubiera hubieras hubiéramos hubierais hubieran hubiese hubieses hubiésemos hubieseis hubiesen habiendo hay";

pub struct Sinonimos {
    grupos: Vec<Vec<String>>,
    de: HashMap<String, Vec<u32>>,
    /// Cuántos de los primeros grupos son los hechos para Palma.
    propios: usize,
}

/// Lo que se puede poner en lugar de las fichas `ini..fin`.
#[derive(Clone, Debug, PartialEq)]
pub struct Opcion {
    pub ini: usize,
    pub fin: usize,
    pub texto: String,
}

/// Los sinónimos de un mismo sentido. `lema` es la palabra del diccionario de la que vienen.
#[derive(Clone, Debug)]
pub struct Grupo {
    pub lema: String,
    pub opciones: Vec<Opcion>,
}

/// Una forma de un sinónimo, con su género y su número si es un nombre.
struct Forma {
    texto: String,
    suyo: Option<(char, char)>,
}

struct Lector<'a> {
    s: &'a Sinonimos,
    lx: &'a Lexico,
    p: &'a Patrones,
    m: &'a Memoria,
    f: &'a [Ficha],
    b: Vec<String>,
    i: usize,
}

impl Sinonimos {
    /// El contenido de `sinonimos.txt`: un grupo por línea. Los hechos para Palma empiezan por «|» y por la palabra para la que se hicieron.
    pub fn lee(t: &str) -> Self {
        let propios = t.lines().take_while(|l| l.starts_with('|')).count();
        let grupos: Vec<Vec<String>> = t.lines().filter(|l| !l.starts_with('#')).map(|l| l.trim_start_matches('|').split('|').map(String::from).collect()).collect();
        let mut de: HashMap<String, Vec<u32>> = HashMap::new();
        for (i, g) in grupos.iter().enumerate() {
            for w in g {
                de.entry(w.clone()).or_default().push(i as u32);
            }
        }
        Sinonimos { grupos, de, propios }
    }

    /// Los sinónimos de la ficha `i` de una frase.
    pub fn busca(&self, lx: &Lexico, p: &Patrones, m: &Memoria, f: &[Ficha], i: usize) -> Vec<Grupo> {
        let b = f.iter().map(|x| x.txt.to_lowercase()).collect();
        Lector { s: self, lx, p, m, f, b, i }.busca()
    }
}

/// `VMIP3S0` y `VSIP3S0` son la misma forma de dos verbos.
fn igual(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.starts_with('V') && b.starts_with('V') && a.get(2..) == b.get(2..)
}

/// Si empieza por a tónica: «agua», «árbol». Solo importa en los nombres femeninos.
fn a_tonica(w: &str) -> bool {
    w.starts_with('á') || w.starts_with("há") || en(w, A_TONICA)
}

/// El sonido que cambia «y» en «e» y «o» en «u».
fn suena(w: &str, c: char) -> bool {
    let k = sin_tilde(w.strip_prefix('h').unwrap_or(w));
    k.starts_with(c) && !(c == 'i' && w.starts_with('h') && (k.starts_with("ie") || k.starts_with("ia")))
}

impl Lector<'_> {
    fn t(&self, i: usize) -> &str {
        self.b.get(i).map_or("", String::as_str)
    }
    /// La palabra que va justo antes, sin signos en medio.
    fn antes(&self, i: usize, d: usize) -> &str {
        if d <= i && self.f[i - d..i].iter().all(Ficha::palabra) { &self.b[i - d] } else { "" }
    }
    fn lecturas(&self, w: &str) -> Vec<(String, String)> {
        let mut l = self.p.lee_palabra(w);
        // «Gran», «buen» y los demás son formas cortas.
        if let Some((_, l2)) = [("gran", "grande"), ("buen", "bueno"), ("mal", "malo")].iter().find(|x| x.0 == w) {
            l.push((l2.to_string(), if w == "gran" { "AQ0CS0" } else { "AQ0MS0" }.into()));
        }
        l
    }
    fn formas(&self, lema: &str) -> Rc<Vec<(String, String)>> {
        if let Some(f) = self.m.borrow().get(lema) {
            return f.clone();
        }
        let f = Rc::new(self.p.familia(lema, &trozos(lema)));
        let mut m = self.m.borrow_mut();
        if m.len() > 600 {
            m.clear();
        }
        m.insert(lema.into(), f.clone());
        f
    }
    fn frec(&self, w: &str) -> u8 {
        self.lx.busca(w).map_or(0, |e| e.frec)
    }
    /// La más corriente de varias formas.
    fn mejor<'b>(&self, l: impl Iterator<Item = &'b String>) -> Option<String> {
        l.filter(|w| self.lx.busca(w).is_none_or(|e| e.origen != Origen::Regional)).max_by_key(|w| self.frec(w)).cloned()
    }

    /// Las lecturas de la palabra que caben en su sitio.
    fn las_que_caben(&self) -> Vec<(String, String)> {
        let w = self.t(self.i);
        let mut l = self.lecturas(w);
        let (a, a2) = (self.antes(self.i, 1), self.antes(self.i, 2));
        let verbo = |e: &str| e.starts_with('V') && e.get(2..3) != Some("P");
        let nombre = |e: &str| e.starts_with("NC") || e.starts_with("AQ") || e.starts_with("AO");
        let hay = |l: &[(String, String)], f: &dyn Fn(&str) -> bool| l.iter().any(|x| f(&x.1));
        // «La casa» es un nombre, y «la quiere», un verbo: lo dicen el género y el número.
        let art = match a {
            "la" => Some(('F', 'S')),
            "los" => Some(('M', 'P')),
            "las" => Some(('F', 'P')),
            _ => None,
        };
        let cuadra = |e: &str| art.is_some_and(|(g, n)| genero_numero(e).is_some_and(|(h, m)| (h == g || h == 'C') && (m == n || m == 'N')));
        let conjugado = |e: &str| verbo(e) && matches!(e.as_bytes().get(2), Some(b'I' | b'S' | b'M'));
        if en(a, HABER) && a != "hay" && hay(&l, &|e| e.starts_with('V') && e.get(2..3) == Some("P")) {
            l.retain(|x| x.1.get(2..3) == Some("P"));
        } else if (en(a, ANTE_NOMBRE) && a != "qué" || a == "qué" && !hay(&l, &|e| conjugado(e) && self.acaba(self.i + 1)) || art.is_some() && hay(&l, &|e| nombre(e) && cuadra(e)) && !en(a2, ANTE_VERBO)) && hay(&l, &|e| nombre(e) || e.get(2..3) == Some("P")) {
            l.retain(|x| !conjugado(&x.1));
        } else if en(a, "muy tan más menos") && hay(&l, &|e| !verbo(e) && !e.starts_with("NC")) {
            l.retain(|x| !conjugado(&x.1) && !x.1.starts_with("NC"));
        } else if (en(a, ANTE_VERBO) || art.is_some()) && hay(&l, &conjugado) {
            l.retain(|x| conjugado(&x.1));
        }
        // Un nombre delante: «una casa fría» no es «la fría».
        if l.len() > 1 && hay(&l, &|e| e.starts_with("AQ")) && self.i > 0 && self.f[self.i - 1].palabra() && !en(a, ANTE_NOMBRE) && art.is_none() && self.p.lee_palabra(a).iter().any(|(_, e)| e.starts_with("NC")) {
            l.retain(|x| !x.1.starts_with("NC"));
        }
        // «La vieja casa», «está escrito», «estaba caliente».
        if self.es_det_en(self.i, 2) && hay(&l, &|e| nombre(e)) && self.califica(self.i - 1) {
            l.retain(|x| !conjugado(&x.1));
        }
        if self.p.lee_palabra(a).iter().any(|(k, _)| k == "estar") && hay(&l, &|e| e.starts_with("AQ") || e.get(2..3) == Some("P")) {
            l.retain(|x| !x.1.starts_with("NC"));
        }
        if hay(&l, &|e| nombre(e)) && !en(a, "que quizá quizás ojalá cuando aunque si no me te se le les lo la los las nos os") && !a.is_empty() {
            l.retain(|x| !(conjugado(&x.1) && matches!(x.1.as_bytes()[2], b'S' | b'M')));
        }
        // «Los niños» son ellos, y no los impulsivos; «la triste historia» sí es un adjetivo.
        let sigue = self.f.get(self.i + 1).is_some_and(Ficha::palabra) && self.p.lee_palabra(self.t(self.i + 1)).iter().any(|(_, e)| e.starts_with("NC") || e.starts_with("AQ"));
        if self.es_det_en(self.i, 1) && !sigue && hay(&l, &|e| e.starts_with("NC")) {
            l.retain(|x| !x.1.starts_with("AQ"));
        }
        // «La pierna rota»: antes lo que dice cómo es que lo que hace.
        // «El artículo traza»: tras un nombre con su artículo, antes lo que hace.
        let tras_nombre = self.es_det_en(self.i, 2) && !self.es_det(self.i - 1) && !self.califica(self.i - 1) && hay(&l, &|e| conjugado(e) && e.get(2..3) == Some("I"));
        l.sort_by_key(|x| conjugado(&x.1) != tras_nombre);
        // «Come» no es casi nunca una orden: con otra lectura del mismo verbo, sobra.
        let orden = |e: &str| e.starts_with('V') && e.get(2..3) == Some("M");
        if hay(&l, &|e| conjugado(e) && !orden(e)) {
            l.retain(|x| !orden(&x.1));
        }
        l
    }
    /// Si puede ir entre el artículo y el nombre: «la vieja casa», «las dos casas».
    fn califica(&self, k: usize) -> bool {
        self.p.lee_palabra(self.t(k)).iter().any(|(_, e)| !e.starts_with("NC") && !e.starts_with('V') || e.get(2..3) == Some("P"))
    }
    fn es_det_en(&self, i: usize, d: usize) -> bool {
        !self.antes(i, d).is_empty() && self.es_det(i - d)
    }
    /// Si ahí acaba la oración.
    fn acaba(&self, i: usize) -> bool {
        self.f.get(i).is_none_or(|x| !x.palabra())
    }

    fn busca(&self) -> Vec<Grupo> {
        let w = self.t(self.i);
        let mut o: Vec<Grupo> = vec![];
        let mut ya: HashSet<String> = HashSet::from([w.to_string()]);
        let l = self.las_que_caben();
        let mut hecho: Vec<(String, String)> = vec![];
        for (lema, e) in &l {
            // «Hablaba» vale para «yo» y para «él», y los dos dan lo mismo.
            let clase: String = if e.starts_with('V') && !e.contains(':') && e.len() == 7 && e.get(2..3) != Some("P") { "V".into() } else { e.clone() };
            if hecho.contains(&(lema.clone(), clase.clone())) {
                continue;
            }
            hecho.push((lema.clone(), clase));
            let pega = e.split_once(':').map(|(e, _)| e);
            let clitico = pega.map(|_| self.pegado(w)).unwrap_or_default();
            let mut claves: Vec<String> = vec![];
            let participio = e.starts_with('V') && e.get(2..3) == Some("P");
            let tras_haber = participio && en(self.antes(self.i, 1), HABER);
            // «Las afueras»: hay palabras que el tesauro trae en plural, y participios que trae como adjetivos.
            if pega.is_none() && !tras_haber {
                claves.push(w.to_string());
                if participio {
                    claves.extend(self.masculino(w));
                }
            }
            let reflejo = self.antes(self.i, if tras_haber { 2 } else { 1 });
            if e.starts_with('V') && (en(clitico.as_str(), "me te se nos os") || pega.is_none() && en(reflejo, "me te se nos os")) {
                claves.push(format!("{lema}se"));
            }
            // «Cansado» no es «cansar» más que detrás de «haber», y «afueras» no es «afuera».
            let adjetivo = participio && !tras_haber && l.iter().any(|(_, e)| e.starts_with("AQ"));
            let plural = e.starts_with("NC") && lema != w && self.s.de.contains_key(w);
            if !adjetivo && !plural {
                claves.push(lema.clone());
            }
            claves.dedup();
            for k in claves {
                self.de_una(&k, lema, pega.unwrap_or(e), &clitico, &mut ya, &mut o);
            }
        }
        if l.is_empty() {
            self.de_una(w, w, "", "", &mut ya, &mut o);
        }
        // Los sentidos con un solo sinónimo van juntos, al final.
        let (solos, mut o): (Vec<Grupo>, Vec<Grupo>) = o.into_iter().partition(|g| g.opciones.len() == 1);
        if let Some(lema) = solos.first().map(|g| g.lema.clone()) {
            o.push(Grupo { lema, opciones: solos.into_iter().flat_map(|g| g.opciones).collect() });
        }
        o
    }

    /// Los grupos de una palabra del tesauro: primero, los sentidos que más se repiten.
    fn de_una(&self, k: &str, lema: &str, e: &str, clitico: &str, ya: &mut HashSet<String>, o: &mut Vec<Grupo>) {
        let Some(gs) = self.s.de.get(k) else { return };
        let mut veces: HashMap<&str, usize> = HashMap::new();
        for w in gs.iter().flat_map(|g| &self.s.grupos[*g as usize]) {
            *veces.entry(w).or_default() += 1;
        }
        // Lo que comparte más sentidos con la palabra se le parece más; después, lo más corriente.
        let nota = |w: &str| veces.get(w).copied().unwrap_or(0).min(4) * 3 + usize::from(w.split(' ').map(|x| self.frec(x)).min().unwrap_or(0));
        let mut v: Vec<(bool, Vec<&String>)> = gs.iter().map(|g| {
            let suyo = (*g as usize) < self.s.propios && self.s.grupos[*g as usize][0] == k;
            let mut g: Vec<&String> = self.s.grupos[*g as usize].iter().filter(|x| *x != k && *x != lema).collect();
            g.sort_by_key(|x| std::cmp::Reverse(nota(x)));
            (suyo, g)
        }).collect();
        v.sort_by_key(|(suyo, g)| std::cmp::Reverse((*suyo, g.iter().take(3).map(|x| nota(x)).sum::<usize>() * 3 / g.len().clamp(1, 3))));
        for (_, g) in v {
            let mut ops = vec![];
            for s in g {
                if ops.len() == POR_GRUPO || o.iter().map(|x| x.opciones.len()).sum::<usize>() + ops.len() >= TOPE {
                    break;
                }
                let Some(x) = self.forma(s, e, clitico) else { continue };
                if !ya.contains(&x.texto) && let Some(op) = self.coloca(&x, e) {
                    ya.insert(x.texto);
                    ops.push(op);
                }
            }
            if !ops.is_empty() {
                o.push(Grupo { lema: k.to_string(), opciones: ops });
            }
        }
    }

    /// El pronombre que lleva pegado: «decirlo» → «lo».
    fn pegado(&self, w: &str) -> String {
        ["me", "te", "se", "nos", "os", "lo", "la", "los", "las", "le", "les"].iter().filter(|c| w.strip_suffix(**c).is_some_and(|r| r.ends_with('r'))).max_by_key(|c| c.len()).map_or(String::new(), |c| c.to_string())
    }
    /// «Rotas» → «roto».
    fn masculino(&self, w: &str) -> Option<String> {
        w.strip_suffix('s').unwrap_or(w).strip_suffix(['o', 'a']).map(|r| format!("{r}o"))
    }
    /// Si se conocen todas sus palabras.
    fn conocida(&self, s: &str) -> bool {
        s.split(' ').all(|w| self.lx.busca(w).is_some() || self.p.conoce(w))
    }

    /// El sinónimo en la misma forma que la palabra. `None` si no puede ser de la misma clase.
    fn forma(&self, s: &str, e: &str, clitico: &str) -> Option<Forma> {
        if !self.conocida(s) {
            return None;
        }
        let (w, resto) = s.split_once(' ').map_or((s, ""), |(a, b)| (a, b));
        let con = |x: String| if resto.is_empty() { x } else { format!("{x} {resto}") };
        let fijo = |t: String| Some(Forma { texto: t, suyo: None });
        let l = self.p.lee_palabra(w);
        let es = |pre: &str| l.iter().any(|(k, x)| x.starts_with(pre) && k == w);
        if e.starts_with('V') && e.get(2..3) != Some("P") {
            // «Agarrarse» solo vale si en la frase ya hay un «se».
            let (base, pron) = match w.strip_suffix("se") {
                Some(r) if r.ends_with('r') => (r, true),
                _ => (w, false),
            };
            if !self.p.lee_palabra(base).iter().any(|(k, x)| k == base && x.starts_with('V') && x.get(2..3) == Some("N")) {
                return None;
            }
            let ligado = en(clitico, "me te se nos os");
            let suelto = clitico.is_empty() && en(self.antes(self.i, 1), "me te se nos os");
            if pron && !ligado && !suelto {
                return None;
            }
            if e.get(2..3) == Some("N") {
                return fijo(con(format!("{base}{clitico}")));
            }
            if !clitico.is_empty() || e.len() != 7 {
                return None;
            }
            let f = self.formas(base);
            // «Hablara» da «dijera», y «hablase», «dijese».
            let en_se = |x: &str| ["se", "ses", "semos", "seis", "sen"].iter().any(|f| x.ends_with(f));
            let todas: Vec<&String> = f.iter().filter(|x| igual(&x.1, e)).map(|x| &x.0).collect();
            let si = e.get(2..4) == Some("SI");
            return fijo(con(self.mejor(todas.iter().copied().filter(|x| !si || en_se(x) == en_se(self.t(self.i))))?));
        }
        if e.starts_with('V') && l.iter().any(|(k, x)| k == w && x.starts_with('V') && x.get(2..3) == Some("N")) {
            let (g, n) = genero_numero(e)?;
            return self.participio(w, g, n).and_then(|x| fijo(con(x)));
        }
        if let Some(r) = w.strip_suffix("se").filter(|r| r.ends_with('r') && e.starts_with('V')) {
            // «Se ha aferrado» → «se ha agarrado».
            let (g, n) = genero_numero(e)?;
            return if en(self.antes(self.i, 2), "me te se nos os") { self.participio(r, g, n).and_then(|x| fijo(con(x))) } else { None };
        }
        if e.starts_with('R') {
            return (es("RG") || !resto.is_empty() && en(w, "a al de con sin por en")).then(|| Forma { texto: s.into(), suyo: None });
        }
        // «De alcurnia» no cambia.
        if !resto.is_empty() && en(w, "a al de del con sin por en") {
            return (!e.starts_with("NC")).then(|| Forma { texto: s.into(), suyo: None });
        }
        let Some((g, n)) = genero_numero(e) else {
            return if e.is_empty() && l.iter().all(|(_, x)| !x.starts_with("VMI")) { fijo(s.into()) } else { None };
        };
        let n = if n == 'N' { self.numero() } else { n };
        if e.starts_with("NC") {
            return self.nombre(w, g, n).map(|(x, g, n)| Forma { texto: con(x), suyo: Some((g, n)) });
        }
        let g = if matches!(g, 'M' | 'F') { g } else { self.genero() };
        self.adjetivo(w, g, n).map(|x| Forma { texto: con(x), suyo: None })
    }

    /// Si la palabra tiene masculino y femenino, como «maestro» y «maestra»: es una persona o un animal.
    fn dual(&self) -> bool {
        self.p.lee_palabra(self.t(self.i)).iter().filter(|(_, e)| e.starts_with("NC")).any(|(l, e)| {
            let f = self.formas(l);
            let hay = |g: char| f.iter().any(|(_, e)| e.starts_with("NC") && genero_numero(e).is_some_and(|x| x.0 == g));
            genero_numero(e).is_some_and(|x| x.0 == 'C') || hay('M') && hay('F')
        })
    }
    /// Un nombre con su género y su número: «maestra» → «profesora», y «casa» → «domicilio».
    fn nombre(&self, w: &str, g: char, n: char) -> Option<(String, char, char)> {
        let l = self.p.lee_palabra(w);
        let (lema, propio) = l.iter().filter(|(_, e)| e.starts_with("NC")).max_by_key(|(k, e)| (e.get(3..4) != Some("N") && w.ends_with('s'), *k == w))?;
        let (g2, n2) = genero_numero(propio)?;
        let (tuyo, dual) = (self.t(self.i), self.dual());
        // «Arrestos» no es el plural de «arresto»: cada sinónimo va en el número en que lo trae el tesauro.
        let fijo = n == 'P' && self.s.de.contains_key(tuyo) && !self.p.lee_palabra(tuyo).iter().any(|(k, e)| k == tuyo && e.starts_with("NC"));
        if fijo {
            return Some((w.to_string(), g2, if n2 == 'N' { n } else { n2 }));
        }
        // Y los que trae en plural («arreos») solo valen por un plural.
        if lema != w && n2 == 'P' {
            return (n == 'P').then(|| (w.to_string(), g2, n));
        }
        let f = self.formas(lema);
        let hay = |g: char| self.mejor(f.iter().filter(|(_, e)| e.starts_with("NC") && genero_numero(e).is_some_and(|(h, m)| h == g && (m == n || m == 'N'))).map(|x| &x.0));
        // Quien es mujer sigue siéndolo; las cosas tienen el género que tienen.
        if !dual && g2 != 'C' {
            return hay(g2).map(|x| (x, g2, n));
        }
        hay(g).or_else(|| hay('C')).map(|x| (x, g, n))
    }

    /// «Hablar» → «hablado», «escribir» → «escritas».
    fn participio(&self, w: &str, g: char, n: char) -> Option<String> {
        let f = self.formas(w);
        let regla = [("scribir", "scrito"), ("romper", "roto"), ("imprimir", "impreso")].iter().find_map(|(a, b)| w.strip_suffix(a).map(|r| format!("{r}{b}")));
        let m = regla.or_else(|| self.mejor(f.iter().filter(|(_, e)| e.starts_with('V') && e.ends_with("P00SM")).map(|x| &x.0)))?;
        Some(format!("{}{}{}", m.strip_suffix('o')?, if g == 'F' { 'a' } else { 'o' }, if n == 'P' { "s" } else { "" }))
    }

    fn adjetivo(&self, w: &str, g: char, n: char) -> Option<String> {
        let l = self.p.lee_palabra(w);
        let (lema, e) = l.iter().find(|(_, e)| e.starts_with("AQ") || e.starts_with("AO")).or_else(|| l.iter().find(|(_, e)| e.starts_with('V') && e.get(2..3) == Some("P")))?;
        if e.starts_with('V') {
            let r = w.strip_suffix('o')?;
            return Some(format!("{r}{}{}", if g == 'F' { 'a' } else { 'o' }, if n == 'P' { "s" } else { "" }));
        }
        let f = self.formas(lema);
        let hay = |g: char| self.mejor(f.iter().filter(|(x, e)| (e.starts_with("AQ") || e.starts_with("AO")) && genero_numero(e).is_some_and(|(h, m)| h == g && (m == n || m == 'N')) && !en(x, "gran buen mal primer tercer")).map(|x| &x.0));
        hay(g).or_else(|| hay('C'))
    }

    /// El género de lo que acompaña a un adjetivo que no lo dice: «una historia triste».
    fn genero(&self) -> char {
        let de = |w: &str| {
            if en(w, "ella ellas") {
                return Some('F');
            }
            let l = self.p.lee_palabra(w);
            let v: Vec<char> = l.iter().filter(|(_, e)| e.starts_with("NC")).filter_map(|(_, e)| genero_numero(e)).map(|x| x.0).filter(|g| matches!(g, 'M' | 'F')).collect();
            (l.iter().all(|(_, e)| !e.starts_with('V')) || self.lx.busca(w).is_some_and(|e| e.genero.is_some())).then(|| v.first().copied()).flatten()
        };
        if let Some(d) = DET.iter().find_map(|d| d.iter().position(|x| !x.is_empty() && *x == self.antes(self.i, 1))) {
            return if d % 2 == 1 { 'F' } else { 'M' };
        }
        if let Some(g) = de(self.antes(self.i, 1)) {
            return g;
        }
        if self.f.get(self.i + 1).is_some_and(Ficha::palabra) && let Some(g) = de(self.t(self.i + 1)) {
            return g;
        }
        (self.i.saturating_sub(8)..self.i).rev().find_map(|k| de(self.t(k))).unwrap_or('M')
    }
    /// El número de una palabra que no cambia en plural: «las crisis».
    fn numero(&self) -> char {
        let a = self.antes(self.i, 1);
        if DET.iter().any(|d| d[2] == a || d[3] == a) || en(a, "mis tus sus dos tres cuatro cinco seis siete ocho nueve diez") { 'P' } else { 'S' }
    }

    /// Pone el sinónimo en la frase, con el artículo y los adjetivos de al lado si cambia el género.
    fn coloca(&self, x: &Forma, e: &str) -> Option<Opcion> {
        let (i, w) = (self.i, x.texto.as_str());
        let (mut ini, mut fin) = (i, i + 1);
        let mut partes = vec![como(&self.f[i].txt, w)];
        if let Some((g, n)) = x.suyo {
            let (antes, n2) = genero_numero(e)?;
            let n2 = if n2 == 'N' { self.numero() } else { n2 };
            let cambia = matches!(antes, 'M' | 'F') && antes != g || n != n2;
            let acuerda = |k: usize| -> Option<Option<String>> {
                // `Some(None)`: no hay nada que cambiar; `None`: no se sabe cambiar.
                let w = self.t(k);
                let l = self.p.lee_palabra(w);
                let Some((lema, _)) = l.iter().find(|(_, e)| e.starts_with("AQ") || e.starts_with("AO") || e.starts_with('V') && e.get(2..3) == Some("P")) else { return Some(None) };
                if l.iter().any(|(_, e)| (e.starts_with("AQ") || e.starts_with("AO")) && genero_numero(e).is_some_and(|x| x.0 == 'C')) {
                    return Some(None);
                }
                let base = if l.iter().any(|(k, e)| k == lema && e.starts_with('A')) { lema.clone() } else { self.masculino(w)? };
                self.adjetivo(&base, g, n).map(|b| Some(como(&self.f[k].txt, &b)))
            };
            // Lo de detrás: «casa blanca» → «domicilio blanco».
            if cambia && self.f.get(i + 1).is_some_and(Ficha::palabra) && !en(self.t(i + 1), "que y o de como para una la todo toda pasado pasada") && let Some(b) = acuerda(i + 1)? {
                partes.push(b);
                fin = i + 2;
            }
            // Lo de delante: «la vieja casa» → «el viejo domicilio».
            let mut j = i;
            if !self.antes(i, 1).is_empty() && !self.es_det(i - 1) && !en(self.antes(i, 1), "de a con sin por en para") && self.antes(i, 2) != "" && self.es_det(i - 2) && self.califica(i - 1) {
                j = i - 1;
                if cambia && let Some(b) = acuerda(j)? {
                    partes.insert(0, b);
                    ini = j;
                }
            }
            if j > 0 && self.f[j - 1].palabra() {
                let (d, pre) = (self.t(j - 1), self.antes(j, 2));
                let col = |g: char, n: char| usize::from(g == 'F') + 2 * usize::from(n == 'P');
                // «El agua» es femenina: la fila se busca por el género del nombre, no por el del artículo.
                let largo = if en(d, "la los las") && en(pre, "de a") { format!("{pre} {d}") } else { d.into() };
                let fila = DET.iter().find(|f| f.iter().any(|x| *x == largo));
                if let Some(f) = fila {
                    let pegada = j == i;
                    let mut nuevo = f[col(g, n)];
                    if g == 'F' && n == 'S' && pegada && a_tonica(w) {
                        nuevo = match f[0] {
                            "el" | "un" | "algún" | "ningún" | "del" | "al" => f[0],
                            _ => nuevo,
                        };
                    }
                    if nuevo.is_empty() {
                        return None;
                    }
                    if nuevo != largo {
                        let k = if largo.contains(' ') { j - 2 } else { j - 1 };
                        if ini == i && j < i {
                            partes.insert(0, self.f[j].txt.clone());
                        }
                        partes.insert(0, como(&self.f[k].txt, nuevo));
                        ini = k;
                    }
                }
            }
        }
        // «Padres y madres», pero «padres e hijos».
        if ini > 0 && self.f[ini - 1].palabra() {
            let p = partes[0].to_lowercase();
            let bien = match self.t(ini - 1) {
                "y" if suena(&p, 'i') => "e",
                "e" if !suena(&p, 'i') => "y",
                "o" if suena(&p, 'o') => "u",
                "u" if !suena(&p, 'o') => "o",
                _ => "",
            };
            if !bien.is_empty() {
                ini -= 1;
                partes.insert(0, como(&self.f[ini].txt, bien));
            }
        }
        // Una mayúscula de principio de frase se queda en la primera palabra.
        Some(Opcion { ini, fin, texto: partes.join(" ") })
    }
    fn es_det(&self, k: usize) -> bool {
        DET.iter().flatten().any(|d| !d.is_empty() && *d == self.t(k)) || en(self.t(k), "mi tu su mis tus sus cada")
    }
}
