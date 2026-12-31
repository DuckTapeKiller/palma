//! Estropea frases bien escritas para que el revisor a fondo aprenda a arreglarlas.
//! Salida, por línea: las palabras, la etiqueta de cada una y lo que falta delante de cada una.
use palma_core::avisos::{Clase, regla};
use palma_core::cambios::*;
use palma_core::contexto::mezcla;
use palma_core::letras::{lleva_tilde, sin_tilde};
use palma_core::lexico::{Lexico, Origen};
use palma_core::revisa::Palma;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::{fs, thread};

pub struct Azar(pub u64);
impl Azar {
    pub fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mezcla(self.0)
    }
    pub fn p(&mut self, x: f64) -> bool {
        (self.n() >> 11) as f64 / (1u64 << 53) as f64 <= x && x > 0.0
    }
    pub fn de<'a, T>(&mut self, l: &'a [T]) -> &'a T {
        &l[(self.n() >> 8) as usize % l.len()]
    }
}

/// Lo que se confunde al escribir deprisa. Se cambia una por cualquiera de las otras.
const LIOS: &[&str] = &[
    "le|les", "lo|los|le", "la|las|le", "el|en|es", "el|al", "un|una|uno", "unos|unas", "de|del", "a|al", "por|para", "a|ha", "he|e", "has|haz", "hay|ahí", "haber|a ver", "porque|por que|por qué|porqué", "si no|sino", "sino|pero", "aparte|a parte", "demás|de más", "también|tan bien", "sobre todo|sobretodo", "que|de que", "que|qué", "y|e", "o|u", "este|esté", "es|son", "está|están", "ha|han", "era|eran", "va|van", "tu|tú|su", "mi|mí", "si|sí", "mucho|muy", "mucho|muchos", "esto|este|esta", "eso|ese|esa", "se|sé|me", "ya|y", "muy|más",
    "haya|halla", "más|mas",
    "como|cómo",
];
const SOBRAN: [&str; 16] = ["de", "que", "a", "la", "el", "se", "en", "lo", "y", "le", "un", "los", "por", "con", "me", "ya"];
const PREFIJOS: [&str; 9] = ["mini", "super", "anti", "auto", "ex", "multi", "sub", "inter", "contra"];

struct Pieza {
    bien: String,
    mal: Vec<String>,
    et: Vec<usize>,
    falta: usize,
}

fn palabra(t: &str) -> bool {
    t.starts_with(char::is_alphabetic)
}

/// Una errata: una letra de más, de menos, cambiada por la de al lado o dos cambiadas de sitio.
pub fn errata(w: &str, z: &mut Azar) -> String {
    let mut c: Vec<char> = w.chars().collect();
    let i = z.n() as usize % c.len();
    match z.n() % 5 {
        0 => {
            c.remove(i);
        }
        1 if i + 1 < c.len() => c.swap(i, i + 1),
        2 => c.insert(i, c[i]),
        3 => c.insert(i, *z.de(&['a', 'e', 'o', 's', 'r', 'n', 'l', 'i'])),
        _ => {
            const T: [&str; 3] = ["qwertyuiop", "asdfghjklñ", "zxcvbnm"];
            let k = sin_tilde(&c[i].to_string()).chars().next().unwrap();
            if let Some((f, p)) = T.iter().find_map(|f| f.chars().position(|x| x == k).map(|p| (f, p))) {
                let l: Vec<char> = f.chars().collect();
                c[i] = l[if p + 1 < l.len() && z.p(0.5) || p == 0 { p + 1 } else { p - 1 }];
            }
        }
    }
    c.into_iter().collect()
}

fn estropea(lx: &Lexico, lios: &HashMap<&str, Vec<&str>>, t: &[&str], z: &mut Azar) -> (Vec<String>, Vec<usize>, Vec<usize>) {
    let limpia = z.p(0.28);
    let mut o: Vec<Pieza> = vec![];
    let sin_abre = z.p(0.55);
    let sin_comas = z.p(0.2);
    let sin_punto = z.p(0.35);
    let p_tilde = if limpia { 0.0 } else { *z.de(&[0.0, 0.0, 0.15, 0.4, 1.0, 1.0]) };
    let p_nombre = if limpia { 0.0 } else { *z.de(&[0.0, 0.0, 0.1, 0.6, 1.0]) };
    let empieza_baja = !limpia && z.p(0.3);
    let p_alta = if limpia || !z.p(0.12) { 0.0 } else { 0.12 };
    // Cuánto se equivoca quien escribe en lo demás.
    let m = if limpia { 0.0 } else { *z.de(&[0.3, 1.0, 1.0, 2.0, 4.0]) };
    let mut falta = 0;
    let mut inicio = true;
    let n = t.len();
    for (i, w) in t.iter().enumerate() {
        if !palabra(w) {
            if matches!(*w, "¿" | "¡") && sin_abre {
                falta = if *w == "¿" { 2 } else { 3 };
                continue;
            }
            if *w == "," && sin_comas || *w == "." && i + 1 == n && sin_punto {
                continue;
            }
            o.push(Pieza { bien: (*w).into(), mal: vec![(*w).into()], et: vec![0], falta: std::mem::take(&mut falta) });
            if w.chars().any(|c| c.is_ascii_digit()) {
                inicio = false;
            }
            continue;
        }
        let bien = w.to_string();
        let b = bien.to_lowercase();
        let alta = bien != b;
        let primera = std::mem::replace(&mut inicio, false);
        // Falta entera.
        let resto = i + 1 < n && palabra(t[i + 1]);
        if let Some(k) = FALTAN.iter().skip(4).position(|f| *f == bien) && falta == 0 && resto && !primera && z.p(0.022 * m * if matches!(b.as_str(), "a" | "que" | "de") { 1.6 } else { 0.8 }) {
            falta = k + 4;
            continue;
        }
        // Sobra una.
        if falta == 0 && !primera && z.p(0.004 * m) {
            let s = if z.p(0.4) { b.clone() } else { z.de(&SOBRAN).to_string() };
            if !t.get(i.wrapping_sub(1)).is_some_and(|x| x.to_lowercase() == s) || s == b {
                o.push(Pieza { bien: String::new(), mal: vec![s], et: vec![Cambio::Quita as usize], falta: 0 });
            }
        }
        let mut mal = b.clone();
        let e = lx.busca(&b);
        let corriente = e.is_some_and(|e| !matches!(e.origen, Origen::Vista | Origen::Nombre)) && !(alta && !primera);
        let mut tocada = false;
        if corriente && z.p(0.03 * m) && let Some(l) = lios.get(b.as_str()) {
            mal = z.de(l).to_string();
            tocada = true;
        } else if corriente && z.p(0.03 * m) {
            // Concordancia: el mismo nombre, adjetivo o verbo con otro género u otro número.
            for _ in 0..6 {
                let c = *z.de(&[Cambio::Plural, Cambio::Singular, Cambio::Femenino, Cambio::Masculino, Cambio::Verbo3P, Cambio::Verbo3S, Cambio::Verbo3P, Cambio::Verbo3S]);
                // Solo si el camino de vuelta existe.
                if let Some(x) = aplica(lx, c, &b).filter(|x| etiqueta(lx, x, &b) != Cambio::Otra as usize) {
                    mal = x;
                    tocada = true;
                    break;
                }
            }
        } else if corriente && z.p(0.05 * m) {
            let l = grupo(lx, &b, false);
            if !l.is_empty() && b.chars().count() > 1 {
                mal = z.de(&l).clone();
                tocada = true;
            }
        } else if corriente && b.chars().count() > 3 && z.p(0.012 * m) {
            // Una errata que da otra palabra que existe; si no, a veces se deja como está.
            for _ in 0..8 {
                let x = errata(&b, z);
                if x != b && lx.busca(&x).is_some_and(|e| e.frec > 3 && matches!(e.origen, Origen::Diccionario)) && sin_tilde(&x) != sin_tilde(&b) {
                    mal = x;
                    tocada = true;
                    break;
                }
            }
        } else if b.chars().count() > 3 && z.p(0.012 * m) {
            mal = errata(&b, z);
            tocada = true;
        } else if corriente && z.p(0.012 * m) {
            // Una tilde de más o la de otra persona: «hablo» por «habló» y al revés.
            let l = grupo(lx, &b, true);
            if !l.is_empty() {
                mal = z.de(&l).clone();
                tocada = true;
            }
        }
        if !tocada && lleva_tilde(&b) && z.p(p_tilde) {
            mal = sin_tilde(&b);
        }
        // Mayúsculas.
        let mut escrita = mal.clone();
        if mal == b && !alta {
            if p_alta > 0.0 && !primera && b.chars().count() > 3 && z.p(p_alta * if e.is_some_and(|e| lx.clase(&b).is_some_and(|c| c.tiene("N") || c.tiene("A")) && e.frec > 0) { 2.0 } else { 0.3 }) {
                escrita = palma_core::letras::mayuscula(&mal);
            }
        } else if alta {
            // Una palabra corriente con mayúscula y sola no se sabe si está bien: no se enseña nada con ella.
            let sola = !(i.saturating_sub(3)..n.min(i + 4)).any(|j| j != i && palabra(t[j]) && t[j].starts_with(char::is_uppercase) && j > 0);
            let quita = if primera { empieza_baja } else { !(sola && e.is_some_and(|e| matches!(e.origen, Origen::Diccionario) && lx.busca(w).is_none())) && z.p(p_nombre) };
            if !quita {
                escrita = if bien.chars().skip(1).any(char::is_uppercase) { if mal == b { bien.clone() } else { mal.clone() } } else { palma_core::letras::mayuscula(&mal) };
            }
        }
        // Partida: «mini carteles».
        if escrita == bien && corriente && z.p(0.004 * m) && let Some(p) = PREFIJOS.iter().find(|p| b.strip_prefix(**p).is_some_and(|r| r.chars().count() > 3 && lx.busca(r).is_some_and(|e| e.frec > 3))) {
            let r = escrita[p.len()..].to_string();
            o.push(Pieza { bien: String::new(), mal: vec![escrita[..p.len()].into()], et: vec![0], falta: std::mem::take(&mut falta) });
            o.push(Pieza { bien: String::new(), mal: vec![r], et: vec![0], falta: 1 });
            continue;
        }
        if let Some((x, y)) = escrita.split_once(' ') {
            // Una palabra buena escrita en dos: la primera se cambia por la buena y la segunda sobra.
            let et = etiqueta(lx, x, &bien);
            let et = if et >= CAMBIOS.len() { et } else { FIJAS.iter().position(|f| *f == b).map_or(Cambio::Otra as usize, |i| i + CAMBIOS.len()) };
            o.push(Pieza { bien, mal: vec![x.into(), y.into()], et: vec![et, Cambio::Quita as usize], falta: std::mem::take(&mut falta) });
            continue;
        }
        let et = etiqueta(lx, &escrita, &bien);
        o.push(Pieza { bien, mal: vec![escrita], et: vec![et], falta: std::mem::take(&mut falta) });
    }
    // «por que» por «porque», «a parte» por «aparte»: dos palabras buenas escritas de otra manera.
    let mut k = 0;
    while k + 1 < o.len() && m > 0.0 {
        let par = format!("{} {}", o[k].bien.to_lowercase(), o[k + 1].bien.to_lowercase());
        if o[k].et == [0] && o[k + 1].et == [0] && o[k].mal.len() == 1 && o[k + 1].falta == 0 && z.p(0.12 * m) && let Some(l) = lios.get(par.as_str()) {
            let x = z.de(l).to_string();
            let alto = o[k].mal[0].starts_with(char::is_uppercase);
            let sube = |w: &str| if alto { palma_core::letras::mayuscula(w) } else { w.to_string() };
            let f = FIJAS.iter().position(|f| *f == par);
            if let Some(f) = f {
                if let Some((a, b)) = x.split_once(' ') {
                    // «por que» → «por qué»: solo cambia la segunda.
                    o[k].mal = vec![sube(a)];
                    let bien = o[k + 1].bien.clone();
                    o[k + 1].et = vec![etiqueta(lx, b, &bien)];
                    o[k + 1].mal = vec![b.into()];
                } else {
                    o[k].mal = vec![sube(&x)];
                    o[k].et = vec![CAMBIOS.len() + f];
                    o.remove(k + 1);
                }
            }
        }
        k += 1;
    }
    let mut r = (vec![], vec![], vec![]);
    for p in o {
        for (j, (w, e)) in p.mal.into_iter().zip(p.et).enumerate() {
            r.0.push(w);
            r.1.push(e);
            r.2.push(if j == 0 { p.falta } else { 0 });
        }
    }
    r
}

/// Orden «estropea»: `textos=a.tok*2,b.tok salida=… [cuantas=…] [semilla=…]`. Se saltan las frases en las que Palma ya ve algo mal.
pub fn orden(datos: &str, op: &HashMap<String, String>) -> Result<(), String> {
    let l = Palma::nuevo(palma_core::datos::lee(&fs::read(datos).map_err(|e| e.to_string())?)?);
    drop(l);
    let b = fs::read(datos).map_err(|e| e.to_string())?;
    let semilla: u64 = op.get("semilla").and_then(|x| x.parse().ok()).unwrap_or(1);
    let mut lios: HashMap<&str, Vec<&str>> = HashMap::new();
    for g in LIOS {
        let v: Vec<&str> = g.split('|').collect();
        for x in &v {
            lios.entry(x).or_default().extend(v.iter().filter(|y| *y != x));
        }
    }
    let mut sal = std::io::BufWriter::new(fs::File::create(op.get("salida").ok_or("falta salida=")?).map_err(|e| e.to_string())?);
    let mut total = [0usize; 3];
    for t in op.get("textos").ok_or("falta textos=")?.split(',') {
        let (p, v) = t.split_once('*').map_or((t, 1.0), |(p, v)| (p, v.parse().unwrap_or(1.0)));
        let s = fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?;
        let v: f64 = v;
        let mut f: Vec<&str> = s.lines().filter(|l| (3..=60).contains(&(l.matches(' ').count() + 1))).collect();
        if v < 1.0 {
            let mut z = Azar(semilla);
            f.retain(|_| z.p(v));
        }
        let trozo = f.len().div_ceil(8).max(1);
        let r: Vec<(String, usize)> = thread::scope(|sc| {
            let h: Vec<_> = f.chunks(trozo).enumerate().map(|(q, f)| {
                let (b, lios) = (&b, &lios);
                sc.spawn(move || {
                    let l = Palma::nuevo(palma_core::datos::lee(b).unwrap());
                    let mut o = String::new();
                    let mut malas = 0;
                    for (i, x) in f.iter().enumerate() {
                        // Lo que ya está mal en el texto enseñaría al revés.
                        if l.revisa(x, false).iter().any(|a| matches!(regla(a.regla).clase, Clase::Ortografia | Clase::Tildes | Clase::Confusiones | Clase::Gramatica) && a.regla != "variedad" || a.regla == "mayuscula-sobra") {
                            malas += 1;
                            continue;
                        }
                        let t: Vec<&str> = x.split(' ').filter(|x| !x.is_empty()).collect();
                        for k in 0..v.ceil() as usize {
                            let mut z = Azar(mezcla(semilla ^ (q * trozo + i) as u64 ^ (k as u64) << 40 ^ (x.len() as u64) << 48));
                            let (w, a, c) = estropea(l.lexico(), lios, &t, &mut z);
                            if w.is_empty() {
                                continue;
                            }
                            let j = |v: &[usize]| v.iter().map(usize::to_string).collect::<Vec<_>>().join(" ");
                            let _ = writeln!(o, "{}\t{}\t{}", w.join(" "), j(&a), j(&c));
                        }
                    }
                    (o, malas)
                })
            }).collect();
            h.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (o, m) in r {
            total[0] += o.lines().count();
            total[1] += m;
            sal.write_all(o.as_bytes()).map_err(|e| e.to_string())?;
        }
        println!("{}: van {} frases; {} apartadas porque ya traían algo mal", p.rsplit('/').next().unwrap_or(p), total[0], total[1]);
    }
    Ok(())
}
