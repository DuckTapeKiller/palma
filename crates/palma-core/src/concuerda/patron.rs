//! Un lenguaje pequeño para escribir reglas en una línea: qué se busca, qué parte se cambia y por qué.
//!
//! Piezas, separadas por espacios:
//! - `casa|piso`: una de esas palabras (o un signo). `<abrir|cerrar>`: una forma de esos verbos. En mayúsculas, una clase: `NOM`, `INF`, `DET`…
//! - Detrás de un verbo o de `VERBO`, `+` y lo que se le pide: `1 2 3` la persona, `s p` el número, `subj ind imp` el modo, `pret pres` el tiempo.
//! - Delante: `?` puede faltar; `!` no viene; `~` no va justo antes; `^` está antes en la frase; `!^` no está antes; `>` está después; `!>` no está después.
//! - Entre corchetes, lo que se cambia.
//!
//! En la propuesta, `/` separa alternativas, `$1` es la primera palabra de lo que se cambia y `{1=abrir}` la conjuga como otro verbo.
use super::usos::PERSONA;
use super::*;
use std::sync::OnceLock;

/// Lo que se busca, lo que se propone y por qué. Si empieza por `? `, es dudoso.
pub(super) type Linea = (&'static str, &'static str, &'static str);

#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Toma,
    NoSigue,
    NoPrecede,
    Antes,
    NoAntes,
    Luego,
    NoLuego,
}

#[derive(Clone)]
enum Clase {
    Palabras(Vec<&'static str>),
    Verbo(Vec<&'static str>, Vec<&'static str>),
    Tipo(&'static str, Vec<&'static str>),
    Varias(Vec<Clase>),
}

#[derive(Clone)]
struct Pieza {
    modo: Modo,
    clase: Clase,
}

struct Regla {
    piezas: Vec<Pieza>,
    /// Qué piezas de las que ocupan sitio se cambian.
    a: usize,
    b: usize,
    /// Cuántas palabras hay delante de la que sirve para encontrarla.
    ancla: usize,
    bien: Vec<&'static str>,
    mensaje: &'static str,
    regla: &'static str,
    firme: bool,
}

pub(super) struct Tabla {
    reglas: Vec<Regla>,
    palabras: HashMap<&'static str, Vec<usize>>,
    verbos: HashMap<&'static str, Vec<usize>>,
    sueltas: Vec<usize>,
}

const CARGO: &str = "ministro ministra concejal concejala director directora entrenador entrenadora consejero consejera secretario secretaria gerente alcalde alcaldesa portavoz empleado empleada trabajador trabajadora funcionario funcionaria profesor profesora";
const GENTE: &str = "persona gente paciente enfermo delincuente ladrón sospechoso policía soldado manifestante joven víctima especialista experto experta profesional candidato candidata alumno alumna estudiante cliente clienta invitado invitada visitante culpable responsable testigo actor actriz jugador jugadora muchacho muchacha bebé médico médica novio novia compañero compañera colega socio socia público obrero obrera";
const CUERPO: &str = "cabeza mano brazo pierna pie ojo oreja oído nariz boca diente muela garganta espalda rodilla dedo pelo cara barriga estómago tripa cuello hombro codo tobillo cintura uña lengua muñeca cadera pecho";

fn clase(t: &'static str) -> Clase {
    // «un|una|<ver|tener>»: palabras y verbos.
    if let Some((a, b)) = t.split_once("|<") {
        return Clase::Varias(vec![clase(a), clase(&t[t.len() - b.len() - 1..])]);
    }
    if let Some((a, b)) = t.split_once('|').filter(|(a, _)| a.len() > 2 && a.chars().all(|x| x.is_ascii_uppercase())) {
        return Clase::Varias(vec![clase(a), clase(b)]);
    }
    let (c, pide) = t.split_once('+').map_or((t, vec![]), |(c, p)| (c, p.split('+').collect()));
    if let Some(l) = c.strip_prefix('<') {
        return Clase::Verbo(l.trim_end_matches('>').split('|').collect(), pide);
    }
    if c.len() > 1 && c.chars().all(|x| x.is_ascii_uppercase()) { Clase::Tipo(c, pide) } else { Clase::Palabras(c.split('|').collect()) }
}

fn de_lugar(c: &Clase) -> bool {
    !matches!(c, Clase::Tipo("INI" | "FIN" | "PRIMERA" | "CERO", _))
}

/// Las reglas de una línea: una por cada forma de quitar lo que puede faltar.
fn lee(l: &Linea, regla: &'static str, o: &mut Vec<Regla>) {
    let (firme, patron) = l.0.strip_prefix("? ").map_or((true, l.0), |p| (false, p));
    let trozos: Vec<&'static str> = patron.split(' ').collect();
    let libres = trozos.iter().filter(|t| t.trim_start_matches('[').starts_with('?') && t.len() > 1).count();
    for falta in 0..1usize << libres {
        let (mut piezas, mut a, mut b, mut n, mut libre) = (vec![], 0, 0, 0, 0);
        for t in &trozos {
            let (t, abre) = t.strip_prefix('[').map_or((*t, false), |t| (t, true));
            let (t, cierra) = t.strip_suffix(']').map_or((t, false), |t| (t, true));
            if abre {
                a = n;
            }
            let modo = [("!^", Modo::NoAntes), ("!>", Modo::NoLuego), ("!", Modo::NoSigue), ("~", Modo::NoPrecede), ("^", Modo::Antes), (">", Modo::Luego)];
            let (t, modo) = modo.iter().find_map(|(p, m)| t.strip_prefix(p).filter(|t| !t.is_empty()).map(|t| (t, *m))).unwrap_or((t, Modo::Toma));
            let (t, quita) = match t.strip_prefix('?').filter(|t| !t.is_empty()) {
                Some(t) => {
                    libre += 1;
                    (t, falta >> (libre - 1) & 1 == 1)
                }
                None => (t, false),
            };
            if !quita {
                let c = clase(t);
                n += usize::from(modo == Modo::Toma && de_lugar(&c));
                piezas.push(Pieza { modo, clase: c });
            }
            if cierra {
                b = n;
            }
        }
        o.push(Regla { piezas, a, b, ancla: 0, bien: l.1.split('/').collect(), mensaje: l.2, regla, firme });
    }
}

impl Tabla {
    fn nueva(grupos: &[(&'static str, &[Linea])]) -> Tabla {
        let mut reglas = vec![];
        for (regla, lineas) in grupos {
            for l in *lineas {
                lee(l, regla, &mut reglas);
            }
        }
        let mut t = Tabla { reglas: vec![], palabras: HashMap::new(), verbos: HashMap::new(), sueltas: vec![] };
        for (k, mut r) in reglas.into_iter().enumerate() {
            let toma: Vec<&Pieza> = r.piezas.iter().filter(|p| p.modo == Modo::Toma && de_lugar(&p.clase)).collect();
            // La palabra más larga es la que menos veces sale.
            let larga = toma.iter().enumerate().filter_map(|(n, p)| match &p.clase {
                Clase::Palabras(w) if w.iter().all(|w| w.starts_with(char::is_alphabetic)) => Some((w.iter().map(|w| w.len()).min().unwrap_or(0), n, w.clone())),
                _ => None,
            }).max_by_key(|x| x.0);
            let verbo = toma.iter().enumerate().find_map(|(n, p)| match &p.clase { Clase::Verbo(l, _) => Some((n, l.clone())), _ => None });
            if let Some((_, n, w)) = larga.filter(|l| l.0 > 3 || verbo.is_none()) {
                r.ancla = n;
                for w in w {
                    t.palabras.entry(w).or_default().push(k);
                }
            } else if let Some((n, l)) = verbo {
                r.ancla = n;
                for l in l {
                    t.verbos.entry(l).or_default().push(k);
                }
            } else {
                t.sueltas.push(k);
            }
            t.reglas.push(r);
        }
        t
    }
}

pub(super) fn tabla(grupos: &[(&'static str, &[Linea])]) -> &'static Tabla {
    static T: OnceLock<Tabla> = OnceLock::new();
    T.get_or_init(|| Tabla::nueva(grupos))
}

impl Lector<'_> {
    pub(super) fn patrones(&self, t: &Tabla, i: usize) {
        let mut ya: Vec<usize> = t.palabras.get(self.t(i)).cloned().unwrap_or_default();
        for (l, e) in self.lee(i) {
            if e.starts_with('V') && let Some(r) = t.verbos.get(l.as_str()) {
                ya.extend(r);
            }
        }
        ya.extend(&t.sueltas);
        ya.sort_unstable();
        ya.dedup();
        for k in ya {
            let r = &t.reglas[k];
            if i < r.ancla || !r.firme && !self.fondo {
                continue;
            }
            if let Some(p) = self.casa(r, i - r.ancla) && self.propone(r, &p) {
                return;
            }
        }
    }

    /// Dónde cae cada pieza si la regla empieza en `i`.
    fn casa(&self, r: &Regla, i: usize) -> Option<Vec<usize>> {
        let (mut k, mut p) = (i, vec![]);
        for z in &r.piezas {
            let vale = match z.modo {
                Modo::Toma if !de_lugar(&z.clase) => self.cabe(k, &z.clase),
                Modo::Toma => {
                    let v = k < self.x.f.len() && self.cabe(k, &z.clase);
                    p.push(k);
                    k += 1;
                    v
                }
                Modo::NoSigue => !self.cabe(k, &z.clase),
                Modo::NoPrecede => if let Clase::Tipo("INI" | "PRIMERA" | "CERO", _) = z.clase { !self.cabe(k, &z.clase) } else { k == 0 || !self.cabe(k - 1, &z.clase) },
                Modo::Antes => (0..k).any(|j| self.cabe(j, &z.clase)),
                Modo::NoAntes => !(0..k).any(|j| self.cabe(j, &z.clase)),
                Modo::Luego => (k..self.x.f.len()).any(|j| self.cabe(j, &z.clase)),
                Modo::NoLuego => !(k..self.x.f.len()).any(|j| self.cabe(j, &z.clase)),
            };
            if !vale {
                return None;
            }
        }
        // Un nombre propio no se toca.
        (p[r.a..r.b].iter().all(|j| *j == i || *j == 0 || !self.x.palabra(*j) || self.x.f[*j].txt == self.x.b[*j]) || self.x.f[i].txt.chars().all(|c| !c.is_lowercase())).then_some(p)
    }

    fn pide(&self, k: usize, lemas: Option<&[&str]>, pide: &[&str]) -> bool {
        pide.is_empty() || self.verbos(k).iter().any(|v| lemas.is_none_or(|l| l.contains(&v.lema.as_str())) && pide.iter().all(|q| match *q {
            "1" | "2" | "3" => q.starts_with(v.persona),
            "s" => v.numero == 'S',
            "p" => v.numero == 'P',
            "subj" => v.modo == 'S',
            "ind" => v.modo == 'I',
            "imp" => v.modo == 'M',
            // «Vestís» es también de «vos».
            "vosotros" => v.persona == '2' && v.numero == 'P' && !self.t(k).ends_with("ís"),
            "pret" => v.modo == 'I' && v.tiempo == 'S',
            "pres" => v.tiempo == 'P',
            _ => false,
        }))
    }

    fn cabe(&self, k: usize, c: &Clase) -> bool {
        match c {
            Clase::Varias(l) => l.iter().any(|c| self.cabe(k, c)),
            Clase::Palabras(l) => self.x.b.get(k).is_some_and(|w| l.contains(&w.as_str())),
            Clase::Verbo(l, p) => self.lee(k).iter().any(|(x, e)| e.starts_with('V') && l.contains(&x.as_str())) && self.conjugado(k) && self.pide(k, Some(l), p),
            Clase::Tipo(t, p) => match *t {
                "INI" => self.x.abre(k),
                // Solo el principio de la oración, no lo que va tras una coma.
                "CERO" => k == 0 || matches!(self.t(k - 1), "." | "?" | "!" | "¿" | "¡" | ";"),
                // Al empezar la frase o tras un signo, no tras una conjunción.
                "PRIMERA" => k == 0 || self.x.f[k - 1].tipo == Tipo::Signo && !matches!(self.t(k - 1), ")" | "»" | "”" | "\"" | "-" | "/" | "%"),
                "FIN" => self.x.acaba(k),
                "SIGNO" => self.x.f.get(k).is_some_and(|f| f.tipo == Tipo::Signo),
                "PAL" => self.x.palabra(k),
                "LLANA" => self.x.llana(k),
                "MAY" => self.x.palabra(k) && empieza_mayuscula(&self.x.f[k].txt),
                "NUM" => self.x.f.get(k).is_some_and(|f| f.tipo == Tipo::Cifra) || self.es(k, "dos tres cuatro cinco seis siete ocho nueve diez once doce trece catorce quince veinte treinta cuarenta cincuenta sesenta setenta ochenta noventa"),
                "VERBO" => self.es_verbo(k) && self.pide(k, None, p),
                // Una forma que puede ser también otra cosa.
                "FORMA" => self.pide(k, None, p) && !self.verbos(k).is_empty(),
                "INF" => self.es_infinitivo(k) && self.x.llana(k) && self.nombre(k).is_none() && !self.es(k, "ser estar ayer") || self.es(k, "ser estar hacer"),
                "GER" => self.es_gerundio(k),
                "PART" => self.participio(k),
                "DET" => self.determinante(k).is_some(),
                "CLIT" => self.es(k, "me te se le nos os les lo la los las"),
                "ADJ" => self.x.llana(k) && !self.adjetivos(k).is_empty(),
                "NOM" => self.nombre(k).is_some(),
                "NOMS" => self.nombre(k).is_some_and(|n| n.2 == 'S'),
                "NOMP" => self.nombre(k).is_some_and(|n| n.2 == 'P'),
                "SOLONOM" => self.nombre(k).is_some() && self.x.c(k).is_some_and(|c| c.solo(&["N"])),
                "PERS" => self.persona_propia(k) || self.lee(k).iter().any(|(l, e)| e.starts_with("NC") && (en(l, PERSONA) || en(l, CARGO) || en(l, GENTE))),
                "COSA" => self.nombre(k).is_some() && !self.lee(k).iter().any(|(l, e)| e.starts_with("NC") && (en(l, PERSONA) || en(l, CARGO) || en(l, GENTE) || en(l, TIEMPO))),
                "CARGO" => self.lee(k).iter().any(|(l, _)| en(l, CARGO)),
                "CUERPO" => self.lee(k).iter().any(|(l, e)| e.starts_with("NC") && en(l, CUERPO)),
                // «Hacerlo», «decírselo».
                "INFLO" => self.es_infinitivo(k) && ["rlo", "rla", "rlos", "rlas"].iter().any(|s| self.t(k).ends_with(s)),
                "INFNOS" => self.es_infinitivo(k) && self.t(k).ends_with("rnos"),
                "INFSE" => self.es_infinitivo(k) && self.t(k).ends_with("rse"),
                _ => false,
            },
        }
    }

    fn propone(&self, r: &Regla, p: &[usize]) -> bool {
        let (a, b) = (p[r.a], p[r.b - 1] + 1);
        let escrito = self.x.b[a..b].join(" ");
        let bien: Vec<String> = r.bien.iter().filter_map(|b| self.rellena(b, &p[r.a..r.b])).filter(|w| *w != escrito).collect();
        let bien: Vec<&str> = bien.iter().map(String::as_str).collect();
        if bien.is_empty() {
            return false;
        }
        let msg = if r.mensaje.is_empty() { format!("Se dice «{}».", bien[0]) } else { r.mensaje.into() };
        self.pon(r.firme, a, b, r.regla, msg, &bien);
        true
    }

    fn rellena(&self, t: &str, p: &[usize]) -> Option<String> {
        let mut o = String::new();
        let mut c = t.chars().peekable();
        while let Some(x) = c.next() {
            match x {
                '$' => o.push_str(self.t(p[c.next()?.to_digit(10)? as usize - 1])),
                '{' => {
                    let k = p[c.next()?.to_digit(10)? as usize - 1];
                    let op: String = c.by_ref().take_while(|x| *x != '}').collect();
                    o.push_str(&self.opera(k, &op)?);
                }
                _ => o.push(x),
            }
        }
        Some(o)
    }

    pub(super) fn opera(&self, k: usize, op: &str) -> Option<String> {
        let w = self.t(k);
        if let Some(a) = op.strip_prefix('=') {
            return self.lee(k).iter().filter(|(_, e)| e.starts_with('V')).map(|x| x.0.clone()).find_map(|de| self.de_otro(k, &de, a));
        }
        // La misma forma en otra persona o en otro modo: `#3p`, `#subj`.
        if let Some(a) = op.strip_prefix('#') {
            if a.is_empty() {
                return Some(w.into());
            }
            let v = self.verbos(k).into_iter().find(|v| match a { "3p" => v.persona == '1' || v.persona == '3' && v.numero == 'S', "s" => v.numero == 'P', "subj" => v.modo != 'S', _ => true })?;
            return match a {
                "s" => self.conjuga(&v, v.modo, v.tiempo, v.persona, 'S'),
                "p" => self.conjuga(&v, v.modo, v.tiempo, v.persona, 'P'),
                "3p" => self.conjuga(&v, v.modo, v.tiempo, '3', 'P'),
                "2p" => self.conjuga(&v, v.modo, v.tiempo, '2', 'P'),
                "subj" => self.conjuga(&v, 'S', 'P', v.persona, v.numero),
                "inf" => Some(v.lema.clone()),
                _ => None,
            };
        }
        let n = self.nombre(k).map(|n| (n.1, n.2)).or_else(|| self.adjetivos(k).first().map(|a| (a.2, a.3)));
        // `:el`, `:cuyo`: la forma que concuerda con ese nombre.
        if let Some(a) = op.strip_prefix(':') {
            let (g, n) = n?;
            // «El cabeza de lista» no es la de uno.
            let g = if g == 'C' && en(w, CUERPO) && w.ends_with('a') { 'F' } else { g };
            let f: [&str; 4] = match a {
                "el" => ["el", "la", "los", "las"],
                "del" => ["del", "de la", "de los", "de las"],
                "al" => ["al", "a la", "a los", "a las"],
                "un" => ["un", "una", "unos", "unas"],
                "cuyo" => ["cuyo", "cuya", "cuyos", "cuyas"],
                "mucho" => ["mucho", "mucha", "muchos", "muchas"],
                _ => return None,
            };
            let tonica = g == 'F' && n == 'S' && en(w, A_TONICA) && matches!(a, "el" | "del" | "al" | "un");
            return Some(f[usize::from(g == 'F' && !tonica) + 2 * usize::from(n == 'P')].into());
        }
        match op {
            // «Preocuparnos» → «preocuparse».
            "se" => w.strip_suffix("nos").map(|r| format!("{r}se")),
            // «Decirlo» → «decírselo».
            "selo" => {
                let (r, c) = ["lo", "la", "los", "las"].iter().find_map(|s| w.strip_suffix(s).filter(|r| r.ends_with('r')).map(|r| (r, *s)))?;
                let n = r.chars().count();
                let r: String = r.chars().enumerate().map(|(j, x)| if j + 2 == n { match x { 'a' => 'á', 'e' => 'é', 'i' => 'í', _ => x } } else { x }).collect();
                Some(format!("{r}se{c}"))
            }
            "sin" => ["los", "las", "lo", "la"].iter().find_map(|s| w.strip_suffix(s).filter(|r| r.ends_with('r'))).map(String::from),
            // «Sentarse» → «sentaos»; «venir» → «venid».
            "vos" => match w.strip_suffix("rse") {
                Some("i") => Some("idos".into()),
                Some(r) => Some(match r.strip_suffix('i') { Some(r) => format!("{r}íos"), None => format!("{r}os") }),
                None => w.strip_suffix('r').map(|r| format!("{r}d")),
            },
            "s" => Some(format!("{w}{}", if w.ends_with(['a', 'e', 'o', 'i', 'á', 'é']) { "s" } else { "es" })),
            _ => None,
        }
    }
}
