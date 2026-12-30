//! Aprende los pesos del modelo de contexto a partir de texto bien escrito, y los mide.
//! FTRL-Proximal con L1: casi todos los pesos acaban en cero y el modelo cabe en unos megas.
use lucio_core::contexto::{BITS, Candidata, Modelo, Vista, candidatas, casilla, dudas, mezcla, piezas, rasgos};
use lucio_core::datos::{Datos, escribe_modelo, junta, lee, separa};
use lucio_core::letras::sin_tilde;
use lucio_core::lexico::Lexico;
use std::collections::HashMap;
use std::sync::RwLock;
use std::sync::atomic::{AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::{fs, thread};

const CUENTA: u32 = 27;

pub struct Ajustes {
    pub alfa: f32,
    pub beta: f32,
    pub l1: f32,
    pub min: u8,
    pub limpia: f32,
    pub hilos: usize,
    pub frac: f64,
    pub paso: f32,
}

impl Ajustes {
    pub fn de(op: &HashMap<String, String>) -> Result<Self, String> {
        let n = |k: &str, d: f64| op.get(k).map_or(Ok(d), |x| x.parse::<f64>().map_err(|_| format!("«{k}» no es un número")));
        Ok(Ajustes { alfa: n("alfa", 0.03)? as f32, beta: n("beta", 0.1)? as f32, l1: n("l1", 1.0)? as f32, min: n("min", 3.0)? as u8, limpia: n("limpiar", 4.0)? as f32, hilos: n("hilos", 3.0)? as usize, frac: n("frac", 1.0)?, paso: n("paso", 0.02)? as f32 })
    }
}

fn mcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { mcd(b, a % b) }
}

/// Los grupos se repiten millones de veces: se guardan sus claves ya calculadas.
#[derive(Default)]
struct Cache(RwLock<HashMap<String, std::sync::Arc<Vec<Candidata>>>>);
impl Cache {
    fn de(&self, lx: &Lexico, g: &[String]) -> std::sync::Arc<Vec<Candidata>> {
        if let Some(c) = self.0.read().unwrap().get(&g[0]) {
            return c.clone();
        }
        let c = std::sync::Arc::new(candidatas(lx, g));
        self.0.write().unwrap().insert(g[0].clone(), c.clone());
        c
    }
}

/// Escribe la frase como la escribiría alguien con prisa: a menudo sin ¿ ni ¡, sin comas o sin punto final.
fn informal(f: &str, z: u64) -> Vec<&str> {
    let azar = |n: u32| (mezcla(z ^ u64::from(n)) % 100) as u32;
    let (abre, comas, fin) = (azar(1) < 50, azar(2) < 25, azar(3) < 30);
    let mut t: Vec<&str> = f.split(' ').filter(|t| !(t.is_empty() || abre && matches!(*t, "¿" | "¡") || comas && *t == ",")).collect();
    if fin && t.last() == Some(&".") {
        t.pop();
    }
    t
}

pub fn entrena(d: &Datos, textos: &[(String, f64)], aj: &Ajustes) -> Result<(Vec<(usize, i8)>, f32), String> {
    let lx = &d.lexico;
    let bruto: Vec<String> = textos.iter().map(|t| fs::read_to_string(&t.0).map_err(|e| format!("{}: {e}", t.0))).collect::<Result<_, _>>()?;
    let mut fr: Vec<&str> = vec![];
    let mut c = 0u64;
    for (t, (_, veces)) in bruto.iter().zip(textos) {
        let p = veces * aj.frac;
        for l in t.lines() {
            c += 1;
            let (e, r) = (p.floor() as usize, p.fract());
            for _ in 0..e + usize::from((mezcla(c) % 100_000) as f64 / 1e5 < r) {
                fr.push(l);
            }
        }
    }
    let m = fr.len();
    let cache = Cache::default();
    let vio: Vec<AtomicU8> = (0..1usize << CUENTA).map(|_| AtomicU8::new(0)).collect();
    let cel = |x: u64| (x >> (64 - CUENTA)) as usize;
    let prep = |i: usize| -> (Vec<&str>, Vista) {
        let z = mezcla(i as u64 ^ 0xabcd);
        (informal(fr[i], z), if z % 100 < 45 { Vista::SinTildes } else { Vista::Fiel })
    };
    let nx = AtomicUsize::new(0);
    let nex = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..aj.hilos {
            s.spawn(|| loop {
                let i0 = nx.fetch_add(256, Relaxed);
                if i0 >= m {
                    break;
                }
                for i in i0..m.min(i0 + 256) {
                    let (t, vi) = prep(i);
                    let du = dudas(lx, &t);
                    if du.is_empty() {
                        continue;
                    }
                    let v = piezas(lx, &t, vi);
                    for u in du {
                        nex.fetch_add(1, Relaxed);
                        for x in rasgos(&v, u.en, u.ancho) {
                            let c = &vio[cel(x)];
                            let z = c.load(Relaxed);
                            if z < aj.min {
                                c.store(z + 1, Relaxed);
                            }
                        }
                    }
                }
            });
        }
    });
    eprintln!("  {m} frases, {} ejemplos", nex.load(Relaxed));
    let n = 1usize << BITS;
    let zs: Vec<AtomicU32> = (0..n).map(|_| AtomicU32::new(0)).collect();
    let ns: Vec<AtomicU32> = (0..n).map(|_| AtomicU32::new(0)).collect();
    let g = |v: &Vec<AtomicU32>, i: usize| f32::from_bits(v[i].load(Relaxed));
    let peso = |z: f32, n: f32| if z.abs() <= aj.l1 { 0.0 } else { -(z - z.signum() * aj.l1) * aj.alfa / (aj.beta + n.sqrt()) };
    nx.store(0, Relaxed);
    let mut paso = (m as f64 * 0.6180339) as usize | 1;
    while mcd(paso, m) != 1 {
        paso += 2;
    }
    let malas = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..aj.hilos {
            s.spawn(|| loop {
                let i0 = nx.fetch_add(128, Relaxed);
                if i0 >= m {
                    break;
                }
                for i in i0..m.min(i0 + 128) {
                    let (t, vi) = prep((i as u128 * paso as u128 % m as u128) as usize);
                    let du = dudas(lx, &t);
                    if du.is_empty() {
                        continue;
                    }
                    let v = piezas(lx, &t, vi);
                    for u in du {
                        let Some(oro) = u.grupo.iter().position(|f| *f == u.escrita) else { continue };
                        let ca = cache.de(lx, &u.grupo);
                        let mut f = rasgos(&v, u.en, u.ancho);
                        f.retain(|x| vio[cel(*x)].load(Relaxed) >= aj.min);
                        let mut p: Vec<f32> = ca.iter().map(|c| c.claves.iter().map(|(k, q)| q * f.iter().map(|r| { let j = casilla(*r, *k); peso(g(&zs, j), g(&ns, j)) }).sum::<f32>()).sum()).collect();
                        let mx = p.iter().copied().fold(f32::MIN, f32::max);
                        // Si el modelo, ya con experiencia, está muy seguro de otra forma, lo toma por errata del texto.
                        if aj.limpia > 0.0 && i > m / 5 && mx - p[oro] > aj.limpia {
                            malas.fetch_add(1, Relaxed);
                            continue;
                        }
                        let t: f32 = p.iter().map(|x| (x - mx).exp()).sum();
                        for x in &mut p {
                            *x = (*x - mx).exp() / t;
                        }
                        for (ci, c) in ca.iter().enumerate() {
                            let gr = p[ci] - f32::from(u8::from(ci == oro));
                            if gr.abs() < 1e-3 {
                                continue;
                            }
                            for (k, q) in &c.claves {
                                let d = gr * q;
                                for r in &f {
                                    let j = casilla(*r, *k);
                                    let (z, n0) = (g(&zs, j), g(&ns, j));
                                    let n1 = n0 + d * d;
                                    let w = peso(z, n0);
                                    zs[j].store((z + d - (n1.sqrt() - n0.sqrt()) / aj.alfa * w).to_bits(), Relaxed);
                                    ns[j].store(n1.to_bits(), Relaxed);
                                }
                            }
                        }
                    }
                }
            });
        }
    });
    let mut o = vec![];
    for i in 0..n {
        let w = peso(g(&zs, i), g(&ns, i)) / aj.paso;
        let q = w.round().clamp(-127.0, 127.0) as i8;
        if q != 0 {
            o.push((i, q));
        }
    }
    eprintln!("  {} apartadas por parecer erratas; {} pesos", malas.load(Relaxed), o.len());
    Ok((o, aj.paso))
}

/// Un texto troceado: una frase por línea, con las fichas separadas por espacios.
fn frases(p: &str) -> Result<Vec<Vec<String>>, String> {
    Ok(fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?.lines().map(|l| l.split(' ').map(String::from).collect()).collect())
}
fn palabras(d: &[Vec<String>]) -> usize {
    d.iter().map(|s| s.iter().filter(|t| t.starts_with(char::is_alphabetic)).count()).sum()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Falta,
    Sobra,
    Otra,
}
/// Qué clase de aviso es pasar de una forma a otra.
pub fn tipo(de: &str, a: &str) -> Tipo {
    if sin_tilde(de) != sin_tilde(a) {
        Tipo::Otra
    } else if sin_tilde(de) == de {
        Tipo::Falta
    } else {
        Tipo::Sobra
    }
}

struct Juicio {
    frase: usize,
    en: usize,
    escrita: String,
    buena: String,
    mejor: String,
    ventaja: f32,
    tipo: Tipo,
}

/// Sin `error`, juzga el texto tal cual (cada aviso es una falsa alarma). Con él, estropea una palabra cada vez.
fn juzga(d: &Datos, m: &Modelo, fr: &[Vec<String>], vista: Vista, error: Option<Tipo>) -> Vec<Juicio> {
    let lx = &d.lexico;
    let cache = Cache::default();
    let trozo = fr.len().div_ceil(4).max(1);
    thread::scope(|s| {
        let h: Vec<_> = fr.chunks(trozo).enumerate().map(|(b, fr)| {
            let cache = &cache;
            s.spawn(move || {
                let mut o = vec![];
                for (i, f) in fr.iter().enumerate() {
                    let t: Vec<&str> = f.iter().map(String::as_str).collect();
                    let du = dudas(lx, &t);
                    if du.is_empty() {
                        continue;
                    }
                    let v = piezas(lx, &t, vista);
                    for u in du {
                        let Some(oro) = u.grupo.iter().position(|x| *x == u.escrita) else { continue };
                        let ca = cache.de(lx, &u.grupo);
                        let malas: Vec<usize> = match error {
                            None => vec![oro],
                            Some(t) => (0..ca.len()).filter(|j| *j != oro && tipo(&u.grupo[*j], &u.escrita) == t).collect(),
                        };
                        if malas.is_empty() {
                            continue;
                        }
                        let p = m.puntos(&ca, &rasgos(&v, u.en, u.ancho));
                        let mejor = (0..p.len()).max_by(|a, b| p[*a].total_cmp(&p[*b])).unwrap();
                        for e in malas {
                            o.push(Juicio { frase: b * trozo + i, en: u.en, escrita: u.grupo[e].clone(), buena: u.escrita.clone(), mejor: u.grupo[mejor].clone(), ventaja: p[mejor] - p[e], tipo: tipo(&u.grupo[e], &u.grupo[mejor]) });
                        }
                    }
                }
                o
            })
        }).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

/// La ventaja con la que solo se dan `cuota` falsas alarmas de ese tipo.
fn umbral(fa: &[Juicio], t: Tipo, cuota: f64) -> f32 {
    let mut v: Vec<f32> = fa.iter().filter(|j| j.mejor != j.escrita && j.tipo == t).map(|j| j.ventaja).collect();
    v.sort_by(|a, b| b.total_cmp(a));
    v.get(cuota as usize).map_or(0.5, |x| x + 0.01).max(0.5)
}

pub fn mide(d: &Datos, m: &Modelo, ajuste: &[String], textos: &[String], fallos: Option<&str>) -> Result<[f32; 3], String> {
    let dv: Vec<Vec<String>> = ajuste.iter().map(|t| frases(t)).collect::<Result<Vec<_>, _>>()?.concat();
    let wd = palabras(&dv) as f64;
    let fa = juzga(d, m, &dv, Vista::Fiel, None);
    let u = [umbral(&fa, Tipo::Falta, wd / 15_000.0), umbral(&fa, Tipo::Sobra, wd / 50_000.0), umbral(&fa, Tipo::Otra, wd / 50_000.0)];
    println!("ajuste: {wd} palabras; umbrales: falta {:.2}, sobra {:.2}, otra {:.2}", u[0], u[1], u[2]);
    let um = |t: Tipo| u[t as usize];
    for t in textos {
        let fr = frases(t)?;
        let w = palabras(&fr);
        let nom = t.rsplit('/').next().unwrap_or(t).trim_end_matches(".tok");
        let fa: Vec<Juicio> = juzga(d, m, &fr, Vista::Fiel, None).into_iter().filter(|j| j.mejor != j.escrita).collect();
        print!("{nom} ({w}):");
        for (n, ti) in [("falta", Tipo::Falta), ("sobra", Tipo::Sobra), ("otra", Tipo::Otra)] {
            let e = juzga(d, m, &fr, Vista::Fiel, Some(ti));
            let ok = |x: f32| 100.0 * e.iter().filter(|j| j.mejor == j.buena && j.ventaja > x).count() as f64 / e.len().max(1) as f64;
            let k = fa.iter().filter(|j| j.tipo == ti && j.ventaja > um(ti)).count();
            print!("  {n} {:.1}% ({k} al., a 1/10000 {:.1}%)", ok(um(ti)), ok(umbral(&fa, ti, w as f64 / 10_000.0)));
        }
        let fs_: Vec<Juicio> = juzga(d, m, &fr, Vista::SinTildes, None).into_iter().filter(|j| j.mejor != j.escrita && j.tipo == Tipo::Falta && j.ventaja > 0.5).collect();
        let e = juzga(d, m, &fr, Vista::SinTildes, Some(Tipo::Falta));
        println!("  | sin tildes {:.1}% ({} al.)", 100.0 * e.iter().filter(|j| j.mejor == j.buena && j.ventaja > 0.5).count() as f64 / e.len().max(1) as f64, fs_.len());
        if let Some(p) = fallos {
            let mut v: Vec<&Juicio> = fa.iter().filter(|j| j.ventaja > um(j.tipo)).collect();
            v.sort_by(|a, b| b.ventaja.total_cmp(&a.ventaja));
            let linea = |j: &Juicio| {
                let s = &fr[j.frase];
                format!("{:.2}\t{} → {}\t{} [[{}]] {}\n", j.ventaja, j.escrita, j.mejor, s[j.en.saturating_sub(10)..j.en].join(" "), s[j.en], s[j.en + 1..s.len().min(j.en + 9)].join(" "))
            };
            fs::write(format!("{p}/{nom}.alarmas.txt"), v.into_iter().map(linea).collect::<String>()).map_err(|e| e.to_string())?;
            let perdidas = juzga(d, m, &fr, Vista::Fiel, Some(Tipo::Falta));
            let mut por: HashMap<&str, (usize, usize)> = HashMap::new();
            for j in &perdidas {
                let e = por.entry(&j.buena).or_default();
                e.0 += 1;
                e.1 += usize::from(j.mejor == j.buena && j.ventaja > um(Tipo::Falta));
            }
            let mut v: Vec<_> = por.into_iter().collect();
            v.sort_by_key(|x| std::cmp::Reverse(x.1.0 - x.1.1));
            println!("   más olvidadas: {}", v.iter().take(18).map(|(w, (n, f))| format!("{w} {f}/{n}")).collect::<Vec<_>>().join(", "));
        }
    }
    Ok(u)
}

/// Orden «entrena»: lee la base, aprende, mide y escribe la base con el modelo dentro.
pub fn orden(base: &str, salida: &str, op: &HashMap<String, String>) -> Result<(), String> {
    let b = fs::read(base).map_err(|e| e.to_string())?;
    let d = lee(&b)?;
    let aj = Ajustes::de(op)?;
    let lista = |k: &str| -> Vec<String> { op.get(k).map(|x| x.split(',').filter(|x| !x.is_empty()).map(String::from).collect()).unwrap_or_default() };
    let textos: Vec<(String, f64)> = lista("textos").into_iter().map(|t| t.split_once('*').map_or((t.clone(), 1.0), |(p, v)| (p.into(), v.parse().unwrap_or(1.0)))).collect();
    let (pares, escala) = entrena(&d, &textos, &aj)?;
    let m = Modelo::nuevo(pares.iter().copied(), escala, [0.0; 3]);
    let u = mide(&d, &m, &lista("ajuste"), &lista("medir"), op.get("fallos").map(String::as_str))?;
    let bytes = escribe_modelo(&pares, escala, u);
    println!("modelo de {:.1} MB", bytes.len() as f64 / 1e6);
    let mut s: Vec<(String, &[u8])> = separa(&b)?.into_iter().filter(|x| x.0 != "modelo").collect();
    s.push(("modelo".into(), &bytes));
    let r: Vec<(&str, &[u8])> = s.iter().map(|x| (x.0.as_str(), x.1)).collect();
    fs::write(salida, junta(&r)).map_err(|e| e.to_string())
}

/// Orden «mide»: mide un archivo de datos que ya lleva modelo.
pub fn solo_mide(base: &str, op: &HashMap<String, String>) -> Result<(), String> {
    let d = lee(&fs::read(base).map_err(|e| e.to_string())?)?;
    let lista = |k: &str| -> Vec<String> { op.get(k).map(|x| x.split(',').map(String::from).collect()).unwrap_or_default() };
    mide(&d, d.modelo.as_ref().ok_or("los datos no llevan modelo")?, &lista("ajuste"), &lista("medir"), op.get("fallos").map(String::as_str)).map(|_| ())
}
