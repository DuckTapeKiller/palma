//! Elige entre palabras que solo se distinguen por la tilde (esta/está, hablo/habló) o que suenan igual (hecho/echo) según el
//! contexto. Es una regresión logística multinomial con rasgos dispersos: suma pesos aprendidos de las palabras vecinas.
//! El mismo código calcula los rasgos al entrenar (palma-datos) y al revisar, para que nunca difieran.
use crate::letras::{empieza_mayuscula, sin_tilde};
use crate::lexico::Lexico;
use std::borrow::Cow;

pub const BITS: u32 = 26;

pub fn mezcla(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
pub fn huella(s: &str) -> u64 {
    let mut x = 0xcbf29ce484222325u64;
    for b in s.bytes() {
        x ^= u64::from(b);
        x = x.wrapping_mul(0x100000001b3);
    }
    mezcla(x)
}
/// Casilla de la tabla de pesos que corresponde a un rasgo del contexto y una clave de la forma candidata.
pub fn casilla(rasgo: u64, clave: u64) -> usize {
    (mezcla(rasgo ^ clave.rotate_left(21)) >> (64 - BITS)) as usize
}

/// Cómo se mira el contexto: tal cual, o sin fiarse de las tildes que faltan ni de las que sobran.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vista {
    Fiel,
    SinTildes,
}

/// Una palabra o un signo, tal como lo ve el modelo.
#[derive(Clone, Debug, Default)]
pub struct Pieza {
    /// Huella de la palabra.
    pub w: u64,
    /// Huella de la clase gramatical, o de la terminación si no se conoce la palabra.
    pub c: u64,
    /// Huella de la raíz, solo en verbos.
    pub l: u64,
    /// Huella de las tres últimas letras.
    pub s: u64,
    pub verbo: u8,
    pub signo: bool,
    sujeto: bool,
    mayus: bool,
    yo: bool,
    paso_el: bool,
    /// Palabra que abre un tipo de frase (que, si, cuando…).
    disparo: bool,
    nexo: bool,
    primera: bool,
    abre: bool,
    interroga: bool,
    comilla: bool,
    comilla_abre: bool,
}

const DISPARO: [&str; 30] = ["que", "si", "cuando", "aunque", "para", "como", "donde", "quien", "ojalá", "quizá", "quizás", "tal", "mientras", "porque", "antes", "después", "sin", "ayer", "mañana", "hoy", "ahora", "entonces", "yo", "tú", "él", "ella", "usted", "qué", "cómo", "no"];
const PRIMERA: [&str; 10] = ["me", "mi", "mis", "yo", "mí", "conmigo", "he", "soy", "estoy", "tengo"];
const NEXO: [&str; 4] = ["que", "si", "cuando", "como"];

pub fn es_palabra(t: &str) -> bool {
    t.starts_with(char::is_alphabetic)
}
fn es_cifra(t: &str) -> bool {
    t.starts_with(|c: char| c.is_ascii_digit())
}
/// Tras estos signos, la mayúscula no indica nombre propio.
fn reabre(t: &str) -> bool {
    matches!(t, ":" | "\"" | "«" | "“" | "—" | "-" | "¿" | "¡" | "(")
}
fn ultimas(w: &str, n: usize) -> &str {
    w.char_indices().rev().nth(n - 1).map_or(w, |(i, _)| &w[i..])
}
fn raiz(w: &str) -> &str {
    let n = w.chars().count();
    let k = if n <= 5 { 3 } else if n <= 7 { 4 } else { 5 };
    w.char_indices().nth(k).map_or(w, |(i, _)| &w[..i])
}

/// Prepara una frase. `f` son sus palabras, cifras y signos, sin espacios.
pub fn piezas(lx: &Lexico, f: &[&str], vista: Vista) -> Vec<Pieza> {
    let mut inicio = true;
    f.iter()
        .map(|t| {
            if !es_palabra(t) {
                let num = es_cifra(t);
                if num {
                    inicio = false;
                }
                let h = if num { huella("#") } else { huella(t) };
                return Pieza {
                    w: h,
                    c: h,
                    s: h,
                    signo: !num,
                    abre: matches!(*t, "¿" | "¡"),
                    interroga: *t == "?",
                    comilla: matches!(*t, "\"" | "«" | "»"),
                    comilla_abre: matches!(*t, "\"" | "«" | "“"),
                    ..Pieza::default()
                };
            }
            let mayus = empieza_mayuscula(t) && !inicio;
            inicio = false;
            let baja = t.to_lowercase();
            let k = sin_tilde(&baja);
            if mayus {
                return Pieza { w: huella(&k), c: huella("CAP"), s: huella(ultimas(&k, 3)), mayus, ..Pieza::default() };
            }
            // En la vista sin tildes, una palabra con gemelas no dice cuál de ellas es.
            let gemelas = if vista == Vista::SinTildes { lx.gemelas(&k) } else { vec![] };
            if gemelas.len() > 1 {
                let mut cl: Vec<&crate::lexico::Clase> = gemelas.iter().filter_map(|g| lx.clase(g)).collect();
                cl.sort_by(|a, b| a.nombre.cmp(&b.nombre));
                cl.dedup_by(|a, b| a.nombre == b.nombre);
                let nombre: String = cl.iter().map(|c| c.nombre.as_str()).collect::<Vec<_>>().join("~");
                let v = cl.iter().map(|c| c.verbo).max().unwrap_or(0);
                let todos = !cl.is_empty() && cl.iter().all(|c| c.verbo == 2);
                return Pieza {
                    w: huella(&format!("~{k}")),
                    c: huella(&format!("~{nombre}")),
                    l: if cl.iter().any(|c| c.verbal) { huella(raiz(&k)) } else { 0 },
                    s: huella(ultimas(&k, 3)),
                    verbo: if todos { 2 } else { v.min(1) },
                    disparo: DISPARO.contains(&k.as_str()),
                    nexo: NEXO.contains(&k.as_str()),
                    primera: PRIMERA.contains(&k.as_str()),
                    ..Pieza::default()
                };
            }
            // Una palabra que así no existe y solo necesita una tilde se lee con ella (tambien → también).
            let w: Cow<str> = if lx.busca(&baja).is_none() {
                let g = lx.gemelas(&k);
                if g.len() == 1 { Cow::Owned(g[0].clone()) } else { Cow::Borrowed(&baja) }
            } else {
                Cow::Borrowed(&baja)
            };
            let cl = lx.clase(&w);
            let sin = sin_tilde(&w);
            Pieza {
                w: huella(&w),
                c: cl.map_or_else(|| huella(&format!("?{}", ultimas(&w, 3))), |c| c.huella),
                l: if cl.is_some_and(|c| c.verbal) { huella(raiz(&sin)) } else { 0 },
                s: huella(ultimas(&w, 3)),
                verbo: cl.map_or(0, |c| c.verbo),
                sujeto: cl.is_some_and(|c| c.sujeto),
                yo: cl.is_some_and(|c| c.yo),
                paso_el: cl.is_some_and(|c| c.paso_el),
                disparo: DISPARO.contains(&&*w),
                nexo: NEXO.contains(&&*w),
                primera: PRIMERA.contains(&&*w),
                ..Pieza::default()
            }
        })
        .collect()
}

/// Una forma candidata: sus claves (la forma, su terminación y sus análisis), cada una con su peso.
#[derive(Clone, Debug)]
pub struct Candidata {
    pub forma: String,
    pub claves: Vec<(u64, f32)>,
}

pub fn candidatas(lx: &Lexico, grupo: &[String]) -> Vec<Candidata> {
    grupo
        .iter()
        .map(|f| {
            let k = sin_tilde(f);
            let mut otras: Vec<&str> = grupo.iter().filter(|o| *o != f && sin_tilde(o) == k).map(|o| ultimas(o, 2)).collect();
            otras.sort_unstable();
            let mut claves = vec![(huella(&format!("F{f}")), 1.0)];
            if !otras.is_empty() {
                claves.push((huella(&format!("E{}<{}", ultimas(f, 2), otras.join("+"))), 1.0));
            }
            if let Some(c) = lx.clase(f) {
                let p: Vec<&str> = c.nombre.split('/').collect();
                for t in &p {
                    claves.push((huella(&format!("T{t}")), 1.0 / p.len() as f32));
                }
            }
            Candidata { forma: f.clone(), claves }
        })
        .collect()
}

/// Un sitio de la frase donde hay que elegir: palabra o par de palabras y su grupo.
#[derive(Clone, Debug, PartialEq)]
pub struct Duda {
    pub en: usize,
    pub ancho: usize,
    /// Lo escrito, en minúscula y con su forma representante.
    pub escrita: String,
    pub grupo: Vec<String>,
}

/// Busca los sitios donde el contexto decide. No mira nombres propios ni siglas.
pub fn dudas(lx: &Lexico, f: &[&str]) -> Vec<Duda> {
    let mut inicio = true;
    let mut o = vec![];
    let mut saltar = usize::MAX;
    for (i, t) in f.iter().enumerate() {
        if !es_palabra(t) {
            if es_cifra(t) {
                inicio = false;
            } else if reabre(t) {
                inicio = true;
            }
            continue;
        }
        let primera = inicio;
        inicio = false;
        let may = t.chars().filter(|c| c.is_uppercase()).count();
        if may > 0 && (!primera || may > 1) {
            continue;
        }
        let baja = t.to_lowercase();
        if let Some(s) = f.get(i + 1).filter(|s| es_palabra(s) && s.chars().all(|c| !c.is_uppercase())) {
            let par = format!("{baja} {s}");
            let g = lx.grupo(&sin_tilde(&par));
            if !g.is_empty() {
                o.push(Duda { en: i, ancho: 2, escrita: lx.canonica(&par).to_string(), grupo: g });
                saltar = i + 1;
                continue;
            }
        }
        if saltar == i {
            continue;
        }
        let g = lx.grupo(&sin_tilde(&baja));
        if !g.is_empty() {
            o.push(Duda { en: i, ancho: 1, escrita: lx.canonica(&baja).to_string(), grupo: g });
        }
    }
    o
}

struct Suma(Vec<u64>);
impl Suma {
    fn p(&mut self, n: u8, x: &[u64]) {
        let mut h = u64::from(n).wrapping_mul(0x9e3779b97f4a7c15) ^ 0x51ed270b;
        for y in x {
            h = (h ^ y).wrapping_mul(0xff51afd7ed558ccd).rotate_left(31);
        }
        self.0.push(mezcla(h));
    }
}

/// Los rasgos del contexto alrededor de las posiciones `i..i + ancho`.
pub fn rasgos(v: &[Pieza], i: usize, ancho: usize) -> Vec<u64> {
    let borde = Pieza { w: 1, c: 1, s: 1, signo: true, ..Pieza::default() };
    let j = i + ancho;
    let izq = |d: usize| if d <= i { &v[i - d] } else { &borde };
    let der = |d: usize| v.get(j + d - 1).unwrap_or(&borde);
    let (a, b, a2, b2, a3, b3) = (izq(1), der(1), izq(2), der(2), izq(3), der(3));
    let mut o = Suma(Vec::with_capacity(120));
    o.p(0, &[]);
    o.p(1, &[a.w]);
    o.p(2, &[b.w]);
    o.p(3, &[a2.w]);
    o.p(4, &[b2.w]);
    o.p(5, &[a.w, b.w]);
    o.p(6, &[a2.w, a.w]);
    o.p(7, &[b.w, b2.w]);
    o.p(8, &[a3.w, a2.w, a.w]);
    o.p(9, &[b.w, b2.w, b3.w]);
    o.p(10, &[a2.w, a.w, b.w]);
    o.p(11, &[a.w, b.w, b2.w]);
    o.p(12, &[a.c]);
    o.p(13, &[b.c]);
    o.p(14, &[a2.c]);
    o.p(15, &[b2.c]);
    o.p(16, &[a3.c]);
    o.p(17, &[b3.c]);
    o.p(18, &[a.c, b.c]);
    o.p(19, &[a2.c, a.c]);
    o.p(20, &[b.c, b2.c]);
    o.p(21, &[a2.c, a.c, b.c]);
    o.p(22, &[a.c, b.c, b2.c]);
    o.p(23, &[a3.c, a2.c, a.c]);
    o.p(24, &[b.c, b2.c, b3.c]);
    o.p(25, &[a.w, b.c]);
    o.p(26, &[a.c, b.w]);
    o.p(27, &[a.w, b.c, b2.c]);
    o.p(28, &[a2.w, a.w, b.c]);
    o.p(29, &[a2.c, a.w, b.c]);
    if a.l != 0 {
        o.p(30, &[a.l]);
        o.p(31, &[a.l, b.c]);
    }
    if b.l != 0 {
        o.p(32, &[b.l]);
        o.p(33, &[a.c, b.l]);
    }
    if a2.l != 0 {
        o.p(34, &[a2.l]);
        o.p(35, &[a2.l, a.w]);
    }
    if b2.l != 0 {
        o.p(36, &[b2.l]);
    }
    if let Some(t) = v[..i].iter().rev().take(6).find(|t| t.l != 0) {
        o.p(37, &[t.l]);
        o.p(38, &[t.l, a.w]);
    }
    if let Some(t) = v[j.min(v.len())..].iter().take(6).find(|t| t.l != 0) {
        o.p(39, &[t.l]);
        o.p(40, &[t.c, a.w]);
    }
    o.p(41, &[a.s]);
    o.p(42, &[b.s]);
    // La oración alrededor: verbos, palabras que la abren y puntuación.
    let (mut disparo, mut ver_izq, mut hay_izq, mut sujeto) = (0u64, 0u64, 0u8, 0u64);
    let (mut dentro, mut abierta, mut visto) = (true, false, false);
    for (d, t) in v[..i].iter().rev().enumerate() {
        if t.signo {
            abierta |= t.abre;
            if !t.comilla {
                dentro = false;
            }
        }
        if dentro {
            hay_izq = hay_izq.max(t.verbo);
            if disparo == 0 && t.disparo {
                disparo = t.w;
            }
            if !visto && (t.sujeto || t.mayus) {
                sujeto = t.c;
                visto = true;
            }
        }
        if t.verbo == 2 && ver_izq == 0 {
            ver_izq = t.c;
        }
        if d < 6 {
            o.p(43, &[t.w]);
        }
    }
    let (mut ver_der, mut hay_der, mut dentro, mut cierra) = (0u64, 0u8, true, false);
    for (d, t) in v[j.min(v.len())..].iter().enumerate() {
        if t.signo {
            cierra |= t.interroga;
            if !t.comilla {
                dentro = false;
            }
        }
        if dentro {
            hay_der = hay_der.max(t.verbo);
        }
        if t.verbo == 2 && ver_der == 0 {
            ver_der = t.c;
        }
        if d < 6 {
            o.p(44, &[t.w]);
        }
    }
    // Qué hay delante del «que» más cercano (para que, después de que, dudo que).
    if let Some(q) = (i.saturating_sub(9)..i).rev().take_while(|q| !v[*q].signo).find(|q| v[*q].nexo) {
        let x = if q > 0 { &v[q - 1] } else { &borde };
        let y = if q > 1 { &v[q - 2] } else { &borde };
        let n = v[q].w;
        o.p(45, &[x.w, n]);
        o.p(46, &[y.w, x.w, n]);
        o.p(47, &[x.c, n]);
        o.p(48, &[x.w, n, (i - q).min(5) as u64]);
        o.p(49, &[x.w, n, a.c]);
        if x.l != 0 {
            o.p(50, &[x.l, n]);
        }
        if let Some(z) = v[..q].iter().rev().take(6).find(|t| t.l != 0) {
            o.p(51, &[z.l, n]);
        }
    }
    let fuera = |p: usize| p < i || p >= j;
    let yo = v.iter().enumerate().filter(|(p, t)| fuera(*p) && (t.primera || t.yo)).count().min(2) as u64;
    let el = v.iter().enumerate().filter(|(p, t)| fuera(*p) && t.paso_el).count().min(2) as u64;
    let com = (v[..i].iter().filter(|t| t.comilla_abre).count() % 2) as u64;
    let (ci, cd) = (u64::from(hay_izq), u64::from(hay_der));
    let (q, qe) = (u64::from(abierta), u64::from(cierra));
    o.p(52, &[yo]);
    o.p(53, &[yo, el, com]);
    o.p(54, &[yo, a.c]);
    o.p(55, &[u64::from(a.signo), yo, el]);
    o.p(56, &[disparo]);
    o.p(57, &[disparo, ci, cd]);
    o.p(58, &[ver_izq]);
    o.p(59, &[ver_der]);
    o.p(60, &[ver_izq, ver_der]);
    o.p(61, &[ci, cd]);
    o.p(62, &[sujeto, ci, cd]);
    o.p(63, &[disparo, sujeto]);
    o.p(64, &[q, qe]);
    o.p(65, &[q | qe, a.w]);
    o.p(66, &[a.c, disparo, cd]);
    o.p(67, &[a.c, ver_izq]);
    o.p(68, &[b.c, ci]);
    o.p(69, &[q | qe, a.w, b.c]);
    o.p(70, &[u64::from(i == 0), b.w, b2.c]);
    o.p(71, &[a.c, b.c, b2.w]);
    o.0
}

/// Tabla de pesos compacta: solo guarda las casillas ocupadas.
pub struct Modelo {
    ocupada: Vec<u64>,
    antes: Vec<u32>,
    pesos: Vec<i8>,
    pub escala: f32,
    /// Ventaja mínima para avisar: falta la tilde, sobra la tilde, otra palabra.
    pub umbrales: [f32; 3],
}

impl Modelo {
    /// `pares`: casilla y peso, por orden de casilla.
    pub fn nuevo(pares: impl Iterator<Item = (usize, i8)>, escala: f32, umbrales: [f32; 3]) -> Self {
        let mut ocupada = vec![0u64; 1 << (BITS - 6)];
        let mut pesos = vec![];
        for (c, p) in pares {
            ocupada[c >> 6] |= 1 << (c & 63);
            pesos.push(p);
        }
        let mut n = 0u32;
        let antes = ocupada
            .iter()
            .map(|x| {
                let a = n;
                n += x.count_ones();
                a
            })
            .collect();
        Modelo { ocupada, antes, pesos, escala, umbrales }
    }
    fn peso(&self, c: usize) -> i32 {
        let (x, b) = (self.ocupada[c >> 6], 1u64 << (c & 63));
        if x & b == 0 { 0 } else { i32::from(self.pesos[(self.antes[c >> 6] + (x & (b - 1)).count_ones()) as usize]) }
    }
    pub fn puntos(&self, cand: &[Candidata], rasgos: &[u64]) -> Vec<f32> {
        cand.iter()
            .map(|c| c.claves.iter().map(|(k, p)| p * rasgos.iter().map(|r| self.peso(casilla(*r, *k))).sum::<i32>() as f32).sum::<f32>() * self.escala)
            .collect()
    }
    pub fn len(&self) -> usize {
        self.pesos.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pesos.is_empty()
    }
}
