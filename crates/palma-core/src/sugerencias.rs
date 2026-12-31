//! Propuestas para una palabra que no existe. Recorre el diccionario letra a letra midiendo cuánto cuesta llegar desde lo escrito:
//! poner una tilde cuesta muy poco (la idea, y el orden, vienen de craft-libs), confundir letras que suenan igual cuesta poco, y
//! cambiar una letra por otra cualquiera cuesta uno.
use crate::letras::{como, sin_tilde_c};
use crate::lexico::{Lexico, Origen};
use fst::raw::{CompiledAddr, Fst};
use fst::Streamer;

/// Una propuesta y lo que cuesta llegar a ella.
#[derive(Clone, Debug, PartialEq)]
pub struct Propuesta {
    pub palabra: String,
    /// Coste de las letras cambiadas, sin contar la frecuencia.
    pub coste: f32,
    /// Coste final: cuanto menor, mejor.
    pub nota: f32,
    pub frec: u8,
}

const TECLAS: [&str; 3] = ["qwertyuiop", "asdfghjklñ", "zxcvbnm"];

fn vecinas(a: char, b: char) -> bool {
    let en = |c: char| TECLAS.iter().enumerate().find_map(|(f, t)| t.chars().position(|x| x == c).map(|p| (f as i32, p as i32)));
    let (Some((f, p)), Some((g, q))) = (en(a), en(b)) else { return false };
    (f - g).abs() <= 1 && (p - q).abs() <= 1
}

/// Coste de escribir `t` donde va `d`.
fn cambio(d: char, t: char) -> f32 {
    if d == t {
        return 0.0;
    }
    let (sd, st) = (sin_tilde_c(d), sin_tilde_c(t));
    if sd == st {
        // Falta la tilde, o sobra: lo segundo es más raro.
        return if d != sd { 0.1 } else { 0.25 };
    }
    let suena = |a: &str| a.contains(sd) && a.contains(st);
    let x = if suena("bv") || suena("sz") || suena("cz") || suena("gj") {
        0.3
    } else if suena("sc") || suena("nñ") || suena("uü") {
        0.35
    } else if suena("iy") || suena("sx") || suena("mn") || suena("kc") || suena("kq") || suena("cq") {
        0.5
    } else if suena("wu") || suena("wg") || suena("hj") || suena("lr") || suena("dt") || suena("ei") || suena("ou") {
        0.8
    } else if vecinas(sd, st) {
        0.85
    } else {
        1.1
    };
    x + if d != sd { 0.05 } else { 0.0 }
}
/// Coste de que falte en lo escrito la letra `d`, detrás de `antes`.
fn falta(d: char, antes: Option<char>) -> f32 {
    if d == 'h' {
        0.3
    } else if antes == Some(d) {
        0.45
    } else {
        0.9
    }
}
/// Coste de que sobre en lo escrito la letra `t`, detrás de `antes`.
fn sobra(t: char, antes: Option<char>) -> f32 {
    if t == 'h' {
        0.3
    } else if antes == Some(t) {
        0.4
    } else {
        0.9
    }
}
/// Dos letras del diccionario por una escrita: `qu`/`k`, `ll`/`y`.
fn dos_por_una(a: char, b: char, t: char) -> Option<f32> {
    match (a, b, t) {
        ('q', 'u', 'k') => Some(0.3),
        ('l', 'l', 'y') => Some(0.3),
        ('c', 'c', 'x') | ('x', 'c', 's') | ('s', 'c', 's' | 'c' | 'z') | ('x', 'c', 'x') => Some(0.4),
        ('q', 'u', 'q' | 'c') => Some(0.5),
        ('g', 'ü' | 'u', 'w') | ('h', 'u', 'w') => Some(0.4),
        ('c', 'h', 'x') => Some(0.5),
        _ => None,
    }
}
/// Una letra del diccionario por dos escritas: `y`/`ll`, `ñ`/`ny`.
fn una_por_dos(d: char, a: char, b: char) -> Option<f32> {
    match (d, a, b) {
        ('y', 'l', 'l') => Some(0.3),
        ('x', 'c', 'c') | ('x', 'k', 's') | ('x', 'c', 's') => Some(0.4),
        ('ñ', 'n', 'y' | 'i') | ('ñ', 'g', 'n') => Some(0.4),
        ('c', 'q', 'u') | ('g', 'g', 'u') | ('g', 'g', 'h') => Some(0.5),
        ('f', 'p', 'h') => Some(0.4),
        ('c', 's', 'c') | ('s', 's', 'c') => Some(0.4),
        _ => None,
    }
}

struct Busca<'a> {
    fst: &'a Fst<Vec<u8>>,
    q: Vec<char>,
    max: f32,
    salida: Vec<(String, f32, u64)>,
    pasos: usize,
}

impl Busca<'_> {
    /// Lo que cuesta llegar de lo escrito a una palabra dada.
    fn distancia(&self, w: &str) -> f32 {
        let mut filas = vec![vec![0.0f32]];
        for j in 0..self.q.len() {
            let x = filas[0][j] + sobra(self.q[j], (j > 0).then(|| self.q[j - 1]));
            filas[0].push(x);
        }
        let c: Vec<char> = w.chars().collect();
        for i in 0..c.len() {
            let f = self.fila(&c[..i], c[i], &filas[i], (i > 0).then(|| filas[i - 1].as_slice()));
            filas.push(f);
        }
        filas[c.len()][self.q.len()]
    }

    fn fila(&self, pre: &[char], c: char, ant: &[f32], ant2: Option<&[f32]>) -> Vec<f32> {
        let q = &self.q;
        let m = pre.len();
        let mut r = Vec::with_capacity(q.len() + 1);
        r.push(ant[0] + falta(c, pre.last().copied()));
        for j in 1..=q.len() {
            let t = q[j - 1];
            let mut x = ant[j - 1] + cambio(c, t);
            x = x.min(ant[j] + falta(c, pre.last().copied()));
            x = x.min(r[j - 1] + sobra(t, (j > 1).then(|| q[j - 2])));
            if j > 1 {
                if let Some(k) = una_por_dos(c, q[j - 2], t) {
                    x = x.min(ant[j - 2] + k);
                }
            }
            if let (Some(a2), true) = (ant2, m > 0) {
                let p = pre[m - 1];
                if j > 1 && sin_tilde_c(p) == t && sin_tilde_c(c) == q[j - 2] && p != c {
                    x = x.min(a2[j - 2] + 0.7);
                }
                if let Some(k) = dos_por_una(p, c, t) {
                    x = x.min(a2[j - 1] + k);
                }
            }
            r.push(x);
        }
        r
    }

    fn baja(&mut self, dir: CompiledAddr, sal: u64, pre: &mut Vec<char>, filas: &mut Vec<Vec<f32>>, bytes: &mut Vec<u8>) {
        self.pasos += 1;
        if self.pasos > 400_000 {
            return;
        }
        let fst = self.fst;
        let n = fst.node(dir);
        if bytes.is_empty() && n.is_final() {
            let d = filas[filas.len() - 1][self.q.len()];
            if d <= self.max {
                self.salida.push((pre.iter().collect(), d, sal + n.final_output().value()));
            }
        }
        for t in n.transitions() {
            bytes.push(t.inp);
            let s = sal + t.out.value();
            match std::str::from_utf8(bytes) {
                Ok(x) => {
                    let c = x.chars().next().unwrap();
                    if c.is_lowercase() {
                        let k = filas.len();
                        let f = self.fila(pre, c, &filas[k - 1], (k > 1).then(|| filas[k - 2].as_slice()));
                        // Una letra más puede costar solo 0,3 (dos por una): se deja ese margen al podar.
                        if f.iter().chain(filas[k - 1].iter()).copied().fold(f32::MAX, f32::min) <= self.max && f.iter().copied().fold(f32::MAX, f32::min) <= self.max + 0.3 {
                            let mut nb = vec![];
                            pre.push(c);
                            filas.push(f);
                            self.baja(t.addr, s, pre, filas, &mut nb);
                            filas.pop();
                            pre.pop();
                        }
                    }
                }
                Err(_) if bytes.len() < 4 => self.baja(t.addr, s, pre, filas, bytes),
                Err(_) => {}
            }
            bytes.pop();
        }
    }
}

/// Lo más que puede costar una propuesta: una letra y poco más.
const LEJOS: f32 = 1.05;

/// Las letras de una palabra, sin tildes y sin contar las que se confunden al oído.
fn bolsa(w: impl Iterator<Item = char>) -> ([i8; 28], usize) {
    let (mut b, mut n) = ([0i8; 28], 0);
    for c in w {
        let i = match sin_tilde_c(c) {
            'h' => continue,
            'v' => 1,
            'z' | 'c' | 'k' | 'q' => 18,
            'y' => 8,
            'ü' => 20,
            'ñ' => 26,
            c @ 'a'..='z' => c as usize - 'a' as usize,
            _ => 27,
        };
        b[i] += 1;
        n += 1;
    }
    (b, n)
}

/// Qué letras hay, sin contar cuántas.
fn marca(b: &[i8; 28]) -> u32 {
    b.iter().enumerate().fold(0, |m, (i, n)| if *n > 0 { m | 1 << i } else { m })
}

/// Una palabra que se puede proponer, con lo justo para descartarla deprisa.
pub struct Candidata {
    palabra: Box<str>,
    marca: u32,
    letras: u8,
    inicial: char,
    frec: u8,
    dudosa: bool,
}

/// Las palabras que se proponen cuando hay varias faltas. Se saca del diccionario la primera vez que hace falta.
pub fn indice(lx: &Lexico) -> Vec<Candidata> {
    let mut o = vec![];
    let mut r = lx.mapa().stream();
    while let Some((k, v)) = r.next() {
        let e = crate::lexico::Entrada::desempaqueta(v);
        if e.frec < 3 || k.len() < 4 || !matches!(e.origen, Origen::Diccionario | Origen::Unimorph) {
            continue;
        }
        if let Ok(w) = std::str::from_utf8(k) && w.chars().all(char::is_lowercase) {
            let (b, n) = bolsa(w.chars());
            o.push(Candidata { palabra: w.into(), inicial: w.chars().next().unwrap_or(' '), marca: marca(&b), letras: n as u8, frec: e.frec, dudosa: e.origen == Origen::Unimorph });
        }
    }
    // Por su largo: así solo se miran las que pueden parecerse.
    o.sort_by_key(|x| x.letras);
    o
}

/// Por qué letra puede empezar lo que se quiso escribir con `c` delante.
fn comienzos(q: &[char]) -> String {
    let mut o = String::new();
    let mut pon = |c: char| {
        let c = sin_tilde_c(c);
        o.push(c);
        o.push_str(match c {
            'b' => "v", 'v' => "bu", 's' => "czpe", 'z' => "sc", 'c' => "skqz", 'k' => "cq", 'q' => "ck", 'g' => "jhw", 'j' => "gh", 'y' => "l", 'l' => "y", 'i' => "yh", 'x' => "s", 'w' => "gh",
            'a' | 'e' | 'o' | 'u' => "h",
            _ => "",
        });
    };
    pon(q[0]);
    // Las dos primeras cambiadas de sitio, o una hache que sobra.
    if let Some(c) = q.get(1) {
        pon(*c);
    }
    o.chars().flat_map(|c| [Some(c), match c { 'a' => Some('á'), 'e' => Some('é'), 'i' => Some('í'), 'o' => Some('ó'), 'u' => Some('ú'), _ => None }]).flatten().collect()
}

/// Lo que se puede haber querido escribir cuando hay varias faltas juntas: «extraoridinarmiante», «enbestigazion». Se comparan
/// primero las letras, sin mirar el orden, y solo con las que más se parecen se mide lo que cuesta llegar.
pub fn lejanas(lx: &Lexico, escrita: &str, cuantas: usize) -> Vec<Propuesta> {
    let q: Vec<char> = escrita.to_lowercase().chars().collect();
    let n = q.len();
    if !(4..=30).contains(&n) {
        return vec![];
    }
    let (bolsa_q, nq) = bolsa(q.iter().copied());
    // Cuantas más letras tiene la palabra, más faltas aguanta sin dejar de reconocerse.
    let tope = (n as f32 * 0.27).clamp(1.3, 5.0);
    let letras: Vec<char> = comienzos(&q).chars().collect();
    let b = Busca { fst: lx.mapa().as_fst(), q, max: tope, salida: vec![], pasos: 0 };
    let ix = lx.indice();
    let huella_q = marca(&bolsa_q);
    let mira = |dentro: bool, tope: f32| {
        let mut l: Vec<(f32, &str, u8, bool)> = vec![];
        let (menos, mas) = ((nq as f32 - tope).ceil().max(0.0) as u8, (nq as f32 + tope).floor() as u8);
        for x in &ix[ix.partition_point(|x| x.letras < menos)..ix.partition_point(|x| x.letras <= mas)] {
            // Cada letra que está en una y no en la otra es, por lo menos, media falta.
            if (x.marca ^ huella_q).count_ones() as f32 > tope * 2.0 || letras.contains(&x.inicial) != dentro {
                continue;
            }
            let (b, m) = bolsa(x.palabra.chars());
            let suma: u32 = b.iter().zip(&bolsa_q).map(|(x, y)| u32::from(x.abs_diff(*y))).sum();
            // Cambiar una letra cuenta dos veces; ponerla o quitarla, una.
            let faltas = (suma as f32 + m.abs_diff(nq) as f32) / 2.0;
            if faltas <= tope {
                l.push((faltas - 0.09 * f32::from(x.frec), &x.palabra, x.frec, x.dudosa));
            }
        }
        l.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        l.truncate(400);
        l.into_iter()
            .filter_map(|(_, w, frec, dudosa)| {
                let d = b.distancia(w);
                (d <= tope).then(|| Propuesta { nota: d + if dudosa { 0.3 } else { 0.0 } - 0.075 * f32::from(frec), palabra: w.into(), coste: d, frec })
            })
            .collect::<Vec<_>>()
    };
    let mut o = mira(true, tope);
    // Si por esa letra no empieza nada que se le parezca bastante, la falta puede estar en la primera.
    if n > 5 && o.iter().all(|p| p.coste > n as f32 * 0.12) {
        o.extend(mira(false, tope.min(3.0)));
    }
    o.sort_by(|a, b| a.nota.total_cmp(&b.nota).then_with(|| a.palabra.cmp(&b.palabra)));
    if let Some(una) = o.first().map(|p| p.nota) {
        o.retain(|p| p.nota <= una + 0.8);
    }
    o.truncate(cuantas);
    for p in &mut o {
        p.palabra = como(escrita, &p.palabra);
    }
    o
}

/// Las mejores propuestas para `escrita`, de la más probable a la menos, con sus mayúsculas.
pub fn propone(lx: &Lexico, escrita: &str, cuantas: usize) -> Vec<Propuesta> {
    let mut o = busca(lx, escrita, LEJOS);
    o.truncate(cuantas);
    o
}

fn busca(lx: &Lexico, escrita: &str, max: f32) -> Vec<Propuesta> {
    let q: Vec<char> = escrita.to_lowercase().chars().collect();
    let n = q.len();
    if n == 0 || n > 30 {
        return vec![];
    }
    let mut pri = vec![0.0f32];
    for j in 0..n {
        pri.push(pri[j] + sobra(q[j], (j > 0).then(|| q[j - 1])));
    }
    let fst = lx.mapa().as_fst();
    // Más lejos no se busca: lo que saldría ya no se parece, y Palma, si duda, calla.
    let mut b = Busca { fst, q, max, salida: vec![], pasos: 0 };
    b.baja(fst.root().addr(), 0, &mut vec![], &mut vec![pri], &mut vec![]);
    let mut o: Vec<Propuesta> = b
        .salida
        .into_iter()
        .filter_map(|(w, d, v)| {
            let e = crate::lexico::Entrada::desempaqueta(v);
            let extra = match e.origen {
                Origen::Diccionario => 0.0,
                Origen::Regional => 0.25,
                Origen::Unimorph => 0.3,
                Origen::Vista if e.frec >= 7 => 0.4,
                _ => return None,
            };
            Some(Propuesta { nota: d + extra - 0.075 * f32::from(e.frec), palabra: w, coste: d, frec: e.frec })
        })
        .collect();
    // Falta un espacio: aveces, porfavor, nose.
    let bajas: String = escrita.to_lowercase();
    for (i, _) in bajas.char_indices().skip(1) {
        let (a, c) = bajas.split_at(i);
        if let Some((a, c, d)) = parte(lx, a, c) {
            let f = |w: &str| lx.busca(w).map_or(0, |e| e.frec);
            let m = f(&a).min(f(&c));
            if m >= 11 && (a.chars().count() > 1 || matches!(a.as_str(), "a" | "o" | "y")) {
                o.push(Propuesta { palabra: format!("{a} {c}"), coste: 0.6 + d, nota: 0.75 + d - 0.055 * f32::from(m), frec: m });
            }
        }
    }
    o.sort_by(|a, b| a.nota.total_cmp(&b.nota).then_with(|| a.palabra.cmp(&b.palabra)));
    o.dedup_by(|a, b| a.palabra == b.palabra);
    for p in &mut o {
        p.palabra = como(escrita, &p.palabra);
    }
    o
}

/// Dos palabras corrientes pegadas; a la segunda le puede faltar la tilde (nose → no sé).
fn parte(lx: &Lexico, a: &str, c: &str) -> Option<(String, String, f32)> {
    let vale = |w: &str| lx.busca(w).is_some_and(|e| e.origen == Origen::Diccionario && e.frec >= 11);
    if c.chars().count() < 2 || a == "in" || !vale(a) {
        return None;
    }
    if a == "no" && c == "se" {
        return Some((a.into(), "sé".into(), 0.0));
    }
    vale(c).then(|| (a.into(), c.into(), 0.0))
}
