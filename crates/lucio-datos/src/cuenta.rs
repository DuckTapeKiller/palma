//! Cuántas veces aparece cada palabra en los textos: en minúscula y como nombre propio en mitad de frase.
use std::collections::HashMap;
use std::{fs, thread};

/// Escribe `palabra<TAB>veces en minúscula<TAB>veces con mayúscula en mitad de frase` para lo visto al menos `min` veces.
pub fn cuenta(textos: &[String], min: u32, salida: &str) -> Result<(), String> {
    let mut total: HashMap<String, (u32, u32)> = HashMap::new();
    for t in textos {
        let s = fs::read_to_string(t).map_err(|e| format!("{t}: {e}"))?;
        let l: Vec<&str> = s.lines().collect();
        let partes: Vec<HashMap<String, (u32, u32)>> = thread::scope(|sc| {
            let h: Vec<_> = l.chunks(l.len() / 4 + 1).map(|c| sc.spawn(move || parte(c))).collect();
            h.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for p in partes {
            for (w, (a, b)) in p {
                let e = total.entry(w).or_default();
                e.0 += a;
                e.1 += b;
            }
        }
    }
    let mut v: Vec<_> = total.into_iter().filter(|x| x.1.0 + x.1.1 >= min).collect();
    v.sort_by(|a, b| (b.1.0 + b.1.1).cmp(&(a.1.0 + a.1.1)).then(a.0.cmp(&b.0)));
    println!("{} palabras vistas {min} veces o más", v.len());
    fs::write(salida, v.iter().map(|(w, (a, b))| format!("{w}\t{a}\t{b}\n")).collect::<String>()).map_err(|e| e.to_string())
}

fn parte(l: &[&str]) -> HashMap<String, (u32, u32)> {
    let mut m: HashMap<String, (u32, u32)> = HashMap::new();
    for f in l {
        let mut inicio = true;
        for t in f.split(' ') {
            let Some(c) = t.chars().next() else { continue };
            if !c.is_alphabetic() {
                if c.is_ascii_digit() { inicio = false } else if ".:\"«“—-¿¡(".contains(c) { inicio = true }
                continue;
            }
            if c.is_lowercase() {
                m.entry(t.to_string()).or_default().0 += 1;
            } else if !inicio {
                m.entry(t.to_string()).or_default().1 += 1;
            }
            inicio = false;
        }
    }
    m
}
