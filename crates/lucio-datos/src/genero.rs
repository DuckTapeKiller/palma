//! Con qué artículos aparece cada palabra: de ahí sale su género y su número, y si admite los dos.
use std::collections::HashMap;
use std::{fs, thread};

const MS: &[&str] = &["el", "un", "del", "al", "este", "ese", "aquel", "nuestro", "vuestro", "algún", "ningún", "otro", "primer", "tercer", "dicho", "mucho", "poco", "cierto", "mismo"];
const FS: &[&str] = &["la", "una", "esta", "esa", "aquella", "nuestra", "vuestra", "alguna", "ninguna", "otra", "primera", "tercera", "dicha", "mucha", "poca", "cierta", "misma"];
const MP: &[&str] = &["los", "unos", "estos", "esos", "aquellos", "nuestros", "vuestros", "algunos", "otros", "dichos", "muchos", "pocos", "ciertos", "varios"];
const FP: &[&str] = &["las", "unas", "estas", "esas", "aquellas", "nuestras", "vuestras", "algunas", "otras", "dichas", "muchas", "pocas", "ciertas", "varias"];

/// Escribe `palabra<TAB>ms<TAB>fs<TAB>mp<TAB>fp`: las veces que va justo detrás de un determinante de cada clase.
pub fn genero(textos: &[String], salida: &str) -> Result<(), String> {
    let mut total: HashMap<String, [u32; 4]> = HashMap::new();
    for t in textos {
        let s = fs::read_to_string(t).map_err(|e| format!("{t}: {e}"))?;
        let l: Vec<&str> = s.lines().collect();
        let partes: Vec<HashMap<&str, [u32; 4]>> = thread::scope(|sc| {
            let h: Vec<_> = l.chunks(l.len() / 4 + 1).map(|c| sc.spawn(move || {
                let mut m: HashMap<&str, [u32; 4]> = HashMap::new();
                for f in c {
                    let mut ant = "";
                    for t in f.split(' ') {
                        if t.starts_with(char::is_lowercase) {
                            let k = [MS, FS, MP, FP].iter().position(|x| x.contains(&ant));
                            if let Some(k) = k {
                                m.entry(t).or_default()[k] += 1;
                            }
                        }
                        ant = t;
                    }
                }
                m
            })).collect();
            h.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for p in partes {
            for (w, c) in p {
                let e = total.entry(w.to_string()).or_default();
                for i in 0..4 {
                    e[i] += c[i];
                }
            }
        }
    }
    let mut v: Vec<_> = total.into_iter().filter(|x| x.1.iter().sum::<u32>() >= 10).collect();
    v.sort();
    fs::write(salida, v.iter().map(|(w, c)| format!("{w}\t{}\t{}\t{}\t{}\n", c[0], c[1], c[2], c[3])).collect::<String>()).map_err(|e| e.to_string())
}
