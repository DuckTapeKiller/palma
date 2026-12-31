//! El diccionario compilado: cada forma con su clase gramatical, su frecuencia y su origen.
use crate::letras::{con_tilde, sin_tilde};
use fst::Map;
use std::collections::HashMap;

/// De dónde sale una forma.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origen {
    /// Diccionario ortográfico general.
    Diccionario,
    /// Solo la recogen los diccionarios americanos con «vos», o la forma se deduce del infinitivo.
    Regional,
    /// Recogida por UniMorph (Wikcionario).
    Unimorph,
    /// Vista a menudo en Wikipedia; se da por buena, pero no se propone.
    Vista,
    /// Nombre propio visto en Wikipedia.
    Nombre,
}

/// Lo que se sabe de una forma.
#[derive(Clone, Copy, Debug)]
pub struct Entrada {
    pub clase: u16,
    /// Logaritmo en base 2 de las veces que sale en Wikipedia.
    pub frec: u8,
    pub origen: Origen,
    /// `m` o `f`, solo si los textos no dejan duda.
    pub genero: Option<char>,
    /// `s` o `p`, con la misma condición.
    pub numero: Option<char>,
}

impl Entrada {
    pub fn empaqueta(self) -> u64 {
        u64::from(self.clase) | u64::from(self.frec.min(31)) << 12 | (self.origen as u64) << 17 | Self::bits(self.genero, 'm', 'f') << 20 | Self::bits(self.numero, 's', 'p') << 22
    }
    fn bits(x: Option<char>, a: char, b: char) -> u64 {
        if x == Some(a) { 1 } else if x == Some(b) { 2 } else { 0 }
    }
    pub fn desempaqueta(v: u64) -> Self {
        let origen = match v >> 17 & 7 {
            0 => Origen::Diccionario,
            1 => Origen::Regional,
            2 => Origen::Unimorph,
            3 => Origen::Vista,
            _ => Origen::Nombre,
        };
        Entrada { clase: (v & 0xfff) as u16, frec: (v >> 12 & 31) as u8, origen, genero: [None, Some('m'), Some('f'), None][(v >> 20 & 3) as usize], numero: [None, Some('s'), Some('p'), None][(v >> 22 & 3) as usize] }
    }
}

/// Una clase gramatical y lo que el modelo necesita saber de ella.
#[derive(Clone, Debug)]
pub struct Clase {
    pub nombre: String,
    pub huella: u64,
    /// 0: no es verbo conjugado; 1: puede serlo; 2: lo es.
    pub verbo: u8,
    /// Verbo en cualquier forma, también infinitivo, gerundio y participio.
    pub verbal: bool,
    /// Nombre o pronombre personal: puede ser el sujeto.
    pub sujeto: bool,
    /// Verbo en primera persona del singular, sin otra lectura.
    pub yo: bool,
    /// Verbo en pretérito, tercera persona del singular.
    pub paso_el: bool,
}

impl Clase {
    fn nueva(nombre: &str) -> Self {
        let p: Vec<&str> = nombre.split('/').filter(|x| !x.is_empty()).collect();
        let fin = |x: &str| x.starts_with('V') && !["VINF", "VGER", "VPTC", "VCLIT"].iter().any(|i| x.starts_with(i));
        let n = p.iter().filter(|x| fin(x)).count();
        let verbo = if n == 0 { 0 } else if n == p.len() { 2 } else { 1 };
        Clase {
            nombre: nombre.into(),
            huella: crate::contexto::huella(nombre),
            verbo,
            verbal: verbo > 0 || p.iter().any(|x| ["VINF", "VGER", "VPTC"].iter().any(|i| x.starts_with(i))),
            sujeto: nombre.starts_with('N') || nombre.starts_with("PPrs"),
            yo: verbo == 2 && p.len() == 1 && nombre.ends_with("1S"),
            paso_el: verbo == 2 && nombre.ends_with("Pa3S"),
        }
    }
    /// Si alguna de sus lecturas empieza así (`N`, `AF`, `VInPr`).
    pub fn tiene(&self, pre: &str) -> bool {
        self.nombre.split('/').any(|x| x.starts_with(pre))
    }
    /// Si todas sus lecturas empiezan por alguno de estos prefijos.
    pub fn solo(&self, pre: &[&str]) -> bool {
        !self.nombre.is_empty() && self.nombre.split('/').all(|x| pre.iter().any(|p| x.starts_with(p)))
    }
}

pub struct Lexico {
    mapa: Map<Vec<u8>>,
    pub clases: Vec<Clase>,
    /// Formas que valen lo mismo (`sólo` → `solo`, `período` → `periodo`).
    igual: HashMap<String, String>,
    /// Palabras que se confunden al escribir: clave sin tildes → formas del grupo.
    parecidas: HashMap<String, Vec<String>>,
    /// Las palabras que se proponen, listas para buscar entre todas.
    indice: std::sync::OnceLock<Vec<crate::sugerencias::Candidata>>,
}

impl Lexico {
    pub fn nuevo(fst: Vec<u8>, clases: &str, iguales: &str, parecidas: &str) -> Result<Self, String> {
        let mapa = Map::new(fst).map_err(|e| e.to_string())?;
        let limpia = |t: &str| -> Vec<String> { t.lines().map(|l| l.split('#').next().unwrap_or("").trim().to_string()).filter(|l| !l.is_empty()).collect() };
        let mut igual = HashMap::new();
        for l in limpia(iguales) {
            let mut p = l.split_whitespace();
            if let Some(a) = p.next() {
                for b in p {
                    igual.insert(b.to_string(), a.to_string());
                }
            }
        }
        let mut s = Lexico { mapa, clases: clases.lines().map(Clase::nueva).collect(), igual, parecidas: HashMap::new(), indice: std::sync::OnceLock::new() };
        // Se unen los grupos que comparten clave: echo/hecho y hecho/hecha no, pero haya/halla y halla/allá sí.
        let mut g: Vec<Vec<String>> = vec![];
        for l in limpia(parecidas) {
            let c: Vec<String> = l.split('|').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            let k: Vec<String> = c.iter().map(|x| sin_tilde(x)).collect();
            let (mut unidos, resto): (Vec<_>, Vec<_>) = g.into_iter().partition(|v: &Vec<String>| v.iter().any(|x| k.contains(&sin_tilde(x))));
            unidos.push(c);
            g = resto;
            g.push(unidos.concat());
        }
        for v in g {
            let mut f: Vec<String> = vec![];
            for x in &v {
                let k = sin_tilde(x);
                f.push(x.clone());
                if !k.contains(' ') {
                    f.extend(s.gemelas(&k));
                }
            }
            f = f.into_iter().map(|x| s.canonica(&x).to_string()).collect();
            f.sort();
            f.dedup();
            for x in &v {
                s.parecidas.insert(sin_tilde(x), f.clone());
            }
        }
        Ok(s)
    }

    pub fn busca(&self, w: &str) -> Option<Entrada> {
        self.mapa.get(w).map(Entrada::desempaqueta)
    }
    pub fn clase(&self, w: &str) -> Option<&Clase> {
        let e = self.busca(w)?;
        self.clases.get(usize::from(e.clase)).filter(|c| !c.nombre.is_empty())
    }
    /// La forma que representa a todas sus equivalentes.
    pub fn canonica<'a>(&'a self, w: &'a str) -> &'a str {
        self.igual.get(w).map_or(w, String::as_str)
    }
    /// Las formas del diccionario general que solo se distinguen de `k` (sin tildes) por la tilde, `k` incluida.
    pub fn gemelas(&self, k: &str) -> Vec<String> {
        let buena = |w: &str| self.busca(w).is_some_and(|e| e.origen == Origen::Diccionario);
        let mut o = vec![];
        if buena(k) {
            o.push(k.to_string());
        }
        o.extend(con_tilde(k).filter(|w| buena(w)));
        o
    }
    /// El grupo de formas entre las que hay que elegir por el contexto; vacío si no hay duda.
    pub fn grupo(&self, k: &str) -> Vec<String> {
        if let Some(g) = self.parecidas.get(k) {
            return g.clone();
        }
        if k.contains(' ') {
            return vec![];
        }
        let mut o: Vec<String> = vec![];
        for w in self.gemelas(k) {
            let c = self.canonica(&w).to_string();
            if !o.contains(&c) {
                o.push(c);
            }
        }
        if o.len() < 2 {
            o.clear();
        }
        o
    }
    pub fn indice(&self) -> &[crate::sugerencias::Candidata] {
        self.indice.get_or_init(|| crate::sugerencias::indice(self))
    }
    pub fn mapa(&self) -> &Map<Vec<u8>> {
        &self.mapa
    }
}
