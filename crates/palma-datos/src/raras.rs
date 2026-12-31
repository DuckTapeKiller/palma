//! Palabras que ningún diccionario trae y que, aun así, se escriben: tecnicismos, voces de otras lenguas, apellidos.
//! Si una palabra desconocida tampoco está aquí, es casi seguro que está mal escrita.
use palma_core::datos::Datos;
use palma_core::letras::empieza_mayuscula;
use palma_core::sugerencias::{lejanas, propone};
use std::collections::HashMap;
use std::{fs, thread};

fn cuenta(l: &[&str], d: &Datos) -> HashMap<String, u32> {
    let mut o: HashMap<String, u32> = HashMap::new();
    for f in l {
        let mut antes = "";
        for w in f.split(' ') {
            let letras = |c: char| matches!(c, 'a'..='z' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü' | 'ñ');
            let mut c = w.chars();
            let ini = c.next().unwrap_or(' ');
            let bien = w.chars().count() > 2 && ini.to_lowercase().all(letras) && c.all(letras);
            // Con mayúscula solo cuenta en mitad de frase, donde es un nombre.
            if bien && (ini.is_lowercase() || antes.starts_with(|c: char| c.is_alphabetic() || c == ',')) && d.lexico.busca(w).is_none() && d.lexico.busca(&w.to_lowercase()).is_none() {
                *o.entry(w.into()).or_default() += 1;
            }
            antes = w;
        }
    }
    o
}

/// Orden «raras»: escribe una palabra por línea, con las veces que sale.
pub fn orden(datos: &str, salida: &str, min: u32, textos: &[String]) -> Result<(), String> {
    let b = fs::read(datos).map_err(|e| e.to_string())?;
    let d = palma_core::datos::lee(&b)?;
    let mut n: HashMap<String, u32> = HashMap::new();
    for t in textos {
        let s = fs::read_to_string(t).map_err(|e| format!("{t}: {e}"))?;
        let l: Vec<&str> = s.lines().collect();
        let r: Vec<_> = thread::scope(|sc| {
            let h: Vec<_> = l.chunks(l.len() / 6 + 1).map(|c| sc.spawn(|| cuenta(c, &d))).collect();
            h.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for m in r {
            for (k, v) in m {
                *n.entry(k).or_default() += v;
            }
        }
    }
    let mut v: Vec<(String, u32)> = n.into_iter().filter(|x| x.1 >= min).collect();
    v.sort();
    let total = v.len();
    // Una errata de una palabra muy corriente también se repite: solo vale si sale bastante más de lo que saldría por descuido.
    let buenas: Vec<(String, u32, String)> = thread::scope(|sc| {
        let h: Vec<_> = v.chunks(v.len() / 6 + 1).map(|c| {
            let d = &d;
            sc.spawn(move || c.iter().filter_map(|(w, k)| {
                if empieza_mayuscula(w) {
                    return Some((w.clone(), *k, String::new()));
                }
                let mut p = propone(&d.lexico, w, 3);
                // «Probelam»: varias faltas a la vez.
                p.extend(lejanas(&d.lexico, w, 3).into_iter().filter(|p| p.coste > 1.05 && p.coste <= w.chars().count() as f32 * 0.2));
                let cerca = p.iter().filter(|p| !p.palabra.contains(' ')).map(|p| (f64::from(*k) / 2f64.powi(i32::from(p.frec)) / if p.coste <= 0.5 { 0.02 } else if p.coste <= 0.75 { 6e-3 } else if p.coste <= 1.05 { 1.5e-3 } else { 2.5e-4 }, p)).min_by(|a, b| a.0.total_cmp(&b.0));
                cerca.as_ref().is_none_or(|c| c.0 >= 1.0 || std::env::var_os("TODAS").is_some()).then(|| (w.clone(), *k, cerca.map_or(String::new(), |c| format!("{:.2}\t{}\t{:.2}", c.0, c.1.palabra, c.1.coste))))
            }).collect::<Vec<_>>())
        }).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    println!("{total} palabras fuera del diccionario vistas {min} veces o más; {} no parecen erratas", buenas.len());
    fs::write(salida, buenas.iter().map(|(w, k, c)| format!("{w}\t{k}\t{c}\n")).collect::<String>()).map_err(|e| e.to_string())
}

/// Orden «conraras»: `<palma.dat> <raras.tsv> <salida>` mete la huella de la lista en los datos.
pub fn mete(datos: &str, lista: &str, salida: &str) -> Result<(), String> {
    let b = fs::read(datos).map_err(|e| e.to_string())?;
    let l = fs::read_to_string(lista).map_err(|e| e.to_string())?;
    let w: Vec<&str> = l.lines().filter_map(|l| l.split('\t').next()).filter(|w| !w.is_empty()).collect();
    let r = palma_core::raras::Raras::construye(w.iter().copied());
    let s = palma_core::datos::separa(&b)?;
    let mut s: Vec<(&str, &[u8])> = s.iter().filter(|x| x.0 != "raras").map(|x| (x.0.as_str(), x.1)).collect();
    s.push(("raras", &r));
    let o = palma_core::datos::junta(&s);
    println!("{} palabras raras en {} bytes; el archivo ocupa {}", w.len(), r.len(), o.len());
    fs::write(salida, o).map_err(|e| e.to_string())
}

/// Orden «sospechosas»: formas rarísimas del diccionario a un paso de otra muy corriente que suena igual («govierno»), para leerlas a mano.
pub fn sospechosas(datos: &str, salida: &str) -> Result<(), String> {
    use palma_core::fst::Streamer;
    use palma_core::lexico::{Entrada, Origen};
    let d = palma_core::datos::lee(&fs::read(datos).map_err(|e| e.to_string())?)?;
    let mut l = vec![];
    let mut r = d.lexico.mapa().stream();
    while let Some((k, v)) = r.next() {
        let e = Entrada::desempaqueta(v);
        if let Ok(w) = std::str::from_utf8(k) && e.origen != Origen::Nombre && (e.origen == Origen::Unimorph && !d.lexico.clases[usize::from(e.clase)].nombre.contains("CLIT") || e.origen == Origen::Vista && e.frec < 6) && (3..=14).contains(&w.chars().count()) && w.starts_with(char::is_lowercase) {
            l.push((w.to_string(), e));
        }
    }
    println!("{} formas raras", l.len());
    let o: Vec<String> = thread::scope(|sc| {
        let h: Vec<_> = l.chunks(l.len() / 8 + 1).map(|c| {
            let d = &d;
            sc.spawn(move || c.iter().filter_map(|(w, e)| {
                let s = palma_core::letras::sin_tilde(w);
                let p = propone(&d.lexico, w, 4);
                let p = p.iter().find(|p| p.palabra != *w && palma_core::letras::sin_tilde(&p.palabra) != s && !p.palabra.contains(' '))?;
                (p.coste <= 0.4 && p.frec >= 5 + e.frec).then(|| format!("{w}\t{:?}\t{}\t{}\t{}\t{:.2}\n", e.origen, e.frec, p.palabra, p.frec, p.coste))
            }).collect::<String>())
        }).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    fs::write(salida, o.concat()).map_err(|e| e.to_string())
}
