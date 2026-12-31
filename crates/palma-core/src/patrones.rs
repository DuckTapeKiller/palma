//! Lee y aplica las reglas de LanguageTool, que viajan con su diccionario en un archivo aparte (`languagetool.dat`).
//! Este código es propio; las reglas y el diccionario son de LanguageTool (LGPL 2.1 o posterior). Sin ese archivo, Palma funciona igual.
//! El formato de las reglas se explica en `datos/languagetool/convierte.py`.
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
    fn nuevo(b: &[u8]) -> Result<Self, String> {
        let mal = || "diccionario de LanguageTool dañado".to_string();
        if b.get(..5) != Some(b"\\fsa\xc6") {
            return Err(mal());
        }
        let n = usize::from(*b.get(7).ok_or_else(mal)?);
        let letras = b.get(8..8 + n).ok_or_else(mal)?.to_vec();
        let mut a = Automata { b: b[8 + n..].to_vec(), letras, raiz: 0 };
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
    /// Las lecturas de una palabra: lema y etiqueta.
    fn lecturas(&self, w: &str) -> Vec<(String, String)> {
        let mut k = w.as_bytes().to_vec();
        k.push(b'_');
        let Some(n) = self.baja(self.raiz, &k) else { return vec![] };
        let mut o = vec![];
        self.finales(n, &mut vec![], &mut o, &mut 4000);
        // «Car_VMIS3S0P»: quita 2 bytes a «llegó» y pon «ar»; la última letra es la frecuencia.
        o.iter()
            .filter_map(|x| {
                let (quita, resto) = x.split_first()?;
                let c = resto.iter().position(|b| *b == b'_')?;
                let mut l = w.as_bytes().get(..w.len().checked_sub(usize::from(quita.checked_sub(b'A')?))?)?.to_vec();
                l.extend(&resto[..c]);
                let e = resto.get(c + 1..resto.len() - 1)?;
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

pub struct Patrones {
    dic: Automata,
    reglas: Vec<Regla>,
    conjuntos: Vec<HashSet<String>>,
    expresiones: Vec<Expresion>,
    etiquetas: Vec<Etiqueta>,
    nombres: Vec<String>,
    numero: HashMap<String, u16>,
    /// Qué reglas mirar cuando sale una palabra, o una forma de un lema.
    por_palabra: HashMap<String, Vec<u32>>,
    por_lema: HashMap<String, Vec<u32>>,
    siempre: Vec<u32>,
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

fn trozos(l: &str) -> Option<Vec<Trozo>> {
    l.split('\t')
        .skip(1)
        .map(|x| {
            if let Some(t) = x.strip_prefix('=') {
                return Some(Trozo::Fijo(t.into()));
            }
            let mut p = x.splitn(3, ':');
            let (n, caja, c) = (p.next()?.parse().ok()?, p.next()?.chars().next()?, p.next()?);
            Some(Trozo::Ficha { n, caja, cambio: c.split_once('\u{1f}').map(|(a, b)| (Expresion::nueva(a), b.to_string())) })
        })
        .collect()
}

impl Patrones {
    /// El contenido de `languagetool.dat`.
    pub fn lee(b: &[u8]) -> Result<Self, String> {
        let s = crate::datos::separa(b)?;
        let sec = |n: &str| s.iter().find(|x| x.0 == n).map(|x| x.1).ok_or_else(|| format!("falta la sección «{n}»"));
        let t = std::str::from_utf8(sec("reglas")?).map_err(|e| e.to_string())?;
        let mut p = Self::nuevo(sec("diccionario")?, t)?;
        let c = std::str::from_utf8(sec("correcciones")?).map_err(|e| e.to_string())?;
        p.malas = c.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(m, b)| (m.into(), b.split('|').map(String::from).collect())).collect();
        Ok(p)
    }

    /// Lo que se quiso decir con una palabra que siempre está mal.
    pub fn mala(&self, w: &str) -> Option<&[String]> {
        self.malas.get(w).map(Vec::as_slice)
    }

    pub fn nuevo(dic: &[u8], reglas: &str) -> Result<Self, String> {
        let mut l = Lector { lineas: reglas.lines().peekable(), expresiones: vec![], etiquetas: vec![], n_expresion: HashMap::new(), n_etiqueta: HashMap::new() };
        let mut p = Patrones {
            dic: Automata::nuevo(dic)?,
            reglas: vec![],
            conjuntos: vec![],
            expresiones: vec![],
            etiquetas: vec![],
            nombres: vec![],
            numero: HashMap::new(),
            por_palabra: HashMap::new(),
            por_lema: HashMap::new(),
            siempre: vec![],
            malas: HashMap::new(),
            recuerda: RefCell::default(),
        };
        while let Some(x) = l.lineas.next() {
            let mal = || format!("línea de las reglas mal formada: {x}");
            let c: Vec<&str> = x.split('\t').collect();
            match c[..] {
                ["L", e] => p.nombres = e.split(' ').chain(["Z", "_PUNCT", "UNKNOWN", PRINCIPIO, FIN]).map(String::from).collect(),
                ["C", w] => p.conjuntos.push(w.split(' ').map(String::from).collect()),
                ["R", nombre, g, pr] => {
                    let grupo = match g {
                        "t" => PATRON_TILDE,
                        "c" => PATRON_CONFUSION,
                        "o" => PATRON_ORTOGRAFIA,
                        _ => PATRON_GRAMATICA,
                    };
                    p.reglas.push(Regla { nombre: nombre.into(), grupo, prioridad: pr.parse().map_err(|_| mal())?, mensaje: vec![], propuestas: vec![], patron: vec![], anulan: vec![] });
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
        p.numero = p.nombres.iter().enumerate().map(|(i, n)| (n.clone(), i as u16)).collect();
        p.indice();
        Ok(p)
    }

    /// Cada regla se apunta bajo las palabras de su ficha obligatoria con menos posibilidades.
    fn indice(&mut self) {
        for (i, r) in self.reglas.iter().enumerate() {
            let i = i as u32;
            let mejor = r
                .patron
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
                self.siempre.push(i);
                continue;
            };
            let donde = if lema { &mut self.por_lema } else { &mut self.por_palabra };
            for x in w {
                let v = donde.entry(x.to_lowercase()).or_default();
                if v.last() != Some(&i) {
                    v.push(i);
                }
            }
        }
    }

    /// Si el diccionario de LanguageTool conoce la palabra, escrita así.
    pub fn conoce(&self, w: &str) -> bool {
        !w.contains('_') && !self.dic.lecturas(w).is_empty()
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
        if f.palabra() {
            let b = f.txt.to_lowercase();
            for w in std::iter::once(&f.txt).chain((b != f.txt).then_some(&b)) {
                o.extend(self.dic.lecturas(w).into_iter().filter_map(|(l, e)| Some((l, n(&e)?))));
            }
        }
        if o.is_empty() {
            let e = match f.tipo {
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

    fn texto(&self, c: &Condicion, exacto: &str, baja: &str) -> bool {
        let t = if c.m.caja { exacto } else { baja };
        match &c.texto {
            Texto::Nada => true,
            Texto::Una(w) => w == t,
            Texto::Varias(k) => self.conjuntos.get(*k).is_some_and(|s| s.contains(t)),
            Texto::Expresion(k) => self.expresiones[*k].va(t),
        }
    }

    fn cumple(&self, c: &Condicion, v: &Vista, excepcion: bool) -> bool {
        if c.m.con_espacio && !v.sep || c.m.sin_espacio && v.sep {
            return false;
        }
        let hay = !matches!(c.texto, Texto::Nada);
        let lema = |l: &str| self.texto(c, l, &l.to_lowercase());
        if hay {
            let va = !v.principio && if c.m.lema { v.lecturas.iter().any(|x| lema(&x.0)) } else { self.texto(c, &v.txt, &v.baja) };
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

    fn pieza(&self, p: &Pieza, s: &[Vista], i: usize) -> bool {
        let va = match &p.que {
            Que::Una(c) => self.cumple(c, &s[i], false),
            Que::Todas(v) => v.iter().all(|x| self.pieza(x, s, i)),
            Que::Alguna(v) => v.iter().any(|x| self.pieza(x, s, i)),
        };
        va && !p.excepciones.iter().any(|(d, c)| i.checked_add_signed(isize::from(*d)).and_then(|j| s.get(j)).is_some_and(|v| self.cumple(c, v, true)))
    }

    /// Encaja las piezas desde la ficha `i`; en `o` queda el tramo de cada una.
    fn encaja(&self, p: &[Pieza], s: &[Vista], i: usize, libres: usize, o: &mut Vec<(usize, usize)>, quedan: &mut u32) -> bool {
        let Some((d, resto)) = p.split_first() else { return true };
        for a in i..s.len().min(i + libres + 1) {
            let mut b = a;
            while b < s.len() && b - a < d.max && self.pieza(d, s, b) {
                b += 1;
            }
            while b > a && b - a >= d.min {
                if *quedan == 0 {
                    return false;
                }
                *quedan -= 1;
                o.push((a, b));
                if self.encaja(resto, s, b, d.salto, o, quedan) {
                    return true;
                }
                o.pop();
                b -= 1;
            }
        }
        if d.min == 0 {
            o.push((i, i));
            if self.encaja(resto, s, i, libres, o, quedan) {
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
        let mut mira: Vec<u32> = self.siempre.clone();
        for v in &s[1..] {
            mira.extend(self.por_palabra.get(&v.baja).into_iter().flatten());
            for (l, _) in v.lecturas.iter() {
                mira.extend(self.por_lema.get(&l.to_lowercase()).into_iter().flatten());
            }
        }
        mira.sort_unstable();
        mira.dedup();
        let mut o: Vec<(i32, Hallazgo, &str)> = vec![];
        for k in mira {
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
        for p in &r.anulan {
            for j in 0..todo.1 {
                let mut q = vec![];
                if self.encaja(p, s, j, 0, &mut q, quedan) && q[0].0 < todo.1 && q.iter().any(|x| x.1 > todo.0) {
                    return None;
                }
            }
        }
        // Sin haber podido mirar todo lo que la anula, mejor callar.
        if *quedan == 0 {
            return None;
        }
        let junta = |a: usize, b: usize| {
            let mut t = String::new();
            for (i, v) in s[a..b].iter().enumerate() {
                if i > 0 && v.sep {
                    t.push(' ');
                }
                t.push_str(&v.txt);
            }
            t
        };
        let escrito = junta(a, b);
        let mut propuestas: Vec<String> = vec![];
        for p in &r.propuestas {
            let mut w = compon(p, m, &junta);
            if empieza_mayuscula(&escrito) && !matches!(p.first(), Some(Trozo::Ficha { caja: 'm' | 'L', .. })) {
                w = mayuscula(&w);
            }
            if w != escrito && !propuestas.contains(&w) {
                propuestas.push(w);
            }
        }
        if propuestas.is_empty() {
            return None;
        }
        Some(Hallazgo { ini: f[a - 1].ini, fin: f[b - 2].fin, regla: r.grupo, mensaje: compon(&r.mensaje, m, &junta), propuestas })
    }
}

fn compon(p: &[Trozo], m: &[(usize, usize)], junta: &impl Fn(usize, usize) -> String) -> String {
    let mut o = String::new();
    for x in p {
        match x {
            Trozo::Fijo(t) => o.push_str(t),
            Trozo::Ficha { n, caja, cambio } => {
                // Hay reglas que citan una ficha de más: LanguageTool les da la última.
                let antes = m.get(n.saturating_sub(1)).or(m.last()).map_or(String::new(), |(a, b)| junta(*a, *b));
                let t = match cambio {
                    Some((e, c)) => match e.1.get_or_init(|| Regex::new(&e.0).ok()) {
                        Some(r) => r.replace_all(&antes, c.as_str()).into_owned(),
                        None => antes.clone(),
                    },
                    None => antes.clone(),
                };
                o.push_str(&match caja {
                    'm' => t.to_lowercase(),
                    'M' => t.to_uppercase(),
                    'U' => mayuscula(&t),
                    'L' => {
                        let mut c = t.chars();
                        c.next().map_or(String::new(), |x| x.to_lowercase().chain(c).collect())
                    }
                    'p' if antes.chars().count() > 1 && antes == antes.to_uppercase() => t.to_uppercase(),
                    'p' if empieza_mayuscula(&antes) => mayuscula(&t),
                    _ => t,
                });
            }
        }
    }
    o
}
