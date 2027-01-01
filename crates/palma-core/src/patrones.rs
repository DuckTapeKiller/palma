//! Lee y aplica las reglas de LanguageTool, que viajan con su diccionario en un archivo aparte (`languagetool.dat`).
//! Este código es propio; las reglas y el diccionario son de LanguageTool (LGPL 2.1 o posterior). Sin ese archivo, Palma funciona igual.
//! El formato de las reglas se explica en `datos/languagetool/convierte.py` y, lo que solo tiene el inglés, en `datos/languagetool-en/convierte.py`.
use crate::avisos::{PATRON_CONFUSION, PATRON_GRAMATICA, PATRON_ORTOGRAFIA, PATRON_TILDE};
use crate::letras::{empieza_mayuscula, mayuscula};
use crate::reglas::Hallazgo;
use crate::texto::{Ficha, Tipo};
use regex_lite::Regex;
use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Vueltas que se dan como mucho a una regla en una frase; pasadas, se calla.
const VUELTAS: u32 = 20_000;
/// Palabras cuyas lecturas se recuerdan.
const TOPE: usize = 20_000;

// ---------------------------------------------------------------- diccionario

/// El diccionario de LanguageTool tal como lo reparte: un autómata CFSA2 (biblioteca Morfologik), con cada palabra seguida de su lema y su etiqueta.
struct Automata {
    b: Vec<u8>,
    letras: Vec<u8>,
    raiz: usize,
    /// Lo que separa la palabra, el lema y la etiqueta.
    corte: u8,
    /// Si detrás de la etiqueta va una letra con lo corriente que es la palabra.
    frecuencia: bool,
}

struct Arco {
    letra: u8,
    marcas: u8,
    destino: Option<usize>,
    sigue: usize,
}

const FINAL: u8 = 32;
const ULTIMO: u8 = 64;
const JUNTO: u8 = 128;

impl Automata {
    fn nuevo(b: &[u8], ingles: bool) -> Result<Self, String> {
        let mal = || "diccionario de LanguageTool dañado".to_string();
        if b.get(..5) != Some(b"\\fsa\xc6") {
            return Err(mal());
        }
        let n = usize::from(*b.get(7).ok_or_else(mal)?);
        let letras = b.get(8..8 + n).ok_or_else(mal)?.to_vec();
        let mut a = Automata { b: b[8 + n..].to_vec(), letras, raiz: 0, corte: if ingles { b'+' } else { b'_' }, frecuencia: !ingles };
        a.raiz = a.arco(0).and_then(|x| a.destino(&x)).ok_or_else(mal)?;
        Ok(a)
    }
    fn arco(&self, i: usize) -> Option<Arco> {
        let marcas = *self.b.get(i)?;
        let mut j = i + 1;
        let letra = match marcas & 31 {
            0 => {
                j += 1;
                *self.b.get(j - 1)?
            }
            k => *self.letras.get(usize::from(k))?,
        };
        let mut destino = None;
        if marcas & JUNTO == 0 {
            let (mut v, mut s) = (0usize, 0);
            loop {
                let x = *self.b.get(j)?;
                j += 1;
                v |= usize::from(x & 127) << s;
                s += 7;
                if x < 128 {
                    break;
                }
                if s > 28 {
                    return None;
                }
            }
            destino = Some(v);
        }
        Some(Arco { letra, marcas, destino, sigue: j })
    }
    /// El nodo al que lleva un arco; los «juntos» llevan al que está justo detrás de este.
    fn destino(&self, a: &Arco) -> Option<usize> {
        if a.destino.is_some() {
            return a.destino;
        }
        let (mut m, mut i) = (a.marcas, a.sigue);
        while m & ULTIMO == 0 {
            let x = self.arco(i)?;
            (m, i) = (x.marcas, x.sigue);
        }
        Some(i)
    }
    fn baja(&self, mut nodo: usize, t: &[u8]) -> Option<usize> {
        for c in t {
            let mut i = nodo;
            nodo = loop {
                let a = self.arco(i)?;
                if a.letra == *c {
                    break self.destino(&a).filter(|d| *d != 0)?;
                }
                if a.marcas & ULTIMO != 0 {
                    return None;
                }
                i = a.sigue;
            };
        }
        Some(nodo)
    }
    fn finales(&self, nodo: usize, pre: &mut Vec<u8>, o: &mut Vec<Vec<u8>>, quedan: &mut u32) {
        let mut i = nodo;
        // Un archivo dañado podría dar vueltas: ninguna entrada es tan larga ni tiene tantas lecturas.
        while pre.len() < 120 && *quedan > 0 {
            *quedan -= 1;
            let Some(a) = self.arco(i) else { return };
            pre.push(a.letra);
            if a.marcas & FINAL != 0 {
                o.push(pre.clone());
            }
            if let Some(d) = self.destino(&a).filter(|d| *d != 0) {
                self.finales(d, pre, o, quedan);
            }
            pre.pop();
            if a.marcas & ULTIMO != 0 {
                return;
            }
            i = a.sigue;
        }
    }
    /// Las palabras que cuelgan de un nodo y vienen de `lema`. Las que llevan pronombres pegados, tan largas, no se miran.
    fn parientes(&self, nodo: usize, w: &mut Vec<u8>, lema: &[u8], o: &mut Vec<(String, String)>, quedan: &mut u32) {
        let mut i = nodo;
        while w.len() < lema.len() + 7 && *quedan > 0 {
            *quedan -= 1;
            let Some(a) = self.arco(i) else { return };
            if let Some(d) = self.destino(&a).filter(|d| *d != 0) {
                if a.letra == self.corte {
                    let mut l = vec![];
                    self.finales(d, &mut vec![], &mut l, &mut 4000);
                    for x in l {
                        let Some((q, resto)) = x.split_first() else { continue };
                        let Some(c) = resto.iter().position(|b| *b == self.corte) else { continue };
                        let Some(queda) = q.checked_sub(b'A').and_then(|q| w.len().checked_sub(usize::from(q))) else { continue };
                        if w[..queda].iter().chain(&resto[..c]).ne(lema) {
                            continue;
                        }
                        let e = resto.get(c + 1..resto.len() - usize::from(self.frecuencia)).unwrap_or(&[]);
                        if let (Ok(f), Ok(e)) = (String::from_utf8(w.clone()), String::from_utf8(e.to_vec())) && !e.contains(':') {
                            o.push((f, e));
                        }
                    }
                } else {
                    w.push(a.letra);
                    self.parientes(d, w, lema, o, quedan);
                    w.pop();
                }
            }
            if a.marcas & ULTIMO != 0 {
                return;
            }
            i = a.sigue;
        }
    }
    /// Las lecturas de una palabra: lema y etiqueta.
    fn lecturas(&self, w: &str) -> Vec<(String, String)> {
        let mut k = w.as_bytes().to_vec();
        k.push(self.corte);
        let Some(n) = self.baja(self.raiz, &k) else { return vec![] };
        let mut o = vec![];
        self.finales(n, &mut vec![], &mut o, &mut 4000);
        // «Car_VMIS3S0P»: quita 2 bytes a «llegó» y pon «ar»; la última letra es la frecuencia.
        o.iter()
            .filter_map(|x| {
                let (quita, resto) = x.split_first()?;
                let c = resto.iter().position(|b| *b == self.corte).unwrap_or(resto.len());
                let mut l = w.as_bytes().get(..w.len().checked_sub(usize::from(quita.checked_sub(b'A')?))?)?.to_vec();
                l.extend(&resto[..c]);
                let e = resto.get((c + 1).min(resto.len())..resto.len() - usize::from(self.frecuencia))?;
                Some((String::from_utf8(l).ok()?, String::from_utf8(e.to_vec()).ok()?))
            })
            .collect()
    }
}

// ---------------------------------------------------------------- reglas

/// Una expresión que se compila la primera vez que hace falta.
struct Expresion(String, OnceCell<Option<Regex>>);

impl Expresion {
    fn nueva(p: &str) -> Self {
        Expresion(p.into(), OnceCell::new())
    }
    fn va(&self, t: &str) -> bool {
        self.1.get_or_init(|| Regex::new(&format!("^(?:{})$", self.0)).ok()).as_ref().is_some_and(|r| r.is_match(t))
    }
}

enum Texto {
    Nada,
    Una(String),
    Varias(usize),
    Expresion(usize),
    /// Lo mismo que otra ficha de la regla.
    Cita(Trozo),
}

#[derive(Default, Clone, Copy)]
struct Marcas {
    /// Distingue mayúsculas.
    caja: bool,
    lema: bool,
    niega: bool,
    niega_etiqueta: bool,
    marcada: bool,
    con_espacio: bool,
    sin_espacio: bool,
}

struct Condicion {
    m: Marcas,
    texto: Texto,
    etiqueta: Option<usize>,
}

enum Que {
    Una(Condicion),
    Todas(Vec<Pieza>),
    Alguna(Vec<Pieza>),
}

struct Pieza {
    que: Que,
    marcada: bool,
    min: usize,
    max: usize,
    salto: usize,
    /// Con el sitio que miran: la misma ficha (0), la de antes (-1) o la de después (1).
    excepciones: Vec<(i8, Condicion)>,
}

enum Trozo {
    Fijo(String),
    Ficha { n: usize, caja: char, cambio: Option<(Expresion, String)> },
    /// Otra forma de la palabra de esa ficha, o de `lema`.
    Forma { n: usize, caja: char, etiqueta: Expresion, exacta: bool, lema: String, cambio: String },
}

/// Lo que hace con las lecturas de una palabra una regla de las que se miran antes.
#[derive(Clone, Copy, PartialEq)]
enum Accion {
    /// Deja solo las lecturas con esa etiqueta, si hay alguna.
    Filtra,
    /// Lo mismo en cada ficha, con la etiqueta que le pide la regla.
    FiltraTodas,
    Quita,
    Pone,
    Cambia,
}

/// Decide qué es una palabra según lo que la rodea: «watch» es verbo en «I watch» y nombre en «my watch».
struct Previa {
    accion: Accion,
    etiqueta: Option<Expresion>,
    /// Lema (vacío, el de la palabra) y etiqueta que se ponen o se quitan en cada ficha.
    lecturas: Vec<(String, Option<u16>)>,
    patron: Vec<Pieza>,
    anulan: Vec<Vec<Pieza>>,
}

struct Regla {
    nombre: String,
    grupo: &'static str,
    prioridad: i32,
    mensaje: Vec<Trozo>,
    propuestas: Vec<Vec<Trozo>>,
    patron: Vec<Pieza>,
    anulan: Vec<Vec<Pieza>>,
}

/// Cada etiqueta contra cada expresión: 0 sin mirar, 1 sí, 2 no.
struct Etiqueta(Expresion, RefCell<Vec<u8>>);

type Lecturas = Rc<Vec<(String, u16)>>;

/// Bajo qué palabras y lemas se mira cada regla.
#[derive(Default)]
struct Indice {
    por_palabra: HashMap<String, Vec<u32>>,
    por_lema: HashMap<String, Vec<u32>>,
    siempre: Vec<u32>,
}

pub struct Patrones {
    dic: Automata,
    reglas: Vec<Regla>,
    conjuntos: Vec<HashSet<String>>,
    expresiones: Vec<Expresion>,
    etiquetas: Vec<Etiqueta>,
    nombres: Vec<String>,
    numero: HashMap<String, u16>,
    ingles: bool,
    /// Para formar palabras: `go|VBZ` → `goes`.
    formas: Option<Automata>,
    previas: Vec<Previa>,
    /// Nombres y expresiones de varias palabras con su etiqueta, por la primera.
    expresiones_hechas: HashMap<String, Vec<(String, u16)>>,
    indice: Indice,
    indice_previas: Indice,
    /// Palabras que siempre están mal, con lo que se quiso decir.
    malas: HashMap<String, Vec<String>>,
    recuerda: RefCell<HashMap<String, Lecturas>>,
}

/// Una ficha de la frase como la ven las reglas. La primera es el principio de la frase.
struct Vista {
    txt: String,
    baja: String,
    sep: bool,
    principio: bool,
    lecturas: Lecturas,
}

const PRINCIPIO: &str = "SENT_START";
const FIN: &str = "SENT_END";

struct Lector<'a> {
    lineas: std::iter::Peekable<std::str::Lines<'a>>,
    expresiones: Vec<Expresion>,
    etiquetas: Vec<Etiqueta>,
    n_expresion: HashMap<String, usize>,
    n_etiqueta: HashMap<String, usize>,
}

impl Lector<'_> {
    fn condicion(&mut self, marcas: &str, texto: &str, etiqueta: &str) -> Option<Condicion> {
        let h = |c: char| marcas.contains(c);
        let m = Marcas { caja: h('c'), lema: h('i'), niega: h('n'), niega_etiqueta: h('N'), marcada: h('m'), con_espacio: h('s'), sin_espacio: h('S') };
        let texto = match texto.chars().next() {
            None => Texto::Nada,
            Some('=') => Texto::Una(texto[1..].into()),
            Some('@') => Texto::Cita(trozo(&texto[1..])?),
            Some('#') => Texto::Varias(texto[1..].parse().ok()?),
            Some('~') => {
                let l = self.expresiones.len();
                let n = *self.n_expresion.entry(texto[1..].into()).or_insert(l);
                if n == l {
                    self.expresiones.push(Expresion::nueva(&texto[1..]));
                }
                Texto::Expresion(n)
            }
            _ => return None,
        };
        let etiqueta = (!etiqueta.is_empty()).then(|| {
            let l = self.etiquetas.len();
            let n = *self.n_etiqueta.entry(etiqueta.into()).or_insert(l);
            if n == l {
                self.etiquetas.push(Etiqueta(Expresion::nueva(etiqueta), RefCell::default()));
            }
            n
        });
        Some(Condicion { m, texto, etiqueta })
    }
    fn pieza(&mut self) -> Option<Pieza> {
        let c: Vec<&str> = self.lineas.next()?.split('\t').collect();
        if let ["&" | "|", n, ..] = c[..] {
            let v = (0..n.parse().ok()?).map(|_| self.pieza()).collect::<Option<Vec<_>>>()?;
            return Some(Pieza { que: if c[0] == "&" { Que::Todas(v) } else { Que::Alguna(v) }, marcada: c.len() > 2, min: 1, max: 1, salto: 0, excepciones: vec![] });
        }
        let ["T", m, min, max, salto, texto, etiqueta] = c[..] else { return None };
        let que = self.condicion(m, texto, etiqueta)?;
        let mut p = Pieza { marcada: que.m.marcada, que: Que::Una(que), min: min.parse().ok()?, max: max.parse().ok()?, salto: salto.parse().ok()?, excepciones: vec![] };
        while let Some(l) = self.lineas.next_if(|l| l.starts_with("X\t")) {
            let ["X", m, texto, etiqueta] = l.split('\t').collect::<Vec<_>>()[..] else { return None };
            let (sitio, m) = [("-", -1), ("+", 1), ("0", 0)].into_iter().find_map(|(s, d)| Some((d, m.strip_prefix(s)?)))?;
            let q = self.condicion(m, texto, etiqueta)?;
            p.excepciones.push((sitio, q));
        }
        Some(p)
    }
    fn piezas(&mut self) -> Option<Vec<Pieza>> {
        let mut v = vec![];
        while self.lineas.peek().is_some_and(|l| l.starts_with(['T', '&', '|'])) {
            v.push(self.pieza()?);
        }
        (!v.is_empty()).then_some(v)
    }
}

fn trozo(x: &str) -> Option<Trozo> {
    if let Some(t) = x.strip_prefix('=') {
        return Some(Trozo::Fijo(t.into()));
    }
    let (forma, x) = x.strip_prefix('*').map_or((false, x), |x| (true, x));
    let mut p = x.splitn(3, ':');
    let (n, caja, c) = (p.next()?.parse().ok()?, p.next()?.chars().next()?, p.next()?);
    if forma {
        let [etiqueta, modo, lema, cambio] = c.split('\u{1f}').collect::<Vec<_>>()[..] else { return None };
        return Some(Trozo::Forma { n, caja, etiqueta: Expresion::nueva(etiqueta), exacta: modo == "e", lema: lema.into(), cambio: cambio.into() });
    }
    Some(Trozo::Ficha { n, caja, cambio: c.split_once('\u{1f}').map(|(a, b)| (Expresion::nueva(a), b.to_string())) })
}

fn trozos(l: &str) -> Option<Vec<Trozo>> {
    l.split('\t').skip(1).map(trozo).collect()
}

impl Patrones {
    /// El contenido de `languagetool.dat`.
    pub fn lee(b: &[u8]) -> Result<Self, String> {
        let s = crate::datos::separa(b)?;
        let sec = |n: &str| s.iter().find(|x| x.0 == n).map(|x| x.1).ok_or_else(|| format!("falta la sección «{n}»"));
        let t = std::str::from_utf8(sec("reglas")?).map_err(|e| e.to_string())?;
        let formas = s.iter().find(|x| x.0 == "formas").map(|x| x.1);
        let mut p = Self::nuevo(sec("diccionario")?, t, formas)?;
        let Ok(c) = sec("correcciones") else { return Ok(p) };
        let c = std::str::from_utf8(c).map_err(|e| e.to_string())?;
        p.malas = c.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(m, b)| (m.into(), b.split('|').map(String::from).collect())).collect();
        Ok(p)
    }

    /// Lo que se quiso decir con una palabra que siempre está mal.
    pub fn mala(&self, w: &str) -> Option<&[String]> {
        self.malas.get(w).map(Vec::as_slice)
    }

    /// Con `formas`, el diccionario y las reglas son los del inglés.
    pub fn nuevo(dic: &[u8], reglas: &str, formas: Option<&[u8]>) -> Result<Self, String> {
        let ingles = formas.is_some();
        let mut l = Lector { lineas: reglas.lines().peekable(), expresiones: vec![], etiquetas: vec![], n_expresion: HashMap::new(), n_etiqueta: HashMap::new() };
        let mut p = Patrones {
            dic: Automata::nuevo(dic, ingles)?,
            reglas: vec![],
            conjuntos: vec![],
            expresiones: vec![],
            etiquetas: vec![],
            nombres: vec![],
            numero: HashMap::new(),
            ingles,
            formas: formas.map(|b| Automata::nuevo(b, true)).transpose()?,
            previas: vec![],
            expresiones_hechas: HashMap::new(),
            indice: Indice::default(),
            indice_previas: Indice::default(),
            malas: HashMap::new(),
            recuerda: RefCell::default(),
        };
        let mut en_previa = false;
        while let Some(x) = l.lineas.next() {
            let mal = || format!("línea de las reglas mal formada: {x}");
            let c: Vec<&str> = x.split('\t').collect();
            match c[..] {
                ["L", e] => {
                    p.nombres = e.split(' ').chain(["Z", "_PUNCT", "UNKNOWN", PRINCIPIO, FIN]).map(String::from).collect();
                    p.numero = p.nombres.iter().enumerate().map(|(i, n)| (n.clone(), i as u16)).collect();
                }
                ["F", w, e] => {
                    let e = *p.numero.get(e).ok_or_else(mal)?;
                    p.expresiones_hechas.entry(w.split(' ').next().unwrap_or(w).to_lowercase()).or_default().push((w.into(), e));
                }
                ["D", _, accion, e] => {
                    let accion = match accion {
                        "filter" => Accion::Filtra,
                        "filterall" => Accion::FiltraTodas,
                        "remove" => Accion::Quita,
                        "add" => Accion::Pone,
                        "replace" => Accion::Cambia,
                        _ => return Err(mal()),
                    };
                    en_previa = true;
                    p.previas.push(Previa { accion, etiqueta: (!e.is_empty()).then(|| Expresion::nueva(e)), lecturas: vec![], patron: vec![], anulan: vec![] });
                }
                ["W", lema, e] => {
                    let e = if e.is_empty() { None } else { Some(*p.numero.get(e).ok_or_else(mal)?) };
                    p.previas.last_mut().ok_or_else(mal)?.lecturas.push((lema.into(), e));
                }
                ["C", w] => p.conjuntos.push(w.split(' ').map(String::from).collect()),
                ["R", nombre, g, pr] => {
                    en_previa = false;
                    let grupo = match g {
                        "c" if ingles => "en-confusiones",
                        "o" if ingles => "en-ortografia",
                        "s" if ingles => "en-signos",
                        _ if ingles => "en-gramatica",
                        "t" => PATRON_TILDE,
                        "c" => PATRON_CONFUSION,
                        "o" => PATRON_ORTOGRAFIA,
                        _ => PATRON_GRAMATICA,
                    };
                    p.reglas.push(Regla { nombre: nombre.into(), grupo, prioridad: pr.parse().map_err(|_| mal())?, mensaje: vec![], propuestas: vec![], patron: vec![], anulan: vec![] });
                }
                [k @ ("P" | "A"), ..] if en_previa => {
                    let q = l.piezas().ok_or_else(mal)?;
                    let r = p.previas.last_mut().ok_or_else(mal)?;
                    if k == "P" { r.patron = q } else { r.anulan.push(q) }
                }
                [k @ ("M" | "S" | "P" | "A"), ..] => {
                    let r = p.reglas.last_mut().ok_or_else(mal)?;
                    match k {
                        "M" => r.mensaje = trozos(x).ok_or_else(mal)?,
                        "S" => r.propuestas.push(trozos(x).ok_or_else(mal)?),
                        "P" => r.patron = l.piezas().ok_or_else(mal)?,
                        _ => r.anulan.push(l.piezas().ok_or_else(mal)?),
                    }
                }
                _ => return Err(mal()),
            }
        }
        if let Some(r) = p.reglas.iter().find(|r| r.patron.is_empty()) {
            return Err(format!("la regla {} no tiene patrón", r.nombre));
        }
        p.expresiones = l.expresiones;
        p.etiquetas = l.etiquetas;
        if p.previas.iter().any(|r| r.patron.is_empty()) {
            return Err("una regla de las que se miran antes no tiene patrón".into());
        }
        p.indice = p.indice(p.reglas.iter().map(|r| &r.patron));
        p.indice_previas = p.indice(p.previas.iter().map(|r| &r.patron));
        Ok(p)
    }

    /// Cada regla se apunta bajo las palabras de su ficha obligatoria con menos posibilidades.
    fn indice<'a>(&self, patrones: impl Iterator<Item = &'a Vec<Pieza>>) -> Indice {
        let mut o = Indice::default();
        for (i, patron) in patrones.enumerate() {
            let i = i as u32;
            let mejor = patron
                .iter()
                .filter(|p| p.min > 0)
                .filter_map(|p| match &p.que {
                    Que::Una(c) if !c.m.niega => match &c.texto {
                        Texto::Una(w) => Some((1, c.m.lema, vec![w])),
                        Texto::Varias(k) => self.conjuntos.get(*k).map(|s| (s.len(), c.m.lema, s.iter().collect())),
                        _ => None,
                    },
                    _ => None,
                })
                .min_by_key(|x| x.0);
            let Some((_, lema, w)) = mejor else {
                o.siempre.push(i);
                continue;
            };
            let donde = if lema { &mut o.por_lema } else { &mut o.por_palabra };
            for x in w {
                let v = donde.entry(x.to_lowercase()).or_default();
                if v.last() != Some(&i) {
                    v.push(i);
                }
            }
        }
        o
    }

    /// Si el diccionario de LanguageTool conoce la palabra, escrita así.
    pub fn conoce(&self, w: &str) -> bool {
        !w.contains(char::from(self.dic.corte)) && !self.dic.lecturas(w).is_empty()
    }
    /// Lo que el diccionario sabe de una palabra: de cuál viene y qué forma es.
    pub fn lee_palabra(&self, w: &str) -> Vec<(String, String)> {
        if w.contains(char::from(self.dic.corte)) { vec![] } else { self.dic.lecturas(w) }
    }
    /// Una forma de una palabra: «go», `VBZ` → «goes». Solo el inglés las trae.
    pub fn forma(&self, lema: &str, etiqueta: &str) -> Vec<String> {
        self.formas.as_ref().map_or(vec![], |d| d.lecturas(&format!("{lema}|{etiqueta}")).into_iter().map(|x| x.0).filter(|w| !w.starts_with('\'')).collect())
    }
    /// Todas las formas de un lema que empiezan por alguno de esos trozos, con su etiqueta: «cansado» → «cansada», `AQ0FS0`…
    pub fn familia(&self, lema: &str, trozos: &[String]) -> Vec<(String, String)> {
        let mut o = vec![];
        for t in trozos {
            if let Some(n) = self.dic.baja(self.dic.raiz, t.as_bytes()) {
                self.dic.parientes(n, &mut t.as_bytes().to_vec(), lema.as_bytes(), &mut o, &mut 3_000_000);
            }
        }
        o.sort();
        o.dedup();
        o
    }
    pub fn cuantas(&self) -> usize {
        self.reglas.len()
    }

    fn lecturas(&self, f: &Ficha) -> Lecturas {
        // Solo se recuerdan las palabras: la «a» de «3a» no se lee como la de «voy a».
        if f.palabra() && let Some(l) = self.recuerda.borrow().get(&f.txt) {
            return l.clone();
        }
        let n = |e: &str| self.numero.get(e).copied();
        let mut o: Vec<(String, u16)> = vec![];
        if self.ingles {
            o = self.lecturas_inglesas(&f.txt);
        } else if f.palabra() {
            let b = f.txt.to_lowercase();
            for w in std::iter::once(&f.txt).chain((b != f.txt).then_some(&b)) {
                o.extend(self.dic.lecturas(w).into_iter().filter_map(|(l, e)| Some((l, n(&e)?))));
            }
        }
        if o.is_empty() {
            let e = match f.tipo {
                _ if self.ingles => "UNKNOWN",
                Tipo::Signo => "_PUNCT",
                Tipo::Cifra => "Z",
                Tipo::Intocable if f.txt.starts_with(|c: char| c.is_ascii_digit()) => "Z",
                _ => "UNKNOWN",
            };
            o.extend(n(e).map(|e| (f.txt.clone(), e)));
        }
        let o = Rc::new(o);
        if !f.palabra() {
            return o;
        }
        let mut m = self.recuerda.borrow_mut();
        if m.len() > TOPE {
            m.clear();
        }
        m.insert(f.txt.clone(), o.clone());
        o
    }

    /// Como lee LanguageTool las palabras inglesas: también en minúsculas, y «FRANCE» como «France».
    fn lecturas_inglesas(&self, t: &str) -> Vec<(String, u16)> {
        let b = t.to_lowercase();
        let resto: String = t.chars().skip(1).collect();
        let grita = t == t.to_uppercase() && t != b;
        let mut o = self.dic.lecturas(t);
        if t != b && (grita || resto == resto.to_lowercase()) {
            o.extend(self.dic.lecturas(&b));
        }
        if o.is_empty() && grita {
            o = self.dic.lecturas(&mayuscula(&b));
        }
        if o.is_empty() && b.ends_with("in'") {
            o = self.dic.lecturas(&format!("{}g", &b[..b.len() - 1]));
        }
        o.into_iter().filter_map(|(l, e)| Some((l, *self.numero.get(&e)?))).collect()
    }

    fn etiqueta(&self, k: usize, e: u16) -> bool {
        let Etiqueta(x, sabe) = &self.etiquetas[k];
        let mut s = sabe.borrow_mut();
        if s.is_empty() {
            s.resize(self.nombres.len(), 0);
        }
        let v = &mut s[usize::from(e)];
        if *v == 0 {
            *v = if x.va(&self.nombres[usize::from(e)]) { 1 } else { 2 };
        }
        *v == 1
    }

    fn texto(&self, c: &Condicion, exacto: &str, baja: &str, s: &[Vista], m: &[(usize, usize)]) -> bool {
        let t = if c.m.caja { exacto } else { baja };
        match &c.texto {
            Texto::Nada => true,
            Texto::Una(w) => w == t,
            Texto::Varias(k) => self.conjuntos.get(*k).is_some_and(|s| s.contains(t)),
            Texto::Expresion(k) => self.expresiones[*k].va(t),
            Texto::Cita(x) => {
                let w = self.compon(std::slice::from_ref(x), m, s, 1).pop().unwrap_or_default();
                if c.m.caja { w == t } else { w.to_lowercase() == t }
            }
        }
    }

    fn cumple(&self, c: &Condicion, s: &[Vista], i: usize, m: &[(usize, usize)], excepcion: bool) -> bool {
        let v = &s[i];
        if c.m.con_espacio && !v.sep || c.m.sin_espacio && v.sep {
            return false;
        }
        let hay = !matches!(c.texto, Texto::Nada);
        let lema = |l: &str| self.texto(c, l, &l.to_lowercase(), s, m);
        if hay {
            let va = !v.principio && if c.m.lema { v.lecturas.iter().any(|x| lema(&x.0)) } else { self.texto(c, &v.txt, &v.baja, s, m) };
            if va == c.m.niega {
                return false;
            }
        }
        match c.etiqueta {
            Some(k) => v.lecturas.iter().any(|(l, e)| self.etiqueta(k, *e) && (!hay || !c.m.lema || lema(l))) != c.m.niega_etiqueta,
            // Una ficha sin condiciones vale por cualquier palabra, no por el principio de la frase.
            None => hay || !v.principio || excepcion,
        }
    }

    fn pieza(&self, p: &Pieza, s: &[Vista], i: usize, m: &[(usize, usize)]) -> bool {
        let va = match &p.que {
            Que::Una(c) => self.cumple(c, s, i, m, false),
            Que::Todas(v) => v.iter().all(|x| self.pieza(x, s, i, m)),
            Que::Alguna(v) => v.iter().any(|x| self.pieza(x, s, i, m)),
        };
        va && !p.excepciones.iter().any(|(d, c)| i.checked_add_signed(isize::from(*d)).filter(|j| *j < s.len()).is_some_and(|j| self.cumple(c, s, j, m, true)))
    }

    /// Si la ficha `i` es de las que no pueden ir entre esta pieza y la siguiente.
    fn estorba(&self, p: Option<&Pieza>, s: &[Vista], i: usize, m: &[(usize, usize)]) -> bool {
        p.is_some_and(|p| p.salto > 0 && p.excepciones.iter().any(|(d, c)| *d == 1 && self.cumple(c, s, i, m, true)))
    }

    /// Encaja las piezas desde la ficha `i`; en `o` queda el tramo de cada una.
    fn encaja(&self, p: &[Pieza], s: &[Vista], i: usize, libres: usize, o: &mut Vec<(usize, usize)>, quedan: &mut u32) -> bool {
        self.encaja_tras(None, p, s, i, libres, o, quedan)
    }
    #[allow(clippy::too_many_arguments)]
    fn encaja_tras(&self, antes: Option<&Pieza>, p: &[Pieza], s: &[Vista], i: usize, libres: usize, o: &mut Vec<(usize, usize)>, quedan: &mut u32) -> bool {
        let Some((d, resto)) = p.split_first() else { return true };
        for a in i..s.len().min(i + libres + 1) {
            if self.estorba(antes, s, a, o) {
                break;
            }
            let mut b = a;
            while b < s.len() && b - a < d.max && self.pieza(d, s, b, o) {
                b += 1;
            }
            while b > a && b - a >= d.min {
                if *quedan == 0 {
                    return false;
                }
                *quedan -= 1;
                o.push((a, b));
                if self.encaja_tras(Some(d), resto, s, b, d.salto, o, quedan) {
                    return true;
                }
                o.pop();
                b -= 1;
            }
        }
        if d.min == 0 {
            o.push((i, i));
            if self.encaja_tras(antes, resto, s, i, libres, o, quedan) {
                return true;
            }
            o.pop();
        }
        false
    }

    /// Los avisos de una frase que pasan por `vale`, sin pisarse entre sí: donde coinciden dos reglas manda la de más prioridad.
    pub fn frase(&self, f: &[Ficha], muda: &[bool], vale: impl Fn(&mut Hallazgo) -> bool) -> Vec<Hallazgo> {
        let mut q: Vec<Hallazgo> = vec![];
        for (mut h, _) in self.todos(f, muda) {
            if vale(&mut h) && !q.iter().any(|x| h.ini < x.fin && x.ini < h.fin) {
                q.push(h);
            }
        }
        q
    }

    /// Todo lo que encuentra cada regla, con su nombre en LanguageTool, de más a menos prioridad.
    pub fn todos(&self, f: &[Ficha], muda: &[bool]) -> Vec<(Hallazgo, &str)> {
        let Some(principio) = self.numero.get(PRINCIPIO) else { return vec![] };
        let mut s = vec![Vista { txt: String::new(), baja: String::new(), sep: false, principio: true, lecturas: Rc::new(vec![(String::new(), *principio)]) }];
        s.extend(f.iter().enumerate().map(|(i, x)| Vista { txt: x.txt.clone(), baja: x.txt.to_lowercase(), sep: x.sep && i > 0, principio: false, lecturas: self.lecturas(x) }));
        if let (Some(u), Some(e)) = (s.last_mut(), self.numero.get(FIN)) {
            let mut l = (*u.lecturas).clone();
            l.push((u.txt.clone(), *e));
            u.lecturas = Rc::new(l);
        }
        if self.ingles {
            self.decide(&mut s);
        }
        let mut o: Vec<(i32, Hallazgo, &str)> = vec![];
        for k in self.indice.mira(&s) {
            let r = &self.reglas[k as usize];
            let mut quedan = VUELTAS;
            for i in 0..s.len() {
                let mut m = vec![];
                if self.encaja(&r.patron, &s, i, 0, &mut m, &mut quedan) && let Some(h) = self.aviso(r, &s, f, muda, &m, &mut quedan) {
                    o.push((r.prioridad, h, &r.nombre));
                }
            }
        }
        o.sort_by_key(|x| (std::cmp::Reverse(x.0), x.1.ini));
        o.into_iter().map(|(_, h, n)| (h, n)).collect()
    }

    /// Reduce las lecturas de cada palabra a las que caben en la frase.
    fn decide(&self, s: &mut [Vista]) {
        let mut i = 1;
        while i < s.len() {
            let mejor = self.expresiones_hechas.get(&s[i].baja).into_iter().flatten().filter_map(|(w, e)| {
                let n = w.split(' ').count();
                let va = i + n <= s.len()
                    && w.split(' ').zip(&s[i..i + n]).enumerate().all(|(k, (a, v))| (k == 0 || v.sep) && (a == v.txt || k == 0 && mayuscula(a) == v.txt || a.to_uppercase() == v.txt));
                va.then_some((n, *e))
            });
            let Some((n, e)) = mejor.max_by_key(|x| x.0) else {
                i += 1;
                continue;
            };
            for v in &mut s[i..i + n] {
                v.pon(vec![(v.txt.clone(), e)], self.numero.get(FIN));
            }
            i += n;
        }
        let fin = self.numero.get(FIN).copied();
        for k in self.indice_previas.mira(s) {
            let r = &self.previas[k as usize];
            let mut quedan = VUELTAS;
            for i in 0..s.len() {
                let mut m = vec![];
                if !self.encaja(&r.patron, s, i, 0, &mut m, &mut quedan) {
                    continue;
                }
                let todo = (m[0].0, m.iter().map(|x| x.1).max().unwrap_or(0));
                if self.anulada(&r.anulan, s, todo, &mut quedan) || quedan == 0 {
                    continue;
                }
                let hay_marca = r.patron.iter().any(|p| p.marcada);
                let suyas: Vec<(&Pieza, usize)> = r.patron.iter().zip(&m).filter(|(p, _)| p.marcada || !hay_marca).flat_map(|(p, x)| (x.0..x.1).map(move |j| (p, j))).collect();
                let Some((_, primera)) = suyas.first().copied() else { continue };
                let casa = |e: &Expresion, x: u16| e.va(&self.nombres[usize::from(x)]);
                match r.accion {
                    Accion::Filtra => {
                        if let Some(e) = &r.etiqueta {
                            s[primera].deja(fin, |x| casa(e, x.1));
                        }
                    }
                    Accion::FiltraTodas => {
                        for (p, j) in suyas {
                            if let Que::Una(Condicion { etiqueta: Some(k), .. }) = &p.que {
                                s[j].deja(fin, |x| self.etiqueta(*k, x.1));
                            }
                        }
                    }
                    Accion::Quita if r.lecturas.is_empty() => {
                        if let Some(e) = &r.etiqueta {
                            s[primera].deja(fin, |x| !casa(e, x.1));
                        }
                    }
                    _ if r.lecturas.is_empty() => {
                        // Una etiqueta y nada más: la palabra pasa a ser solo eso.
                        if let Some(n) = r.etiqueta.as_ref().and_then(|e| self.numero.get(&e.0)) {
                            let l = s[primera].lecturas.iter().find(|x| x.1 == *n).or(s[primera].lecturas.first()).map_or(String::new(), |x| x.0.clone());
                            s[primera].pon(vec![(l, *n)], fin.as_ref());
                        }
                    }
                    a if r.lecturas.len() == suyas.len() => {
                        for ((lema, e), (_, j)) in r.lecturas.iter().zip(suyas) {
                            let l = if lema.is_empty() { s[j].txt.clone() } else { lema.clone() };
                            match (a, e) {
                                (Accion::Quita, e) => s[j].deja(fin, |x| !(e.is_none_or(|e| e == x.1) && (lema.is_empty() || *lema == x.0))),
                                (Accion::Pone, Some(e)) => {
                                    let mut v = (*s[j].lecturas).clone();
                                    v.push((l, *e));
                                    s[j].lecturas = Rc::new(v);
                                }
                                (_, Some(e)) => s[j].pon(vec![(l, *e)], fin.as_ref()),
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Si alguna de las excepciones de una regla toca el tramo que ha encontrado.
    fn anulada(&self, anulan: &[Vec<Pieza>], s: &[Vista], todo: (usize, usize), quedan: &mut u32) -> bool {
        anulan.iter().any(|p| {
            (0..todo.1).any(|j| {
                let mut q = vec![];
                self.encaja(p, s, j, 0, &mut q, quedan) && q.first().is_some_and(|x| x.0 < todo.1) && q.iter().any(|x| x.1 > todo.0)
            })
        })
    }

    fn aviso(&self, r: &Regla, s: &[Vista], f: &[Ficha], muda: &[bool], m: &[(usize, usize)], quedan: &mut u32) -> Option<Hallazgo> {
        let todo = (m[0].0, m.iter().map(|x| x.1).max()?);
        let marcadas: Vec<&(usize, usize)> = r.patron.iter().zip(m).filter(|(p, x)| p.marcada && x.1 > x.0).map(|x| x.1).collect();
        let (a, b) = match marcadas[..] {
            [] => todo,
            [p, .., u] => (p.0, u.1),
            [p] => *p,
        };
        let a = a.max(1);
        // Lo que no se revisa no se corrige. Los signos cuentan siempre como mudos: si solo se corrigen signos, se miran las palabras de alrededor.
        let habla = |i: usize| f[i - 1].tipo != Tipo::Signo && f[i - 1].tipo != Tipo::Cifra;
        let (c, d) = if (a..b).any(habla) { (a, b) } else { (todo.0.max(1), todo.1) };
        if a >= b || (c..d).any(|i| habla(i) && muda[i - 1]) {
            return None;
        }
        // Sin haber podido mirar todo lo que la anula, mejor callar.
        if self.anulada(&r.anulan, s, todo, quedan) || *quedan == 0 {
            return None;
        }
        // Un signo se pega a lo de delante: se cambia también el espacio que lo separa.
        let pega = self.ingles && s[a].sep && a > 1 && f[a - 1].ini > 0 && !r.propuestas.is_empty() && r.propuestas.iter().all(|p| matches!(p.first(), Some(Trozo::Fijo(t)) if t.starts_with([',', '.', ';', ':', '?', '!', '…'])));
        let escrito = format!("{}{}", if pega { " " } else { "" }, junta(s, a, b));
        let mut propuestas: Vec<String> = vec![];
        for p in &r.propuestas {
            for mut w in self.compon(p, m, s, 4) {
                // Una ficha que no estaba deja dos espacios seguidos.
                if self.ingles {
                    w = w.split_whitespace().collect::<Vec<_>>().join(" ");
                }
                if w.is_empty() {
                    continue;
                }
                if empieza_mayuscula(&escrito) && !matches!(p.first(), Some(Trozo::Ficha { caja: 'm' | 'L', .. })) {
                    w = mayuscula(&w);
                }
                if w != escrito && !propuestas.contains(&w) {
                    propuestas.push(w);
                }
            }
        }
        if propuestas.is_empty() {
            return None;
        }
        Some(Hallazgo { ini: f[a - 1].ini - usize::from(pega), fin: f[b - 2].fin, regla: r.grupo, mensaje: self.compon(&r.mensaje, m, s, 1).pop().unwrap_or_default(), propuestas })
    }

    /// Las formas de una palabra que casan con la etiqueta: «go», `VBZ` → «goes».
    fn formas(&self, lecturas: &[(String, u16)], etiqueta: &Expresion, exacta: bool, lema: &str, cambio: &str) -> Vec<String> {
        let Some(d) = &self.formas else { return vec![] };
        let mut o: Vec<String> = vec![];
        let mut busca = |l: &str, e: &str| {
            for (w, _) in d.lecturas(&format!("{l}|{e}")) {
                if !w.starts_with('\'') && !matches!(w.as_str(), "n't" | "informations" | "ol'") && !o.contains(&w) {
                    o.push(w);
                }
            }
        };
        for (l, e) in lecturas {
            let l = if lema.is_empty() { l } else { lema };
            if exacta {
                busca(l, &etiqueta.0);
            } else if !cambio.is_empty() {
                let n = &self.nombres[usize::from(*e)];
                if etiqueta.va(n) && let Some(Ok(r)) = Some(Regex::new(&format!("^(?:{})$", etiqueta.0))) {
                    busca(l, &r.replace(n, cambio));
                }
            } else {
                for n in self.nombres.iter().filter(|n| etiqueta.va(n)) {
                    busca(l, n);
                }
            }
        }
        o
    }

    /// Lo que sale de una plantilla: varias cosas si alguna palabra tiene varias formas, y ninguna si a alguna le falta la suya.
    fn compon(&self, p: &[Trozo], m: &[(usize, usize)], s: &[Vista], tope: usize) -> Vec<String> {
        let mut o = vec![String::new()];
        for x in p {
            let (n, caja) = match x {
                Trozo::Fijo(t) => {
                    o.iter_mut().for_each(|o| o.push_str(t));
                    continue;
                }
                Trozo::Ficha { n, caja, .. } | Trozo::Forma { n, caja, .. } => (*n, *caja),
            };
            // Hay reglas que citan una ficha de más: LanguageTool les da la última.
            let sitio = m.get(n.saturating_sub(1)).or(m.last()).copied().unwrap_or_default();
            let antes = junta(s, sitio.0, sitio.1);
            let mut formas = match x {
                Trozo::Ficha { cambio: Some((e, c)), .. } => match e.1.get_or_init(|| Regex::new(&e.0).ok()) {
                    Some(r) => vec![r.replace_all(&antes, c.as_str()).into_owned()],
                    None => vec![antes.clone()],
                },
                Trozo::Forma { etiqueta, exacta, lema, cambio, .. } => {
                    // «+INDT» y «+DT» piden el artículo que le toca a la palabra.
                    if etiqueta.0.starts_with('+') {
                        let mut v = vec![format!("{} {antes}", articulo(&antes))];
                        if etiqueta.0 == "+DT" {
                            v.push(format!("the {antes}"));
                        }
                        v
                    } else {
                        s.get(sitio.0).map_or(vec![], |v| self.formas(&v.lecturas, etiqueta, *exacta, lema, cambio))
                    }
                }
                _ => vec![antes.clone()],
            };
            formas.truncate(tope);
            for t in &mut formas {
                *t = match caja {
                    'm' => t.to_lowercase(),
                    'M' => t.to_uppercase(),
                    'U' => mayuscula(t),
                    'L' => {
                        let mut c = t.chars();
                        c.next().map_or(String::new(), |x| x.to_lowercase().chain(c).collect())
                    }
                    'p' if antes.chars().count() > 1 && antes == antes.to_uppercase() => t.to_uppercase(),
                    'p' if empieza_mayuscula(&antes) => mayuscula(t),
                    _ => std::mem::take(t),
                };
            }
            o = o.iter().flat_map(|a| formas.iter().map(move |b| format!("{a}{b}"))).take(tope * 2).collect();
        }
        o
    }
}

/// «A» o «an», por cómo empieza la palabra. Solo se usa para proponer.
fn articulo(w: &str) -> &'static str {
    let b = w.to_lowercase();
    let suena = ["hour", "honest", "honour", "honor", "heir"].iter().any(|x| b.starts_with(x));
    let no_suena = ["uni", "use", "usa", "usu", "eu", "one", "once", "ubi"].iter().any(|x| b.starts_with(x)) && !b.starts_with("unin") && !b.starts_with("unim") && !b.starts_with("unid");
    if suena || b.starts_with(['a', 'e', 'i', 'o', 'u']) && !no_suena { "an" } else { "a" }
}

fn junta(s: &[Vista], a: usize, b: usize) -> String {
    let mut t = String::new();
    for (i, v) in s[a..b].iter().enumerate() {
        if i > 0 && v.sep {
            t.push(' ');
        }
        t.push_str(&v.txt);
    }
    t
}

impl Vista {
    /// Cambia las lecturas sin perder que es la última de la frase.
    fn pon(&mut self, mut v: Vec<(String, u16)>, fin: Option<&u16>) {
        v.extend(self.lecturas.iter().filter(|x| Some(&x.1) == fin).cloned());
        self.lecturas = Rc::new(v);
    }
    /// Se queda con las lecturas que valen; si no vale ninguna, con todas.
    fn deja(&mut self, fin: Option<u16>, vale: impl Fn(&(String, u16)) -> bool) {
        let v: Vec<(String, u16)> = self.lecturas.iter().filter(|x| Some(x.1) != fin && vale(x)).cloned().collect();
        if !v.is_empty() {
            self.pon(v, fin.as_ref());
        }
    }
}

impl Indice {
    /// Las reglas que pueden saltar en una frase, en su orden.
    fn mira(&self, s: &[Vista]) -> Vec<u32> {
        let mut o = self.siempre.clone();
        for v in &s[1..] {
            o.extend(self.por_palabra.get(&v.baja).into_iter().flatten());
            for (l, _) in v.lecturas.iter() {
                o.extend(self.por_lema.get(&l.to_lowercase()).into_iter().flatten());
            }
        }
        o.sort_unstable();
        o.dedup();
        o
    }
}
