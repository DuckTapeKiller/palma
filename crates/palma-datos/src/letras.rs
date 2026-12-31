//! Mide las propuestas: estropea palabras corrientes con una, dos o tres erratas o faltas y mira en qué puesto sale la buena.
use crate::estropea::{Azar, errata};
use palma_core::datos::lee;
use palma_core::lexico::{Entrada, Origen};
use palma_core::sugerencias::{lejanas, propone};
use std::{fs, thread};

/// Las faltas de quien escribe como suena.
const SUENA: [(&str, &str); 22] = [("b", "v"), ("v", "b"), ("c", "s"), ("z", "s"), ("s", "c"), ("ll", "y"), ("y", "ll"), ("h", ""), ("g", "j"), ("j", "g"), ("qu", "k"), ("c", "k"), ("mb", "nb"), ("mp", "np"), ("x", "s"), ("nst", "st"), ("ción", "sion"), ("rr", "r"), ("cc", "c"), ("gu", "g"), ("hu", "w"), ("bs", "s")];

pub fn orden(datos: &str) -> Result<(), String> {
    let d = lee(&fs::read(datos).map_err(|e| e.to_string())?)?;
    let lx = &d.lexico;
    let mut l: Vec<String> = vec![];
    let mut r = lx.mapa().stream();
    use palma_core::fst::Streamer;
    while let Some((k, v)) = r.next() {
        let e = Entrada::desempaqueta(v);
        if let Ok(w) = std::str::from_utf8(k) && e.origen == Origen::Diccionario && e.frec >= 7 && w.chars().count() > 4 && w.chars().all(|c| c.is_lowercase()) {
            l.push(w.into());
        }
    }
    let t = std::time::Instant::now();
    println!("{} palabras que proponer, listas en {:.0} ms", lx.indice().len(), t.elapsed().as_secs_f64() * 1e3);
    for faltas in 1..=4 {
        let r: Vec<([usize; 5], Vec<String>)> = thread::scope(|s| {
            let h: Vec<_> = (0..5u64).map(|q| {
                let l = &l;
                s.spawn(move || {
                    let mut z = Azar(faltas * 100 + q);
                    let (mut c, mut mal) = ([0; 5], vec![]);
                    while c[0] < 100 {
                        let w = z.de(l).clone();
                        if w.chars().count() < 4 + 2 * faltas as usize {
                            continue;
                        }
                        let mut x = palma_core::letras::sin_tilde(&w);
                        for _ in 0..faltas {
                            let k: Vec<_> = SUENA.iter().filter(|s| x.contains(s.0)).collect();
                            x = if !k.is_empty() && z.p(0.45) { let s = z.de(&k); x.replacen(s.0, s.1, 1) } else { errata(&x, &mut z) };
                        }
                        if x.chars().count() < 4 || lx.busca(&x).is_some() {
                            continue;
                        }
                        let p = propone(lx, &x, 4);
                        let j = lejanas(lx, &x, 4);
                        c[0] += 1;
                        c[1] += usize::from(p.first().is_some_and(|p| p.palabra == w));
                        c[2] += usize::from(p.iter().any(|p| p.palabra == w));
                        c[3] += usize::from(j.first().is_some_and(|p| p.palabra == w));
                        let hay = j.iter().any(|p| p.palabra == w);
                        c[4] += usize::from(hay);
                        if !hay && mal.len() < 6 {
                            mal.push(format!("{w}>{x}: {}", j.iter().map(|p| format!("{} {:.2}", p.palabra, p.coste)).collect::<Vec<_>>().join(", ")));
                        }
                    }
                    (c, mal)
                })
            }).collect();
            h.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let c = r.iter().fold([0; 5], |mut a, x| { for i in 0..5 { a[i] += x.0[i] } a });
        let t = |i: usize| 100.0 * c[i] as f64 / c[0] as f64;
        println!("{faltas} faltas: de cerca {:.0} % primera, {:.0} % entre cuatro; de lejos {:.0} % primera, {:.0} % entre cuatro", t(1), t(2), t(3), t(4));
        if faltas < 4 { println!("   {}", r.iter().flat_map(|x| x.1.iter().take(3)).cloned().collect::<Vec<_>>().join("\n   ")); }
    }
    for w in ["extraoridinarmiante", "tecnoljico", "enbestigazion", "imprezionante", "ekivocado", "extrahordinariamete", "aburidisima", "completamnete", "inolbidavle"] {
        let t = std::time::Instant::now();
        let p = lejanas(lx, w, 4);
        println!("{w}: {} ({:.1} ms)", p.iter().map(|p| format!("{} {:.2}/{}", p.palabra, p.coste, p.frec)).collect::<Vec<_>>().join(", "), t.elapsed().as_secs_f64() * 1e3);
    }
    Ok(())
}
